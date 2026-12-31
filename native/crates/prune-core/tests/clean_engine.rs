//! The Deep Clean rule engine (3.x `cleanerRules.js` and its test files).
//!
//! Real files in temp folders; the Recycle Bin, the "delete at restart" write
//! and the lock probe are replaced; registry work stays under a throwaway
//! `HKCU\Software\PruneTest-*` key.
#![cfg(windows)]

mod denied;

use std::cell::Cell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use prune_core::clean::actions::wipe::{self, Pattern, Stopped, WipeError, Wiped};
use prune_core::clean::actions::{Hooks, Lock, recycle_bin};
use prune_core::clean::cancel::Cancel;
use prune_core::clean::engine::{
    self, Event, ExecSummary, RuleProgress, RuleResult, RuleScan, execute_rule, execute_rules,
    execute_rules_progressively, rule_paths_exist, scan_rule, scan_rules_progressively,
};
use prune_core::clean::guards::{CleanGuards, Removal};
use prune_core::clean::rules::{Action, Rule, load_builtin, normalize};
use prune_core::removal::model::FailedFile;
use prune_core::removal::permanent::Candidate;
use prune_core::removal::quarantine::Store;
use prune_core::removal::recycle::RecycleOutcome;
use serde_json::{Value, json};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey, RegCreateKeyExW, RegDeleteTreeW,
    RegSetValueExW,
};
use windows::core::HSTRING;

static REGISTRY: Mutex<()> = Mutex::new(());

/// A throwaway key under `HKCU\Software`, removed on drop. Registry tests run
/// one at a time (see `clean_winreg.rs`).
struct TestKey {
    sub: String,
    _one_at_a_time: MutexGuard<'static, ()>,
}

impl TestKey {
    fn new() -> TestKey {
        let guard = REGISTRY.lock().unwrap_or_else(|p| p.into_inner());
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        TestKey { sub: format!(r"Software\PruneTest-e-{:x}-{nanos:x}", std::process::id()), _one_at_a_time: guard }
    }
    fn path(&self, below: &str) -> String {
        format!(r"HKCU\{}\{below}", self.sub)
    }
    fn set(&self, below: &str, name: &str, data: &str) {
        let mut h = HKEY::default();
        // SAFETY: valid strings; the handle is closed below.
        unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                &HSTRING::from(format!(r"{}\{below}", self.sub)),
                None,
                None,
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                None,
                &mut h,
                None,
            )
            .ok()
            .unwrap();
            let bytes: Vec<u8> = data.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
            RegSetValueExW(h, &HSTRING::from(name), None, REG_SZ, Some(&bytes)).ok().unwrap();
            let _ = RegCloseKey(h);
        }
    }
}

