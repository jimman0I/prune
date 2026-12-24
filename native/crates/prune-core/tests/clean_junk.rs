//! Junk files (3.x `junkPatterns`, `junkScan`, `junkScan.worker` and the
//! `junkFiles` routes).
//!
//! Every test builds a real tree in a temp folder, with a stand-in Windows and
//! Program Files inside it, and removes only inside it.
#![cfg(windows)]

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

use prune_core::clean::actions::Hooks;
use prune_core::clean::actions::deepscan::Limits;
use prune_core::clean::cancel::Cancel;
use prune_core::clean::guards::{CleanGuards, Removal};
use prune_core::clean::jobs::{self, JunkEvent, MakeContext};
use prune_core::clean::junk::{self, Context, JUNK_LIMITS, JunkFile, JunkRemoval, JunkScan};
use prune_core::clean::junk_patterns::*;
use prune_core::programs::protection::{Env, Footprint};
use prune_core::removal::quarantine::Store;
use prune_core::settings::Settings;
use prune_core::stats;
use prune_core::uninstall::options;
use serde_json::json;

fn env_with(root: Option<&str>) -> Env {
    let at = |rest: &str| root.map(|r| format!(r"{r}\{rest}"));
    Env {
        system_root: at("Windows"),
        system_drive: Some("C:".into()),
        program_files: at("Program Files"),
        program_files_x86: at("Program Files (x86)"),
        program_data: None,
        local_app_data: None,
        app_data: None,
        quarantine_root: at(r"PruneData\Quarantine"),
        user_profile: None,
        temp: None,
        public: None,
    }
}

struct Tree(PathBuf);