impl Drop for TestKey {
    fn drop(&mut self) {
        // SAFETY: only ever this test's own PruneTest key.
        unsafe {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(self.sub.as_str()));
        }
    }
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("PruneTest-{}-engine-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
    fn p(&self, rel: &str) -> String {
        self.0.join(rel).to_string_lossy().into_owned()
    }
    fn file(&self, rel: &str, bytes: usize) -> String {
        let path = self.0.join(rel.replace('/', "\\"));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, vec![b'x'; bytes]).unwrap();
        path.to_string_lossy().into_owned()
    }
    fn store(&self) -> Store {
        Store { root: self.0.join("quarantine"), stats: self.0.join("stats.json") }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn rule(value: Value) -> Rule {
    let mut base = json!({ "id": "r", "category": "Test", "name": "A rule", "description": "d" });
    for (k, v) in value.as_object().unwrap() {
        base[k] = v.clone();
    }
    normalize(base).unwrap()
}

fn delete_rule(id: &str, paths: &[String]) -> Rule {
    rule(json!({ "id": id, "paths": paths }))
}

fn delete_now() -> CleanGuards {
    CleanGuards { removal: Removal::Delete, ..CleanGuards::default() }
}

fn installed(names: &[&str]) -> CleanGuards {
    CleanGuards {
        installed_program_names: names.iter().map(|n| n.to_lowercase()).collect::<HashSet<_>>(),
        ..CleanGuards::default()
    }
}

/// Hooks that never touch the real Recycle Bin, registry or restart list.
fn with_hooks<T>(store: &Store, f: impl FnOnce(&Hooks) -> T) -> T {
    let recycle = |paths: &[String]| {
        for p in paths {
            let _ = std::fs::remove_file(p);
        }
        RecycleOutcome { recycled: paths.to_vec(), failed: Vec::new(), error: None }
    };
    let schedule = |_: &str| Ok(());
    let no_empty = || panic!("this test must not empty the real Recycle Bin");
    let hooks =
        Hooks { recycle: &recycle, schedule: &schedule, wipe: &no_wipe, empty_bin: &no_empty, ..Hooks::new(store) };
    f(&hooks)
}

/// No test outside the wipe's own may get near a real drive.
fn no_wipe(_: &CleanGuards, _: &Cancel, _: &mut dyn FnMut(&wipe::Progress)) -> Result<Wiped, WipeError> {
    panic!("this test must not wipe")
}

fn scan(r: &Rule, guards: &CleanGuards) -> RuleScan {
    scan_rule(r, guards, &Cancel::never(), &mut |_| {}).unwrap().unwrap()
}

fn clean(r: &Rule, guards: &CleanGuards, store: &Store) -> RuleResult {
    with_hooks(store, |hooks| execute_rule(r, guards, hooks, &Cancel::never(), &mut |_| {}))
}

fn ids(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

fn database(path: &str, rows: u32) {
    std::fs::create_dir_all(Path::new(path).parent().unwrap()).unwrap();
    let db = rusqlite::Connection::open(path).unwrap();
    db.execute_batch("CREATE TABLE t(x TEXT)").unwrap();
    for _ in 0..rows {
        db.execute("INSERT INTO t VALUES (?1)", ["x".repeat(500)]).unwrap();
    }
    db.execute_batch("DELETE FROM t").unwrap();
}

// ------------------------------------------------------------------- scanRule

#[test]
fn sums_real_file_sizes_under_a_directory_rule_recursively() {
    let sc = Scratch::new("s1");
    sc.file("cache/a.tmp", 10);
    sc.file("cache/sub/b.tmp", 20);
    let r = scan(&delete_rule("r", &[sc.p("cache")]), &CleanGuards::default());
    assert_eq!((r.size_bytes, r.file_count, r.present, r.accessible), (Some(30), Some(2), true, true));
    assert!(r.files_listed);
    let files = r.files.unwrap();
    assert_eq!(files.iter().map(|f| f.size_bytes).collect::<Vec<_>>(), [20, 10]);
}

#[test]
fn a_missing_path_is_zero_and_not_present_not_an_error() {
    let sc = Scratch::new("s2");
    let r = scan(&delete_rule("r", &[sc.p("nothing-here")]), &CleanGuards::default());
    assert_eq!((r.size_bytes, r.file_count, r.present), (Some(0), Some(0), false));
    assert_eq!(r.files.map(|f| f.len()), Some(0));
}

#[test]
fn an_installed_but_empty_cache_differs_from_a_missing_one() {
    let sc = Scratch::new("s3");
    std::fs::create_dir_all(sc.0.join("empty")).unwrap();
    let r = scan(&delete_rule("r", &[sc.p("empty")]), &CleanGuards::default());
    assert_eq!((r.size_bytes, r.present), (Some(0), true));
}

#[test]
fn present_as_soon_as_one_of_several_paths_exists() {
    let sc = Scratch::new("s4");
    sc.file("b/x", 1);
    let r = scan(&delete_rule("r", &[sc.p("a"), sc.p("b")]), &CleanGuards::default());
    assert!(r.present);
}

#[test]
fn matches_a_filename_glob_and_a_wildcard_folder() {
    let sc = Scratch::new("s5");
    sc.file("Explorer/thumbcache_1.db", 5);
    sc.file("Explorer/iconcache.db", 50);
    sc.file("Profiles/ab12.default/cache/c", 7);
    let glob = scan(&delete_rule("r", &[sc.p(r"Explorer\thumbcache_*.db")]), &CleanGuards::default());
    assert_eq!((glob.size_bytes, glob.file_count), (Some(5), Some(1)));
    let folder = scan(&delete_rule("r", &[sc.p(r"Profiles\*\cache")]), &CleanGuards::default());
    assert_eq!(folder.size_bytes, Some(7));
}

#[test]
fn several_delete_actions_are_summed_and_their_lists_merged_biggest_first() {
    let sc = Scratch::new("s6");
    sc.file("a/1", 10);
    sc.file("b/2", 30);
    let r = rule(json!({ "actions": [
        { "type": "delete", "paths": [sc.p("a")] },
        { "type": "delete", "paths": [sc.p("b")] },
    ]}));
    let s = scan(&r, &CleanGuards::default());
    assert_eq!((s.size_bytes, s.file_count), (Some(40), Some(2)));
    assert_eq!(s.files.unwrap()[0].size_bytes, 30);
}

#[test]
fn lists_only_what_the_guards_let_through_and_counts_what_they_held() {
    let sc = Scratch::new("s7");
    sc.file("a/keep.log", 10);
    sc.file("a/gone.tmp", 20);
    let guards = CleanGuards { exclude_extensions: vec![".log".into()], ..CleanGuards::default() };
    let s = scan(&delete_rule("r", &[sc.p("a")]), &guards);
    assert_eq!((s.size_bytes, s.file_count, s.held_count), (Some(20), Some(1), 1));
    assert_eq!(s.files.unwrap().len(), 1);
}

#[test]
fn a_command_rule_has_nothing_to_measure_and_no_file_list() {
    let s = scan(&rule(json!({ "command": "ipconfig /flushdns" })), &CleanGuards::default());
    assert_eq!((s.size_bytes, s.file_count, s.present), (None, None, true));
    assert!(!s.files_listed && s.files.is_none());
}

#[test]
fn a_sqlite_vacuum_rule_reports_the_file_size() {
    let sc = Scratch::new("s8");
    database(&sc.p("db.sqlite"), 10);
    let size = std::fs::metadata(sc.p("db.sqlite")).unwrap().len();
    let r = rule(json!({ "actions": [{ "type": "sqlite.vacuum", "path": sc.p("db.sqlite") }] }));
    let s = scan(&r, &CleanGuards::default());
    assert_eq!((s.size_bytes, s.file_count, s.present), (Some(size), None, true));
}

#[test]
fn a_bespoke_action_resolves_a_wildcard_and_merges_every_profile() {
    let sc = Scratch::new("s9");
    sc.file("p/Profile 1/History", 100);
    sc.file("p/Profile 2/History", 200);
    let r = rule(json!({ "actions": [{ "type": "chrome.history", "path": sc.p(r"p\*\History") }] }));
    let s = scan(&r, &CleanGuards::default());
    assert_eq!((s.size_bytes, s.present, s.files_listed), (Some(300), true, false));
    assert!(rule_paths_exist(&r, &CleanGuards::default()));
}

#[test]
fn a_json_rule_is_present_only_when_the_address_resolves() {
    let sc = Scratch::new("s10");
    let path = sc.p("prefs.json");
    std::fs::write(&path, r#"{"a":{"b":1}}"#).unwrap();
    let at = |address: &str| {
        scan(
            &rule(json!({ "actions": [{ "type": "json", "path": path, "address": address }] })),
            &CleanGuards::default(),
        )
    };
    assert_eq!((at("a/b").size_bytes, at("a/b").present), (Some(13), true));
    assert_eq!((at("a/z").size_bytes, at("a/z").present), (Some(13), false));
}

#[test]
fn a_json_rule_with_no_address_is_an_error_not_a_silent_nothing() {
    let sc = Scratch::new("s11");
    std::fs::write(sc.p("x.json"), "{}").unwrap();
    let r2 = rule(json!({ "actions": [{ "type": "json", "path": sc.p("x.json"), "address": "" }] }));
    assert!(scan_rule(&r2, &CleanGuards::default(), &Cancel::never(), &mut |_| {}).is_err());
}

#[test]
fn a_winreg_rule_says_whether_any_of_its_keys_or_values_exist() {
    let key = TestKey::new();
    key.set("Sub", "v", "1");
    let at = |actions: Value| scan(&rule(json!({ "actions": actions })), &CleanGuards::default());
    let missing = at(json!([{ "type": "winreg", "key": key.path("Nope") }]));
    assert_eq!((missing.present, missing.size_bytes), (false, None));
    assert!(
        at(json!([{ "type": "winreg", "key": key.path("Nope") }, { "type": "winreg", "key": key.path("Sub") }]))
            .present
    );
    assert!(at(json!([{ "type": "winreg", "key": key.path("Sub"), "value": "v" }])).present);
    assert!(!at(json!([{ "type": "winreg", "key": key.path("Sub"), "value": "other" }])).present);
}

#[test]
fn a_wipe_rule_is_present_and_has_nothing_to_measure() {
    let wipe = load_builtin().unwrap().into_iter().find(|r| r.id == "system_empty_space").unwrap();
    let s = scan(&wipe, &CleanGuards::default());
    assert_eq!((s.size_bytes, s.present, s.files_listed), (None, true, false));
    assert!(rule_paths_exist(&wipe, &CleanGuards::default()));
}

#[test]
fn a_deep_scan_rule_is_measured_and_lists_its_matches() {
    let sc = Scratch::new("s12");
    sc.file("x/Thumbs.db", 40);
    sc.file("x/y/Thumbs.db", 2);
    sc.file("x/keep.txt", 9);
    let r = rule(json!({ "actions": [{ "type": "deepscan", "root": sc.p("x"), "patterns": ["^Thumbs\\.db$"] }] }));
    let s = scan(&r, &CleanGuards::default());
    assert_eq!((s.size_bytes, s.file_count, s.present), (Some(42), Some(2), true));
    assert!(s.files_listed && s.incomplete.is_none());
    assert_eq!(s.files.unwrap().len(), 2);
}

#[test]
fn a_deep_scan_reports_progress_tagged_with_the_rule() {
    let sc = Scratch::new("s13");
    for i in 0..5 {
        sc.file(&format!("x/{i}/Thumbs.db"), 1);
    }
    let r = rule(
        json!({ "id": "thumbs", "actions": [{ "type": "deepscan", "root": sc.p("x"), "patterns": ["^Thumbs"] }] }),
    );
    let mut seen = Vec::new();
    scan_rule(&r, &CleanGuards::default(), &Cancel::never(), &mut |p| seen.push(p.clone())).unwrap();
    assert!(!seen.is_empty());
    assert!(
        seen.iter().all(|e| matches!(e, Event::Progress { id, progress: RuleProgress::Walk(_) } if id == "thumbs"))
    );
}

// --------------------------------------------------------- the program gate

#[test]
fn a_rule_whose_program_is_not_installed_is_not_present_even_if_the_folder_exists() {
    let sc = Scratch::new("g1");
    sc.file("League/x", 10);
    let r = rule(json!({ "paths": [sc.p("League")], "requiresProgram": "League of Legends" }));
    let s = scan(&r, &installed(&["Steam"]));
    assert_eq!((s.size_bytes, s.file_count, s.present, s.accessible), (Some(0), Some(0), false, true));
    assert!(!rule_paths_exist(&r, &installed(&["Steam"])));
    // No list at all counts as not installed, as in 3.x.
    assert!(!scan(&r, &CleanGuards::default()).present);
}

#[test]
fn the_program_gate_ignores_case_on_both_sides() {
    let sc = Scratch::new("g2");
    sc.file("League/x", 10);
    let r = rule(json!({ "paths": [sc.p("League")], "requiresProgram": "League of Legends" }));
    let mut guards = installed(&[]);
    guards.installed_program_names.insert("LEAGUE OF LEGENDS".into());
    assert_eq!(scan(&r, &guards).size_bytes, Some(10));
    assert!(rule_paths_exist(&r, &guards));
    assert!(rule_paths_exist(&delete_rule("r", &[sc.p("League")]), &CleanGuards::default()));
}

/// Riot writes its own name with a space after it.
#[test]
fn a_space_around_an_installed_name_does_not_hide_its_rule() {
    let sc = Scratch::new("g3");
    sc.file("Riot/x", 10);
    let r = rule(json!({ "paths": [sc.p("Riot")], "requiresProgram": "Riot Client" }));
    assert!(rule_paths_exist(&r, &installed(&["Riot Client "])));
}

// ---------------------------------------------------------- rulePathsExist

#[test]
fn no_shipped_rule_breaks_the_pre_scan_check() {
    for r in load_builtin().unwrap() {
        let _ = rule_paths_exist(&r, &CleanGuards::default());
    }
}

#[test]
fn rule_paths_exist_reads_every_action_kind() {
    let sc = Scratch::new("e1");
    sc.file("here/x", 1);
    let g = CleanGuards::default();
    assert!(rule_paths_exist(&delete_rule("r", &[sc.p("here")]), &g));
    assert!(!rule_paths_exist(&delete_rule("r", &[sc.p("gone")]), &g));
    assert!(rule_paths_exist(&rule(json!({ "command": "x" })), &g));
    assert!(rule_paths_exist(
        &rule(json!({ "actions": [{ "type": "winreg", "key": r"HKCU\Software\PruneTest-none" }] })),
        &g
    ));
    assert!(!rule_paths_exist(&rule(json!({ "actions": [] })), &g));
    let mixed = rule(json!({ "actions": [
        { "type": "delete", "paths": [sc.p("gone")] },
        { "type": "chrome.history", "path": sc.p(r"here\x") },
    ]}));
    assert!(rule_paths_exist(&mixed, &g));
}

#[test]
fn a_double_star_path_is_present_only_once_something_matches() {
    let sc = Scratch::new("e2");
    let r = delete_rule("r", &[sc.p(r"base\**\*.log")]);
    assert!(!rule_paths_exist(&r, &CleanGuards::default()));
    sc.file("base/deep/er/a.log", 1);
    assert!(rule_paths_exist(&r, &CleanGuards::default()));
}

/// Makes a folder refuse to be listed or looked through, and puts it back.
struct Denied(String);

impl Denied {
    fn new(path: String) -> Denied {
        denied::by_permissions_alone();
        let user = std::env::var("USERNAME").unwrap();
        let ok = std::process::Command::new("icacls")
            .args([&path, "/inheritance:r", "/deny", &format!("{user}:(RD,RA,X,REA)")])
            .output()
            .unwrap();
        assert!(ok.status.success(), "{ok:?}");
        Denied(path)
    }
}

impl Drop for Denied {
    fn drop(&mut self) {
        let _ = std::process::Command::new("icacls").args([&self.0, "/reset", "/T", "/C"]).output();
    }
}

#[test]
fn a_denied_folder_reads_present_not_empty() {
    let sc = Scratch::new("e3");
    sc.file("locked/inner/x", 5);
    // The inner one too: it may have permissions of its own rather than what
    // it would inherit, and then the outer one does not keep anyone out of it.
    let _denied = [Denied::new(sc.p(r"locked\inner")), Denied::new(sc.p("locked"))];
    let r = delete_rule("r", &[sc.p(r"locked\inner")]);
    assert!(rule_paths_exist(&r, &CleanGuards::default()), "denied is there, not absent");
    let s = scan(&r, &CleanGuards::default());
    assert!(s.present);
    assert!(!s.accessible);
    assert_eq!(s.size_bytes, Some(0));
}

#[test]
fn overlapping_folders_are_counted_once_within_and_across_actions() {
    // A custom location and a folder inside it: the clean takes each file once.
    let sc = Scratch::new("o1");
    sc.file("work/a", 10);
    sc.file("work/sub/b", 20);
    let one = delete_rule("r", &[sc.p("work"), sc.p(r"work\sub"), sc.p("work")]);
    let two = rule(json!({ "actions": [
        { "type": "delete", "paths": [sc.p(r"work\sub")] },
        { "type": "delete", "paths": [sc.p(r"WORK")] },
    ]}));
    for r in [one, two] {
        let s = scan(&r, &CleanGuards::default());
        assert_eq!((s.size_bytes, s.file_count, s.files.map(|f| f.len())), (Some(30), Some(2), Some(2)), "{r:?}");
    }
}

// ---------------------------------------------------------------- executing

#[test]
fn files_are_quarantined_rather_than_deleted_and_count_as_moved() {
    let sc = Scratch::new("x1");
    sc.file("c/a", 10);
    let store = sc.store();
    let r = clean(&delete_rule("r", &[sc.p("c")]), &CleanGuards::default(), &store);
    assert_eq!((r.freed_bytes, r.moved_bytes), (0, 10));
    assert!(r.quarantine_batch.is_some());
    assert_eq!(store.list_batches().len(), 1);
    assert!(!r.vacuumed && !r.edited && r.wiped.is_none() && !r.ran_command && r.error.is_none());
    assert_eq!((r.registry_keys_removed, r.scheduled_for_restart), (None, None));
}

#[test]
fn delete_now_frees_and_the_recycle_bin_moves() {
    let sc = Scratch::new("x2");
    sc.file("c/a", 10);
    let r = clean(&delete_rule("r", &[sc.p("c")]), &delete_now(), &sc.store());
    assert_eq!((r.freed_bytes, r.moved_bytes), (10, 0));
    sc.file("c/a", 10);
    let recycle = CleanGuards { auto_quarantine: false, ..CleanGuards::default() };
    let r = clean(&delete_rule("r", &[sc.p("c")]), &recycle, &sc.store());
    assert_eq!((r.freed_bytes, r.moved_bytes, r.recycled), (0, 10, true));
}

#[test]
fn a_command_runs_with_no_batch_and_no_files_touched() {
    let sc = Scratch::new("x3");
    let store = sc.store();
    let r = clean(&rule(json!({ "command": "ipconfig /flushdns" })), &CleanGuards::default(), &store);
    assert!(r.ran_command);
    assert_eq!((r.freed_bytes, r.moved_bytes, r.quarantine_batch), (0, 0, None));
    assert!(store.list_batches().is_empty());
}

#[test]
fn a_command_that_is_not_allowed_is_an_error_on_the_result() {
    let sc = Scratch::new("x3b");
    let r =
        clean(&rule(json!({ "command": "definitely-not-a-windows-program" })), &CleanGuards::default(), &sc.store());
    assert!(r.ran_command && r.error.is_some(), "{r:?}");
}

#[test]
fn a_vacuum_is_marked_and_a_delete_is_not() {
    let sc = Scratch::new("x4");
    database(&sc.p("db.sqlite"), 200);
    sc.file("c/a", 10);
    let r = rule(json!({ "actions": [
        { "type": "delete", "paths": [sc.p("c")] },
        { "type": "sqlite.vacuum", "path": sc.p("db.sqlite") },
    ]}));
    let before = std::fs::metadata(sc.p("db.sqlite")).unwrap().len();
    let out = clean(&r, &delete_now(), &sc.store());
    let after = std::fs::metadata(sc.p("db.sqlite")).unwrap().len();
    assert!(out.vacuumed);
    assert_eq!(out.freed_bytes, 10 + (before - after), "freed is summed over both actions");
    assert!(before > after);
}

#[test]
fn a_json_edit_is_marked_edited() {
    let sc = Scratch::new("x5");
    std::fs::write(sc.p("p.json"), r#"{"a":1,"b":2}"#).unwrap();
    let r = rule(json!({ "actions": [{ "type": "json", "path": sc.p("p.json"), "address": "a" }] }));
    let out = clean(&r, &CleanGuards::default(), &sc.store());
    assert!(out.edited);
    assert_eq!(std::fs::read_to_string(sc.p("p.json")).unwrap(), r#"{"b":2}"#);
}

#[test]
fn a_winreg_rule_counts_keys_not_bytes_and_makes_one_batch() {
    let key = TestKey::new();
    key.set("One", "v", "1");
    key.set("Two", "v", "1");
    let sc = Scratch::new("x6");
    let store = sc.store();
    let r = rule(json!({ "actions": [
        { "type": "winreg", "key": key.path("One") },
        { "type": "winreg", "key": key.path("Two") },
    ]}));
    let out = clean(&r, &CleanGuards::default(), &store);
    assert_eq!(out.registry_keys_removed, Some(2));
    assert_eq!((out.freed_bytes, out.moved_bytes), (0, 0));
    assert_eq!(store.list_batches().len(), 1);
}

#[test]
fn a_locked_file_is_reported_not_thrown_and_one_scheduled_for_restart_is_counted_apart() {
    let sc = Scratch::new("x7");
    let locked = sc.file("c/locked", 7);
    sc.file("c/free", 3);
    let store = sc.store();
    let probe = |p: &str| (p == locked).then_some(Lock::Busy);
    let schedule = |_: &str| Ok(());
    let hooks = Hooks { lock: &probe, schedule: &schedule, ..Hooks::new(&store) };
    let r = delete_rule("r", &[sc.p("c")]);

    let out = execute_rule(&r, &delete_now(), &hooks, &Cancel::never(), &mut |_| {});
    assert_eq!((out.freed_bytes, out.skipped.len(), out.scheduled_for_restart), (3, 1, None));

    sc.file("c/free", 3);
    let guards = CleanGuards { delete_locked_on_restart: true, ..delete_now() };
    let out = execute_rule(&r, &guards, &hooks, &Cancel::never(), &mut |_| {});
    assert_eq!((out.freed_bytes, out.skipped.len(), out.scheduled_for_restart), (3, 0, Some(1)));
}

#[test]
fn a_deep_scan_rule_cleans_its_matches() {
    let sc = Scratch::new("x8");
    sc.file("x/y/Thumbs.db", 6);
    sc.file("x/y/keep", 1);
    let r = rule(json!({ "actions": [{ "type": "deepscan", "root": sc.p("x"), "patterns": ["^Thumbs\\.db$"] }] }));
    let out = clean(&r, &delete_now(), &sc.store());
    assert_eq!(out.freed_bytes, 6);
    assert!(!Path::new(&sc.p(r"x\y\Thumbs.db")).exists() && Path::new(&sc.p(r"x\y\keep")).exists());
}

#[test]
fn an_unknown_rule_id_is_an_error_entry_never_a_throw() {
    let sc = Scratch::new("x9");
    let store = sc.store();
    let mut names = Vec::new();
    let summary = with_hooks(&store, |hooks| {
        execute_rules_progressively(&[], &ids(&["nope"]), &CleanGuards::default(), hooks, &Cancel::never(), &mut |e| {
            if let Event::Cleaned { name, result, .. } = e {
                names.push((name.clone(), result.error.clone()));
            }
        })
    });
    assert_eq!((summary.total, summary.executed, summary.results.len()), (1, 1, 1));
    assert_eq!(names, [(None, Some("Unknown rule id \"nope\"".to_owned()))]);
}

#[test]
fn several_rules_are_summed_and_each_is_reported_with_its_name_and_category() {
    let sc = Scratch::new("x10");
    sc.file("a/x", 10);
    sc.file("b/x", 20);
    let rules = vec![delete_rule("a", &[sc.p("a")]), delete_rule("b", &[sc.p("b")])];
    let store = sc.store();
    let mut seen = Vec::new();
    let summary: ExecSummary = with_hooks(&store, |hooks| {
        execute_rules_progressively(&rules, &ids(&["a", "b"]), &delete_now(), hooks, &Cancel::never(), &mut |e| {
            // How far inside a rule it is has its own test.
            if matches!(e, Event::Progress { .. }) {
                return;
            }
            seen.push(match e {
                Event::Start { total } => format!("start {total}"),
                Event::Cleaned { name, category, result } => {
                    format!("{} {} {}", result.id, name.as_deref().unwrap(), category.as_deref().unwrap())
                }
                other => format!("{other:?}"),
            });
        })
    });
    assert_eq!(seen, ["start 2", "a A rule Test", "b A rule Test"]);
    assert_eq!((summary.freed_bytes, summary.moved_bytes, summary.aborted), (30, 0, false));
    sc.file("a/x", 5);
    let (freed, moved, results) = with_hooks(&store, |hooks| execute_rules(&rules, &ids(&["a"]), &delete_now(), hooks));
    assert_eq!((freed, moved, results.len()), (5, 0, 1));
}

#[test]
fn freed_and_moved_never_mix() {
    let sc = Scratch::new("x11");
    sc.file("q/x", 100);
    database(&sc.p("db.sqlite"), 200);
    let r = rule(json!({ "actions": [
        { "type": "delete", "paths": [sc.p("q")] },
        { "type": "sqlite.vacuum", "path": sc.p("db.sqlite") },
    ]}));
    let before = std::fs::metadata(sc.p("db.sqlite")).unwrap().len();
    let out = clean(&r, &CleanGuards::default(), &sc.store());
    let after = std::fs::metadata(sc.p("db.sqlite")).unwrap().len();
    assert_eq!((out.moved_bytes, out.freed_bytes), (100, before - after));
}

#[test]
fn a_cancelled_clean_finishes_the_rule_in_flight_and_starts_no_other() {
    let sc = Scratch::new("x12");
    sc.file("a/1", 1);
    sc.file("a/2", 1);
    sc.file("b/1", 1);
    let rules = vec![delete_rule("a", &[sc.p("a")]), delete_rule("b", &[sc.p("b")])];
    let store = sc.store();
    let cancel = Cancel::new();
    let stop = cancel.clone();
    // The lock probe runs inside the first rule: Stop is pressed mid-rule.
    let probe = move |_: &str| {
        stop.cancel();
        None
    };
    let hooks = Hooks { lock: &probe, ..Hooks::new(&store) };
    let summary = execute_rules_progressively(&rules, &ids(&["a", "b"]), &delete_now(), &hooks, &cancel, &mut |_| {});
    assert_eq!((summary.aborted, summary.executed, summary.freed_bytes), (true, 1, 2));
    assert!(Path::new(&sc.p(r"b\1")).exists());
}

#[test]
fn a_clean_stopped_before_it_starts_touches_nothing() {
    let sc = Scratch::new("x13");
    sc.file("a/1", 1);
    let rules = vec![delete_rule("a", &[sc.p("a")])];
    let cancel = Cancel::new();
    cancel.cancel();
    let store = sc.store();
    let summary = with_hooks(&store, |hooks| {
        execute_rules_progressively(&rules, &ids(&["a"]), &delete_now(), hooks, &cancel, &mut |_| {})
    });
    assert_eq!((summary.aborted, summary.executed), (true, 0));
    assert!(Path::new(&sc.p(r"a\1")).exists());
}

// ------------------------------------------------------------- the wipe rule

fn wipe_rule() -> Rule {
    load_builtin().unwrap().into_iter().find(|r| r.id == "system_empty_space").unwrap()
}

fn wiped(guards: &CleanGuards) -> Wiped {
    Wiped {
        drive: "C:".into(),
        bytes_written: 10,
        total_bytes: 10,
        elapsed_ms: 2,
        reason: None,
        passes: guards.wipe_passes,
        pattern: Pattern::Zeros,
    }
}

#[test]
fn the_wipe_rule_is_risky_and_asked_about_every_time() {
    let r = wipe_rule();
    assert_eq!((r.category.as_str(), r.name.as_str()), ("Windows", "Free disk space"));
    assert!(!r.recommended && !r.is_safe && r.confirm_every_time);
}

#[test]
fn the_wipe_frees_nothing_carries_its_result_and_streams_its_progress() {
    let sc = Scratch::new("w1");
    let store = sc.store();
    let calls = Cell::new(0);
    let fake = |guards: &CleanGuards, _: &Cancel, on_progress: &mut dyn FnMut(&wipe::Progress)| {
        calls.set(calls.get() + 1);
        on_progress(&wipe::Progress {
            bytes_written: 5,
            total_bytes: 10,
            elapsed_ms: 1,
            pass: 1,
            passes: 1,
            pattern: Pattern::Zeros,
        });
        Ok(wiped(guards))
    };
    let hooks = Hooks { wipe: &fake, ..Hooks::new(&store) };
    let rules = [wipe_rule()];
    for removal in [Removal::Quarantine, Removal::Delete] {
        let guards = CleanGuards { removal, ..CleanGuards::default() };
        let mut tagged = Vec::new();
        let summary = execute_rules_progressively(
            &rules,
            &ids(&["system_empty_space"]),
            &guards,
            &hooks,
            &Cancel::never(),
            &mut |e| {
                if let Event::Progress { id, progress: RuleProgress::Wipe(p) } = e {
                    tagged.push((id.clone(), p.bytes_written));
                }
            },
        );
        assert_eq!(tagged, [("system_empty_space".to_owned(), 5)]);
        assert_eq!((summary.freed_bytes, summary.moved_bytes), (0, 0));
        assert_eq!(summary.results[0].wiped.as_ref().map(|w| w.bytes_written), Some(10));
    }
    assert_eq!(calls.get(), 2);
}

#[test]
fn stop_reaches_the_wipe_and_a_wipe_that_cannot_run_is_an_error_entry() {
    let sc = Scratch::new("w2");
    let store = sc.store();
    let cancel = Cancel::new();
    let stop = cancel.clone();
    let fake = move |_: &CleanGuards, given: &Cancel, _: &mut dyn FnMut(&wipe::Progress)| {
        stop.cancel();
        assert!(given.is_cancelled());
        Err(WipeError::AlreadyRunning)
    };
    let hooks = Hooks { wipe: &fake, ..Hooks::new(&store) };
    let out = execute_rule(&wipe_rule(), &CleanGuards::default(), &hooks, &cancel, &mut |_| {});
    assert_eq!(out.error.as_deref(), Some("A free-space wipe is already running."));
    assert!(out.wiped.is_none());
}

#[test]
fn a_wipe_result_is_written_the_way_3x_wrote_it() {
    let done = Wiped { reason: Some(Stopped::Aborted), ..wiped(&CleanGuards::default()) };
    assert_eq!(
        serde_json::to_value(done).unwrap(),
        json!({ "drive": "C:", "bytesWritten": 10, "totalBytes": 10, "elapsedMs": 2,
                "aborted": true, "reason": "aborted", "passes": 1, "pattern": "zeros" })
    );
}

// -------------------------------------------------------------- progressive

#[test]
fn a_progressive_scan_hands_each_rule_over_as_it_is_known() {
    let sc = Scratch::new("p1");
    sc.file("a/x", 3);
    let rules = vec![delete_rule("a", &[sc.p("a")]), delete_rule("b", &[sc.p("b")])];
    let mut seen = Vec::new();
    let summary = scan_rules_progressively(&rules, &CleanGuards::default(), &Cancel::never(), &mut |e| {
        seen.push(e.clone());
    })
    .unwrap();
    assert_eq!((summary.total, summary.scanned, summary.aborted), (2, 2, false));
    assert!(matches!(seen[0], Event::Start { total: 2 }));
    assert!(
        matches!(&seen[1], Event::Scanned(r) if r.id == "a" && *r == Box::new(scan(&rules[0], &CleanGuards::default())))
    );
    assert!(matches!(&seen[2], Event::Scanned(r) if r.id == "b" && !r.present));
}

#[test]
fn a_cancelled_scan_emits_no_partial_rule() {
    let sc = Scratch::new("p2");
    for i in 0..20 {
        sc.file(&format!("x/{i}/Thumbs.db"), 1);
    }
    let walk =
        rule(json!({ "id": "walk", "actions": [{ "type": "deepscan", "root": sc.p("x"), "patterns": ["^Thumbs"] }] }));
    let rules = vec![walk, delete_rule("after", &[sc.p("x")])];
    let cancel = Cancel::new();
    let stop = cancel.clone();
    let emitted = Cell::new(0);
    let summary = scan_rules_progressively(&rules, &CleanGuards::default(), &cancel, &mut |e| match e {
        Event::Progress { .. } => stop.cancel(),
        Event::Scanned(_) => emitted.set(emitted.get() + 1),
        _ => {}
    })
    .unwrap();
    assert_eq!((summary.aborted, summary.scanned, emitted.get()), (true, 0, 0));
}

// ----------------------------------------------------- preview equals clean

/// A small deterministic generator, so a failure names a seed that reproduces it.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
        (self.0 >> 33) % n
    }
}

#[test]
fn preview_equals_clean_across_random_rule_sets() {
    const NAMES: [&str; 6] = ["a.tmp", "b.log", "thumbcache_1.db", "keep.bak", "c", "Thumbs.db"];
    const DIRS: [&str; 5] = ["cache", "cache/sub", "logs", "p1/cache", "p2/cache"];
    for seed in 0..25u64 {
        let mut rng = Rng(seed + 1);
        let sc = Scratch::new(&format!("prop{seed}"));
        for _ in 0..rng.below(14) + 1 {
            let dir = DIRS[rng.below(DIRS.len() as u64) as usize];
            let name = NAMES[rng.below(NAMES.len() as u64) as usize];
            sc.file(&format!("tree/{dir}/{name}"), rng.below(50) as usize);
        }
        let pool =
            [r"tree\cache", r"tree\logs\*.log", r"tree\*\cache", r"tree\**\*.tmp", r"tree\cache\sub", r"tree\missing"];
        let paths: Vec<String> =
            (0..rng.below(3) + 1).map(|_| sc.p(pool[rng.below(pool.len() as u64) as usize])).collect();
        let exclude: Vec<&str> = if rng.below(2) == 0 { vec!["keep.bak"] } else { vec![] };
        let actions = vec![Action::Delete {
            paths,
            exclude_names: exclude.iter().map(|s| (*s).to_owned()).collect(),
            files_only: rng.below(4) == 0,
            user_defined: false,
        }];
        let mut r = delete_rule("r", &[]);
        r.actions = actions;
        let guards = CleanGuards {
            exclude_extensions: if rng.below(3) == 0 { vec![".log".into()] } else { vec![] },
            ..delete_now()
        };
        let preview = scan(&r, &guards);
        let done = clean(&r, &guards, &sc.store());
        assert_eq!(Some(done.freed_bytes), preview.size_bytes, "seed {seed}: {r:?}");
        let again = scan(&r, &guards);
        assert_eq!((again.size_bytes, again.file_count), (Some(0), Some(0)), "seed {seed}: left behind");
        assert_eq!(again.held_count, preview.held_count, "seed {seed}: held files must survive");
    }
}

#[test]
fn every_event_a_scan_of_the_shipped_rules_emits_names_a_shipped_rule() {
    // The real rules against the real profile, read-only, stopped before the
    // profile-wide walks.
    let rules: Vec<Rule> = load_builtin()
        .unwrap()
        .into_iter()
        .filter(|r| !r.actions.iter().any(|a| matches!(a, Action::Deepscan { .. })))
        .take(12)
        .collect();
    let mut count = 0;
    let summary = engine::scan_rules_progressively(&rules, &CleanGuards::default(), &Cancel::never(), &mut |e| {
        if let Event::Scanned(r) = e {
            assert!(rules.iter().any(|rule| rule.id == r.id));
            count += 1;
        }
    })
    .unwrap();
    assert_eq!((summary.scanned, count), (rules.len(), rules.len()));
}

// ------------------------------------------------------------ the Recycle Bin

/// Never the real one: a folder dressed as a bin, and an "empty" that clears it.
fn fake_bin(sc: &Scratch) -> PathBuf {
    sc.file("bin/desktop.ini", 50);
    sc.file("bin/$IAAAAAA.txt", 100);
    sc.file("bin/$RAAAAAA.txt", 1000);
    sc.file("bin/$IBBBBBB", 100);
    sc.file("bin/$RBBBBBB/inner/deep.bin", 2000);
    sc.0.join("bin")
}

fn bin_rule() -> Rule {
    load_builtin().unwrap().into_iter().find(|r| r.id == "recycle_bin").unwrap()
}

fn clear(bin: &Path) {
    for entry in std::fs::read_dir(bin).unwrap().flatten() {
        if entry.file_name().to_string_lossy().starts_with('$') {
            let _ = std::fs::remove_file(entry.path()).or_else(|_| std::fs::remove_dir_all(entry.path()));
        }
    }
}

#[test]
fn the_bin_is_counted_as_explorer_counts_it() {
    let sc = Scratch::new("bin-count");
    let bin = recycle_bin::measure(&[fake_bin(&sc), sc.0.join("never-used-on-this-drive")]);
    assert_eq!((bin.size_bytes, bin.items.len()), (3000, 2));
}

#[test]
fn emptying_the_bin_frees_space_whatever_the_removal_setting_says() {
    for guards in [
        delete_now(),
        CleanGuards::default(),
        CleanGuards { auto_quarantine: false, ..CleanGuards::default() },
        CleanGuards { skip_recent_hours: 24.0, ..CleanGuards::default() },
    ] {
        let sc = Scratch::new("bin-empty");
        let bin = fake_bin(&sc);
        let store = sc.store();
        let calls = Cell::new(0);
        let folders = || vec![bin.clone()];
        let empty = || {
            calls.set(calls.get() + 1);
            clear(&bin);
            Ok(())
        };
        let hooks = Hooks { bin_folders: &folders, empty_bin: &empty, ..Hooks::new(&store) };
        let done = execute_rule(&bin_rule(), &guards, &hooks, &Cancel::never(), &mut |_| {});
        assert_eq!((done.freed_bytes, done.moved_bytes, calls.get()), (3000, 0, 1));
        assert!(done.skipped.is_empty() && done.error.is_none() && done.quarantine_batch.is_none() && !done.recycled);
        // Already empty: Windows is not asked again.
        let again = execute_rule(&bin_rule(), &guards, &hooks, &Cancel::never(), &mut |_| {});
        assert_eq!((again.freed_bytes, again.error, calls.get()), (0, None, 1));
    }
}

#[test]
fn what_windows_leaves_in_the_bin_is_said_and_never_counted() {
    let sc = Scratch::new("bin-left");
    let bin = fake_bin(&sc);
    let store = sc.store();
    let folders = || vec![bin.clone()];
    let empty = || {
        std::fs::remove_file(bin.join("$RAAAAAA.txt")).unwrap();
        Err(std::io::Error::other("no shell"))
    };
    let hooks = Hooks { bin_folders: &folders, empty_bin: &empty, ..Hooks::new(&store) };
    let done = execute_rule(&bin_rule(), &delete_now(), &hooks, &Cancel::never(), &mut |_| {});
    assert_eq!(done.freed_bytes, 1000);
    assert_eq!(done.error.as_deref(), Some("Windows left 1 item in the Recycle Bin: no shell"));
}

#[test]
fn with_overwriting_on_a_file_that_refuses_it_keeps_the_bin_as_it_is() {
    let sc = Scratch::new("bin-shred");
    let bin = fake_bin(&sc);
    let store = sc.store();
    let guards = CleanGuards { overwrite_passes: 3, ..delete_now() };
    let folders = || vec![bin.clone()];
    let refuse = |files: &[Candidate], passes: u32| {
        assert_eq!((files.len(), passes), (2, 3));
        (Vec::new(), vec![FailedFile { path: files[0].path.clone(), reason: "in use".into() }])
    };
    let never = || panic!("emptied without overwriting");
    let hooks = Hooks { bin_folders: &folders, remove: &refuse, empty_bin: &never, ..Hooks::new(&store) };
    let done = execute_rule(&bin_rule(), &guards, &hooks, &Cancel::never(), &mut |_| {});
    assert_eq!((done.freed_bytes, done.skipped.len()), (0, 1));

    // Really overwritten, then emptied: the bookkeeping goes too.
    let empty = || {
        clear(&bin);
        Ok(())
    };
    let hooks = Hooks { bin_folders: &folders, empty_bin: &empty, ..Hooks::new(&store) };
    let done = execute_rule(&bin_rule(), &guards, &hooks, &Cancel::never(), &mut |_| {});
    assert_eq!((done.freed_bytes, done.error), (3000, None));
    assert!(!bin.join("$IAAAAAA.txt").exists());
}

#[test]
fn the_bin_is_emptied_first_so_what_the_same_clean_sends_there_stays() {
    let sc = Scratch::new("bin-first");
    sc.file("cache/a.tmp", 10);
    let bin = fake_bin(&sc);
    let store = sc.store();
    let rules = [delete_rule("cache", &[sc.p("cache")]), bin_rule()];
    let folders = || vec![bin.clone()];
    let empty = || {
        clear(&bin);
        Ok(())
    };
    let recycle = |paths: &[String]| {
        std::fs::rename(&paths[0], bin.join("$RCCCCCC.tmp")).unwrap();
        RecycleOutcome { recycled: paths.to_vec(), failed: Vec::new(), error: None }
    };
    let hooks = Hooks { bin_folders: &folders, empty_bin: &empty, recycle: &recycle, ..Hooks::new(&store) };
    let guards = CleanGuards { auto_quarantine: false, ..CleanGuards::default() };
    let (freed, moved, results) = execute_rules(&rules, &ids(&["cache", "recycle_bin"]), &guards, &hooks);
    assert_eq!((freed, moved), (3000, 10));
    assert_eq!(results.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["recycle_bin", "cache"]);
    assert!(bin.join("$RCCCCCC.tmp").exists(), "still there to be taken back out");
}

#[test]
fn searches_of_the_same_folder_are_walked_once_and_sized_as_they_would_be_alone() {
    let t = Scratch::new("shared-walk");
    let root = t.0.join("home");
    std::fs::create_dir_all(root.join("sub")).unwrap();
    std::fs::write(root.join("sub/a.bak"), "four").unwrap();
    std::fs::write(root.join("sub/b.swp"), "seven!!").unwrap();
    let deep = |id: &str, pattern: &str| {
        let action = json!({ "type": "deepscan", "root": root.to_str().unwrap(), "patterns": [pattern] });
        rule(json!({ "id": id, "actions": [action] }))
    };
    let rules = vec![deep("backups", r"\.bak$"), deep("swaps", r"\.swp$")];
    let (mut walking, mut sized) = (Vec::new(), Vec::new());
    scan_rules_progressively(&rules, &CleanGuards::default(), &Cancel::never(), &mut |e| match e {
        Event::Progress { id, .. } => walking.push(id.clone()),
        Event::Scanned(found) => sized.push((found.id.clone(), found.size_bytes, found.file_count)),
        _ => {}
    })
    .unwrap();
    assert!(!walking.is_empty() && walking.iter().all(|id| id == "backups"), "{walking:?}");
    assert_eq!(sized, [("backups".to_owned(), Some(4), Some(1)), ("swaps".to_owned(), Some(7), Some(1))]);
}

#[test]
fn a_clean_says_how_many_of_a_rules_files_it_has_been_through() {
    for (name, guards) in [("delete", delete_now()), ("keep", CleanGuards::default())] {
        let sc = Scratch::new(&format!("steps-{name}"));
        for i in 0..450 {
            sc.file(&format!("cache/{i}.tmp"), 4);
        }
        let store = sc.store();
        let mut seen = Vec::new();
        let done = with_hooks(&store, |hooks| {
            execute_rule(&delete_rule("r", &[sc.p("cache")]), &guards, hooks, &Cancel::never(), &mut |e| {
                if let Event::Progress { progress: RuleProgress::Remove { done, total }, .. } = e {
                    seen.push((*done, *total));
                }
            })
        });
        assert_eq!(done.freed_bytes + done.moved_bytes, 1800, "{name}: the clean itself is as before");
        let total = seen.first().expect("it says something").1;
        assert_eq!(seen.first(), Some(&(0, total)), "{name}: {seen:?}");
        assert_eq!(seen.last(), Some(&(total, total)), "{name}: {seen:?}");
        assert!(seen.windows(2).all(|w| w[0].0 <= w[1].0 && w[0].1 == w[1].1), "{name}: never goes back: {seen:?}");
        assert!(seen.len() > 2, "{name}: more than the two ends: {seen:?}");
        assert!(seen.windows(2).all(|w| w[0] != w[1]), "{name}: nothing is said twice: {seen:?}");
    }
}