impl Tree {
    fn new(name: &str) -> Tree {
        let dir = std::env::temp_dir().join(format!("PruneTest-{}-junk-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Tree(dir)
    }
    fn root(&self) -> String {
        self.0.to_string_lossy().into_owned()
    }
    fn p(&self, rel: &str) -> String {
        format!(r"{}\{}", self.root(), rel.replace('/', r"\"))
    }
    fn touch_aged(&self, rel: &str, body: &str, hours: u64) -> String {
        let full = PathBuf::from(self.p(rel));
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(&full, body).unwrap();
        let when = SystemTime::now() - Duration::from_secs(hours * 3600);
        std::fs::File::options().write(true).open(&full).unwrap().set_modified(when).unwrap();
        self.p(rel)
    }
    fn touch(&self, rel: &str) -> String {
        self.touch_aged(rel, "x", 100)
    }
    fn exists(&self, rel: &str) -> bool {
        PathBuf::from(self.p(rel)).exists()
    }
    fn context(&self, guards: &CleanGuards, footprints: &[Footprint]) -> Context {
        Context::new(guards, footprints, env_with(Some(&self.root())), &[self.p("PruneData")])
    }
    fn store(&self) -> Store {
        Store { root: self.0.join(r"PruneData\Quarantine"), stats: self.0.join(r"PruneData\stats.json") }
    }
    fn rel(&self, files: &[JunkFile]) -> Vec<String> {
        let mut out: Vec<String> = files.iter().map(|f| f.path[self.root().len() + 1..].replace('\\', "/")).collect();
        out.sort();
        out
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn guards() -> CleanGuards {
    CleanGuards { skip_recent_hours: 24.0, ..CleanGuards::default() }
}

struct Run {
    files: Vec<JunkFile>,
    batches: Vec<usize>,
    summary: JunkScan,
}

fn scan_with(roots: &[String], patterns: &[JunkPattern], ctx: &Context, limits: Limits, cancel: &Cancel) -> Run {
    let (mut files, mut batches) = (Vec::new(), Vec::new());
    let summary = junk::scan(
        roots,
        patterns,
        ctx,
        limits,
        cancel,
        &mut |batch| {
            batches.push(batch.len());
            files.extend(batch);
        },
        &mut |_| {},
    );
    Run { files, batches, summary }
}

fn scan(t: &Tree, guards: &CleanGuards, footprints: &[Footprint]) -> Run {
    scan_with(&[t.root()], &default_patterns(), &t.context(guards, footprints), JUNK_LIMITS, &Cancel::new())
}

fn only(pattern: &str, enabled: bool) -> Vec<JunkPattern> {
    vec![JunkPattern { pattern: pattern.into(), enabled }]
}

// ------------------------------------------------------------------- patterns

fn reason(p: &str) -> &'static str {
    validate_pattern(p).map_or_else(Refusal::code, |_| "ok")
}

#[test]
fn ordinary_wildcard_names_are_accepted_trimmed() {
    assert_eq!(validate_pattern("  *.tmp ").unwrap(), "*.tmp");
    for p in ["~*.*", "*.~*", "thumbs.db", "file????.chk", "*.dmp", "cache_*", "a*b?.c"] {
        assert_eq!(reason(p), "ok", "{p}");
    }
}

#[test]
fn nothing_and_over_long_input_are_refused() {
    assert_eq!((reason(""), reason("   ")), ("empty", "empty"));
    assert_eq!(reason(&format!("{}.tmp", "a".repeat(70))), "long");
}

#[test]
fn patterns_that_would_match_every_file_are_refused() {
    for p in ["*", "*.*", "**", "?*", "*?*", "*.", ".*", "*.???", "?.?", "* .*"] {
        assert_eq!(reason(p), "everything", "{p}");
    }
}

#[test]
fn a_pattern_is_a_file_name_never_a_path() {
    for p in [r"C:\*.tmp", r"temp\*.tmp", "a/b.tmp", "C:", r"..\x"] {
        assert_eq!(reason(p), "separator", "{p}");
    }
}

#[test]
fn characters_no_file_name_can_hold_are_refused() {
    for p in ["a<b.tmp", "a>b", "x\"y", "a|b", "tab\there"] {
        assert_eq!(reason(p), "invalid", "{p:?}");
    }
}

#[test]
fn programs_are_refused_in_any_case_and_spelling() {
    for p in ["*.exe", "*.DLL", "*.sys", "*.msi", "setup.exe", "*.ex?", "*.d*", "*.ms*", "*.e?e", "x.Scr", "*.cat"] {
        assert_eq!(reason(p), "executable", "{p}");
    }
}

#[test]
fn an_any_extension_pattern_is_not_refused_for_what_it_could_reach() {
    assert_eq!((reason("~*.*"), reason("setup*")), ("ok", "ok"));
}

#[test]
fn anything_that_would_match_desktop_ini_is_refused() {
    for p in ["desktop.ini", "DESKTOP.INI", "*.ini", "desk*", "d*.ini", "desktop.*"] {
        assert_eq!(reason(p), "desktopIni", "{p}");
    }
}

#[test]
fn a_star_is_any_run_and_a_question_mark_exactly_one() {
    assert!(matches_glob("*.tmp", "a.tmp") && matches_glob("*.tmp", ".tmp") && matches_glob("*.tmp", "a.b.tmp"));
    assert!(!matches_glob("*.tmp", "a.tmp.txt"));
    assert!(matches_glob("file?.chk", "file1.chk"));
    assert!(!matches_glob("file?.chk", "file.chk") && !matches_glob("file?.chk", "file12.chk"));
    assert!(matches_glob("?.tmp", "é.tmp"), "one character, however many bytes");
}

#[test]
fn matching_ignores_case() {
    assert!(matches_glob("*.tmp", "SETUP.TMP") && matches_glob("Thumbs.db", "thumbs.DB"));
    assert!(matches_glob("*.temp", "ÄRGER.TEMP"));
}

#[test]
fn a_trailing_dot_star_is_an_extension_or_none() {
    assert!(matches_glob("~*.*", "~$report.docx") && matches_glob("~*.*", "~lock"));
    assert!(!matches_glob("~*.*", "report~.docx"));
    assert!(matches_glob("notes.*", "notes") && matches_glob("notes.*", "notes.txt"));
    assert!(!matches_glob("notes.*", "notesx"));
}

#[test]
fn nothing_else_is_special() {
    assert!(matches_glob("[a].tmp", "[a].tmp") && !matches_glob("[a].tmp", "a.tmp"));
    assert!(matches_glob("a+b.tmp", "a+b.tmp") && !matches_glob("a+b.tmp", "aab.tmp"));
    assert!(matches_glob("*.~*", "unit1.~pas") && !matches_glob("*.~*", "unit1.pas"));
}

#[test]
fn a_pattern_built_to_be_slow_is_not() {
    let pattern = format!("{}b", "*a".repeat(30));
    assert!(!matches_glob(&pattern, &"a".repeat(255)));
}

#[test]
fn the_defaults_are_all_valid_and_distinct() {
    assert_eq!(check_list(&default_patterns()).unwrap(), default_patterns());
}

#[test]
fn the_defaults_list_bak_and_log_but_leave_them_off() {
    for p in default_patterns() {
        assert_eq!(p.enabled, !["*.bak", "*.log"].contains(&p.pattern.as_str()), "{}", p.pattern);
    }
    assert!(!default_patterns().iter().any(|p| p.pattern.eq_ignore_ascii_case("desktop.ini")));
}

#[test]
fn the_defaults_match_what_a_new_settings_file_holds() {
    assert_eq!(normalize_patterns(Settings::default().rest.get("junkPatterns")), default_patterns());
}

#[test]
fn only_scratch_files_and_rebuilt_caches_start_ticked() {
    let mut ticked = PRESELECTED_PATTERNS;
    ticked.sort_unstable();
    assert_eq!(ticked, ["*.gid", "*.temp", "*.tmp", "thumbs.db"]);
    for p in ["*.old", "*.bak", "*.dmp", "*.chk", "~*.*", "*.~*", "*.log", "*.docx"] {
        assert!(!is_preselected(p), "{p}");
    }
    assert!(is_preselected("*.TMP"));
}

#[test]
fn anything_that_is_not_a_list_is_the_defaults_and_an_empty_list_stays_empty() {
    for value in [json!(null), json!("x"), json!(3), json!({ "pattern": "*.tmp" })] {
        assert_eq!(normalize_patterns(Some(&value)), default_patterns(), "{value}");
    }
    assert_eq!(normalize_patterns(None), default_patterns());
    assert_eq!(normalize_patterns(Some(&json!([]))), []);
}

#[test]
fn bad_and_duplicate_entries_are_dropped_and_a_string_is_enabled() {
    let saved = json!([
        "*.tmp", { "pattern": "*.TMP", "enabled": false }, { "pattern": "*.exe" }, { "pattern": "*" }, 7, null,
        { "pattern": "*.old", "enabled": false }, { "pattern": " *.dmp " }, { "nope": 1 }
    ]);
    let got: Vec<(String, bool)> =
        normalize_patterns(Some(&saved)).into_iter().map(|p| (p.pattern, p.enabled)).collect();
    assert_eq!(got, [("*.tmp".into(), true), ("*.old".into(), false), ("*.dmp".into(), true)]);
}

#[test]
fn the_saved_list_is_capped() {
    let many: Vec<String> = (0..MAX_PATTERNS + 20).map(|i| format!("*.x{i}")).collect();
    assert_eq!(normalize_patterns(Some(&json!(many))).len(), MAX_PATTERNS);
}

#[test]
fn a_list_being_saved_is_refused_whole_over_one_bad_entry() {
    for (pattern, why) in [
        ("*", "everything"),
        ("*.*", "everything"),
        ("*.exe", "executable"),
        ("*.dll", "executable"),
        ("desktop.ini", "desktopIni"),
        (r"C:\x\*.tmp", "separator"),
        ("", "empty"),
    ] {
        let mut list = only("*.tmp", true);
        list.extend(only(pattern, true));
        let (refusal, at_fault) = check_list(&list).unwrap_err();
        assert_eq!((refusal.code(), at_fault.as_str()), (why, pattern));
    }
    let twice = [only("*.tmp", true), only("*.TMP", true)].concat();
    assert_eq!(check_list(&twice).unwrap_err(), (Refusal::Duplicate, "*.TMP".into()));
    let many: Vec<JunkPattern> = (0..=MAX_PATTERNS).flat_map(|i| only(&format!("*.x{i}"), true)).collect();
    assert_eq!(check_list(&many).unwrap_err().0, Refusal::TooMany);
}

#[test]
fn only_patterns_that_are_on_are_looked_for_and_the_first_wins() {
    let compiled = compile(&default_patterns());
    let found = |name: &str| match_name(name, &compiled, "", false).map(|c| c.pattern.clone());
    assert_eq!((found("old.bak"), found("app.log"), found("readme.txt")), (None, None, None));
    assert_eq!(found("~WRL0001.tmp").as_deref(), Some("*.tmp"));
    assert_eq!(found("~$report.docx").as_deref(), Some("~*.*"));
    assert_eq!(found("Thumbs.db").as_deref(), Some("thumbs.db"));
    assert!(match_name("a.tmp", &compiled, "", false).unwrap().preselected);
    assert!(!match_name("a.old", &compiled, "", false).unwrap().preselected);
    assert!(match_name("old.bak", &compile(&only("*.bak", true)), "", false).is_some());
}

#[test]
fn chk_means_check_disk_fragments_in_found_folders_at_a_drive_root() {
    let compiled = compile(&default_patterns());
    let found = |name, parent, drive| match_name(name, &compiled, parent, drive).is_some();
    assert!(found("FILE0000.CHK", "FOUND.000", true) && found("file0123.chk", "found.012", true));
    assert!(!found("FILE0000.CHK", "FOUND.000", false));
    assert!(!found("FILE0000.CHK", "Saves", true));
    assert!(!found("game.chk", "FOUND.000", true));
}

#[test]
fn a_program_or_desktop_ini_is_never_offered_whatever_matched_it() {
    for ext in NEVER_EXTENSIONS {
        assert_eq!(file_name_refusal(&format!("~setup.{ext}")), Some("executable"), "{ext}");
    }
    assert_eq!(file_name_refusal("~SETUP.EXE"), Some("executable"));
    assert_eq!(file_name_refusal("Desktop.ini"), Some("desktopIni"));
    assert_eq!((file_name_refusal("~$report.docx"), file_name_refusal("setup.exe.tmp")), (None, None));
}

// ----------------------------------------------------------------------- scan

#[test]
fn it_finds_the_enabled_patterns_anywhere_with_size_date_and_pattern() {
    let t = Tree::new("find");
    t.touch_aged("a.tmp", "aaaa", 100);
    for rel in [
        "deep/er/b.TEMP",
        "docs/~$report.docx",
        "src/unit1.~pas",
        "cfg/hosts.old",
        "help/app.gid",
        "crash/app.dmp",
        "pics/Thumbs.db",
        "keep/notes.txt",
        "keep/backup.bak",
        "keep/app.log",
    ] {
        t.touch(rel);
    }
    let run = scan(&t, &guards(), &[]);
    let mut expected = vec![
        "a.tmp",
        "cfg/hosts.old",
        "crash/app.dmp",
        "deep/er/b.TEMP",
        "docs/~$report.docx",
        "help/app.gid",
        "pics/Thumbs.db",
        "src/unit1.~pas",
    ];
    expected.sort_unstable();
    assert_eq!(t.rel(&run.files), expected);
    let a = run.files.iter().find(|f| f.path.ends_with("a.tmp")).unwrap();
    assert_eq!((a.size_bytes, a.pattern.as_str()), (4, "*.tmp"));
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_millis() as u64;
    assert!(a.mtime_ms < now - 99 * 3_600_000);
    assert_eq!((run.summary.offered, run.summary.offered_bytes, run.summary.truncated), (8, 11, None));
}

#[test]
fn with_no_pattern_on_it_looks_for_nothing() {
    let t = Tree::new("off");
    t.touch("a.tmp");
    let run = scan_with(&[t.root()], &only("*.tmp", false), &t.context(&guards(), &[]), JUNK_LIMITS, &Cancel::new());
    assert_eq!((run.files.len(), run.summary.offered), (0, 0));
}

#[test]
fn a_chk_that_is_not_a_fragment_at_a_drive_root_is_not_even_counted() {
    let t = Tree::new("chk");
    t.touch("FOUND.000/FILE0000.CHK");
    t.touch("game/save.chk");
    let run = scan(&t, &guards(), &[]);
    assert_eq!(run.files, []);
    assert_eq!(run.summary.skipped, Default::default());
}

#[test]
fn results_arrive_in_batches_as_they_are_found() {
    let t = Tree::new("batches");
    for i in 0..450 {
        t.touch(&format!("many/d{}/f{i}.tmp", i % 9));
    }
    let run = scan(&t, &guards(), &[]);
    assert_eq!(run.files.len(), 450);
    assert!(run.batches.len() > 1 && run.batches.iter().all(|&n| n <= 200), "{:?}", run.batches);
}

#[test]
fn files_changed_within_the_window_are_left_and_counted() {
    let t = Tree::new("recent");
    t.touch("old.tmp");
    t.touch_aged("new.tmp", "x", 1);
    let run = scan(&t, &guards(), &[]);
    assert_eq!((t.rel(&run.files), run.summary.skipped.recent), (vec!["old.tmp".to_owned()], 1));
    let run = scan(&t, &CleanGuards::default(), &[]);
    assert_eq!(t.rel(&run.files), ["new.tmp", "old.tmp"]);
}

#[test]
fn excluded_folders_are_not_entered_and_excluded_types_are_left() {
    let t = Tree::new("excluded");
    for rel in ["mine/a.tmp", "mine/deeper/b.tmp", "other/c.tmp", "other/d.dmp"] {
        t.touch(rel);
    }
    let mine = CleanGuards { exclude_folders: vec![t.p("mine")], exclude_extensions: vec![".dmp".into()], ..guards() };
    let run = scan(&t, &mine, &[]);
    assert_eq!(t.rel(&run.files), ["other/c.tmp"]);
    assert_eq!((run.summary.skipped.excluded_folders, run.summary.skipped.excluded), (1, 1));
}

#[test]
fn windows_program_files_and_prunes_own_data_are_never_walked_into() {
    let t = Tree::new("protected");
    for rel in [
        "Windows/Temp/w.tmp",
        "Program Files/App/p.tmp",
        "Program Files (x86)/App/p86.tmp",
        "PruneData/Quarantine/batch/q.tmp",
        "PruneData/s.tmp",
        "fine.tmp",
    ] {
        t.touch(rel);
    }
    let run = scan(&t, &guards(), &[]);
    assert_eq!((t.rel(&run.files), run.summary.skipped.protected_folders), (vec!["fine.tmp".to_owned()], 4));
}

#[test]
fn system_rollback_and_component_folders_are_refused_by_name() {
    let t = Tree::new("names");
    for rel in [
        "System Volume Information/s.tmp",
        "$Recycle.Bin/S-1/r.tmp",
        "Windows.old/x/o.tmp",
        "$WINDOWS.~BT/b.tmp",
        "AppData/Local/Microsoft/Office/m.tmp",
        "Tools/WinSxS/x.tmp",
        "Vendor/quarantine/v.tmp",
        "fine.tmp",
    ] {
        t.touch(rel);
    }
    let run = scan(&t, &guards(), &[]);
    assert_eq!(t.rel(&run.files), ["fine.tmp"]);
    assert!(run.summary.skipped.protected_folders >= 7, "{:?}", run.summary.skipped);
}

#[test]
fn another_programs_folder_is_its_own() {
    let t = Tree::new("programs");
    t.touch("Games/SomeGame/cache.tmp");
    t.touch("Games/loose.tmp");
    let footprints = [Footprint { dir: t.p("Games/SomeGame"), program: "Some Game".into() }];
    let run = scan(&t, &guards(), &footprints);
    assert_eq!((t.rel(&run.files), run.summary.skipped.protected_folders), (vec!["Games/loose.tmp".to_owned()], 1));
    let why = t.context(&guards(), &footprints).path_refusal(&t.p("Games/SomeGame/x.tmp")).unwrap();
    assert_eq!((why.code, why.program.as_deref()), ("program", Some("Some Game")));
}

#[test]
fn a_program_or_desktop_ini_is_counted_not_offered() {
    let t = Tree::new("exe");
    for rel in ["dl/~setup.exe", "dl/~helper.DLL", "dl/~$report.docx"] {
        t.touch(rel);
    }
    let run = scan(&t, &guards(), &[]);
    assert_eq!((t.rel(&run.files), run.summary.skipped.executable), (vec!["dl/~$report.docx".to_owned()], 2));
}

#[test]
fn a_capped_scan_says_it_is_partial_and_keeps_what_it_found() {
    let t = Tree::new("capped");
    for i in 0..30 {
        t.touch(&format!("c/f{i}.tmp"));
    }
    let limits = Limits { max_matches: 10, ..JUNK_LIMITS };
    let run = scan_with(&[t.root()], &default_patterns(), &t.context(&guards(), &[]), limits, &Cancel::new());
    assert_eq!((run.files.len(), run.summary.truncated), (10, Some("matches")));
}

#[test]
fn a_stopped_scan_says_so() {
    let t = Tree::new("stopped");
    t.touch("s/f.tmp");
    let cancel = Cancel::new();
    cancel.cancel();
    let run = scan_with(&[t.root()], &default_patterns(), &t.context(&guards(), &[]), JUNK_LIMITS, &cancel);
    assert_eq!(run.summary.truncated, Some("aborted"));
}

#[test]
fn several_roots_share_one_budget() {
    let t = Tree::new("budget");
    for i in 0..8 {
        t.touch(&format!("r1/f{i}.tmp"));
        t.touch(&format!("r2/f{i}.tmp"));
    }
    let limits = Limits { max_matches: 12, ..JUNK_LIMITS };
    let roots = [t.p("r1"), t.p("r2")];
    let run = scan_with(&roots, &default_patterns(), &t.context(&guards(), &[]), limits, &Cancel::new());
    assert_eq!((run.files.len(), run.summary.truncated), (12, Some("matches")));
}

// ---------------------------------------------------------------------- roots

#[test]
fn roots_are_tidied_nested_ones_dropped_and_unusable_ones_refused() {
    let t = Tree::new("roots");
    std::fs::create_dir_all(t.p("a/b")).unwrap();
    std::fs::create_dir_all(t.p("Windows")).unwrap();
    std::fs::write(t.p("file.txt"), "x").unwrap();
    let climb = format!(r"{}\..\x", t.root());
    let list: Vec<String> = [
        format!(r"{}\", t.p("a")),
        t.p("a/b"),
        r"relative\path".into(),
        climb.clone(),
        t.p("missing"),
        t.p("file.txt"),
        t.p("Windows"),
        String::new(),
    ]
    .into();
    let out = junk::prepare_roots(&list, &t.context(&guards(), &[]));
    assert_eq!(out.roots, [t.p("a")]);
    let got: Vec<(String, &str)> = out.refused.into_iter().map(|r| (r.path, r.reason)).collect();
    assert_eq!(
        got,
        [
            (r"relative\path".to_owned(), "relative"),
            (climb, "climb"),
            (t.p("missing"), "missing"),
            (t.p("file.txt"), "missing"),
            (t.p("Windows"), "protected"),
        ]
    );
}

#[test]
fn a_drive_is_written_as_its_root_and_kept_over_folders_on_it() {
    let t = Tree::new("drive");
    let drive = t.root()[..2].to_lowercase();
    let out = junk::prepare_roots(&[t.root(), drive.clone()], &t.context(&guards(), &[]));
    assert_eq!(out.roots, [format!("{}\\", drive.to_uppercase())]);
}

#[test]
fn a_program_that_claims_a_drive_or_the_profile_is_ignored() {
    let env = Env {
        user_profile: Some(r"C:\Users\jim".into()),
        app_data: Some(r"C:\Users\jim\AppData\Roaming".into()),
        local_app_data: Some(r"C:\Users\jim\AppData\Local".into()),
        program_data: Some(r"C:\ProgramData".into()),
        ..env_with(None)
    };
    let claims: Vec<Footprint> = [
        (r"C:\", "a"),
        (r"D:\", "b"),
        (r"C:\Users\jim", "c"),
        (r"C:\Users\jim\Documents", "d"),
        (r"C:\Users\jim\AppData\Local", "e"),
        (r"C:\Users\jim\AppData\Local\Programs", "f"),
        (r"C:\ProgramData", "g"),
        (r"C:\Users", "h"),
        (r"C:\Users\other", "i"),
        ("relative", "j"),
        (r"D:\Games\Real", "keep1"),
        (r"C:\Users\jim\AppData\Local\Programs\Tool", "keep2"),
    ]
    .iter()
    .map(|(dir, program)| Footprint { dir: (*dir).into(), program: (*program).into() })
    .collect();
    let kept: Vec<String> = junk::usable_footprints(&claims, &env).into_iter().map(|f| f.program).collect();
    assert_eq!(kept, ["keep1", "keep2"]);
}

#[test]
fn the_rule_that_refused_is_named_protection_before_exclusion() {
    let t = Tree::new("named");
    let excluded = CleanGuards { exclude_folders: vec![t.p("Windows"), t.p("mine")], ..guards() };
    let ctx = t.context(&excluded, &[]);
    let why = |rel: &str| ctx.path_refusal(&t.p(rel)).map(|r| (r.excluded, r.code));
    assert_eq!(why("Windows/x.tmp"), Some((false, "windows")));
    assert_eq!(why("Program Files/x.tmp"), Some((false, "programs")));
    assert_eq!(why("mine/x.tmp"), Some((true, "folder")));
    assert_eq!(why("fine/x.tmp"), None);
}

// -------------------------------------------------------------------- removal

fn remove(t: &Tree, paths: &[String], guards: &CleanGuards) -> JunkRemoval {
    let store = t.store();
    junk::remove(paths, &default_patterns(), &t.context(guards, &[]), guards, &Hooks::new(&store))
}

#[test]
fn what_still_qualifies_moves_into_quarantine_as_one_batch() {
    let t = Tree::new("quarantine");
    let a = t.touch_aged("a.tmp", "aaaa", 100);
    let b = t.touch_aged("deep/b.gid", "bb", 100);
    let done = remove(&t, &[a, b], &guards());
    assert!(!t.exists("a.tmp") && !t.exists("deep/b.gid"));
    assert_eq!((done.freed_bytes, done.moved_bytes, done.removed_count), (0, 6, 2));
    assert!(done.result.quarantine_batch.is_some());
    assert_eq!(t.store().list_batches().len(), 1);
}

#[test]
fn delete_now_deletes_outright() {
    let t = Tree::new("delete");
    let a = t.touch_aged("a.tmp", "aaaa", 100);
    let done = remove(&t, &[a], &CleanGuards { removal: Removal::Delete, ..guards() });
    assert!(!t.exists("a.tmp"));
    assert_eq!((done.freed_bytes, done.moved_bytes, done.removed_count), (4, 0, 1));
    assert_eq!(done.result.quarantine_batch, None);
}

#[test]
fn every_path_is_judged_again_and_what_fails_says_why() {
    let t = Tree::new("judged");
    let recent = t.touch_aged("new.tmp", "x", 1);
    let not_junk = t.touch("notes.txt");
    let off = t.touch("old.bak");
    let program = t.touch("~setup.exe");
    let windows = t.touch("Windows/w.tmp");
    let good = t.touch("good.tmp");
    let gone = t.p("gone.tmp");
    let done = remove(
        &t,
        &[
            recent.clone(),
            not_junk.clone(),
            off.clone(),
            program.clone(),
            windows.clone(),
            gone.clone(),
            "relative.tmp".into(),
            good.clone(),
            good.to_uppercase(),
        ],
        &guards(),
    );
    assert!(!t.exists("good.tmp"));
    for kept in [&recent, &not_junk, &off, &program, &windows] {
        assert!(PathBuf::from(kept).exists(), "{kept}");
    }
    assert_eq!(done.removed_count, 1);
    let why = |path: &str| done.result.skipped.iter().find(|h| h.path == path).unwrap().reason.clone();
    assert!(why(&recent).contains("recently"));
    assert!(why(&not_junk).contains("junk pattern"));
    assert!(why(&off).contains("junk pattern"));
    assert!(why(&program).contains("program or system file"));
    assert!(why(&windows).contains("protected"));
    assert!(why(&gone).contains("no longer there"));
    assert!(why("relative.tmp").contains("full path"));
}

#[test]
fn when_nothing_qualifies_nothing_moves_and_no_quarantine_is_made() {
    let t = Tree::new("nothing");
    let not_junk = t.touch("notes.txt");
    let done = remove(&t, &[not_junk], &guards());
    assert_eq!((done.freed_bytes, done.moved_bytes, done.removed_count), (0, 0, 0));
    assert!(!t.store().root.exists());
}

#[test]
fn removal_refuses_a_path_the_scan_never_produced() {
    let t = Tree::new("forged");
    let real = t.touch("Documents/thesis.docx");
    let windows = t.touch("Windows/System32/x.tmp");
    let climbing = format!(r"{}\a\..\Windows\System32\x.tmp", t.root());
    let done = remove(&t, &[real.clone(), windows.clone(), climbing, t.root()], &CleanGuards::default());
    assert_eq!(done.removed_count, 0);
    assert_eq!(done.result.skipped.len(), 4);
    assert!(PathBuf::from(real).exists() && PathBuf::from(windows).exists());
}

#[test]
fn a_pattern_matching_a_program_is_refused_at_save_and_at_scan() {
    let t = Tree::new("program-pattern");
    t.touch("setup.exe");
    let pattern = only("*.exe", true);
    assert_eq!(check_list(&pattern).unwrap_err().0, Refusal::Executable);
    let run = scan_with(&[t.root()], &pattern, &t.context(&guards(), &[]), JUNK_LIMITS, &Cancel::new());
    assert_eq!(run.files, []);
}

// ----------------------------------------------------------------------- jobs

fn context_for(t: &Tree) -> MakeContext {
    let (root, own) = (t.root(), t.p("PruneData"));
    Box::new(move |guards| Context::new(guards, &[], env_with(Some(&root)), &[own]))
}

fn collect(start: impl FnOnce(Box<dyn FnMut(JunkEvent) + Send>) -> jobs::JobHandle) -> Vec<JunkEvent> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let into = Arc::clone(&seen);
    start(Box::new(move |e| into.lock().unwrap().push(e))).join();
    std::mem::take(&mut *seen.lock().unwrap())
}

#[test]
fn the_scan_job_finds_what_a_direct_scan_does_and_ends_once() {
    let t = Tree::new("job-scan");
    t.touch("a.tmp");
    t.touch("b.old");
    let events = collect(|sink| {
        jobs::start_junk_scan_in(context_for(&t), vec![t.root(), t.p("missing")], default_patterns(), guards(), sink)
    });
    let Some(JunkEvent::Start(prepared)) = events.first() else { panic!("{events:?}") };
    assert_eq!((prepared.roots.clone(), prepared.refused.len()), (vec![t.root()], 1));
    let files: Vec<JunkFile> = events
        .iter()
        .filter_map(|e| if let JunkEvent::Files(f) = e { Some(f.clone()) } else { None })
        .flatten()
        .collect();
    assert_eq!(t.rel(&files), t.rel(&scan(&t, &guards(), &[]).files));
    assert_eq!(events.iter().filter(|e| matches!(e, JunkEvent::ScanDone(_))).count(), 1);
    assert!(matches!(events.last(), Some(JunkEvent::ScanDone(s)) if s.offered == 2));
    assert!(t.exists("a.tmp"), "a scan removes nothing");
}

#[test]
fn a_job_with_nothing_to_do_says_why() {
    let t = Tree::new("job-nothing");
    let events =
        collect(|sink| jobs::start_junk_scan_in(context_for(&t), vec![t.root()], only("*.tmp", false), guards(), sink));
    assert!(matches!(events.as_slice(), [JunkEvent::Nothing { reason: "noPatterns", .. }]), "{events:?}");
    let events = collect(|sink| {
        jobs::start_junk_scan_in(context_for(&t), vec!["relative".into()], default_patterns(), guards(), sink)
    });
    assert!(
        matches!(events.as_slice(), [JunkEvent::Nothing { reason: "noUsableRoots", refused }] if refused.len() == 1),
        "{events:?}"
    );
}

#[test]
fn the_removal_job_counts_what_was_deleted_before_it_answers() {
    let t = Tree::new("job-remove");
    let a = t.touch_aged("a.tmp", "aaaa", 100);
    let delete = CleanGuards { removal: Removal::Delete, ..guards() };
    let at_answer = Arc::new(Mutex::new(None));
    let (seen, stats_file) = (Arc::clone(&at_answer), t.store().stats);
    let limits = options::from_settings(&Settings::default());
    jobs::start_junk_remove_in(t.store(), context_for(&t), vec![a], default_patterns(), delete, limits, move |e| {
        if matches!(e, JunkEvent::Removed(..)) {
            *seen.lock().unwrap() = Some(stats::read_from(&stats_file).freed_bytes);
        }
    })
    .join();
    assert_eq!(*at_answer.lock().unwrap(), Some(4));
}

#[test]
fn a_removal_into_quarantine_applies_its_limits_and_counts_nothing_as_freed() {
    let t = Tree::new("job-limits");
    let a = t.touch_aged("a.tmp", "aaaa", 100);
    let limits = options::from_settings(&Settings::default());
    let events = collect(|sink| {
        jobs::start_junk_remove_in(t.store(), context_for(&t), vec![a], default_patterns(), guards(), limits, sink)
    });
    let [JunkEvent::Removed(done, purged)] = events.as_slice() else { panic!("{events:?}") };
    assert_eq!((done.moved_bytes, purged.is_some()), (4, true));
    assert_eq!(stats::read_from(&t.store().stats).freed_bytes, 0);
}

#[test]
fn a_removal_of_nothing_is_refused() {
    let t = Tree::new("job-empty");
    let limits = options::from_settings(&Settings::default());
    let events = collect(|sink| {
        jobs::start_junk_remove_in(t.store(), context_for(&t), vec![], default_patterns(), guards(), limits, sink)
    });
    assert!(matches!(events.as_slice(), [JunkEvent::Error(_)]), "{events:?}");
}
