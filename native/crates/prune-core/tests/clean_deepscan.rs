//! The "Deep scan" cleaner (3.x `cleanerActions/deepscan.js`): file-name patterns
//! looked for everywhere under a folder. Every test builds a real tree in a temp
//! folder and deletes only inside it.
#![cfg(windows)]

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use prune_core::clean::actions::deepscan::{
    self, BACKUP, DEFAULT_LIMITS, DS_STORE, DeepTarget, Limits, Progress, THUMBS_DB, TMP, Truncated, VIM_SWAP_USER,
    Watch, find_files, own_folders,
};
use prune_core::clean::actions::{ActionResult, Hooks};
use prune_core::clean::cancel::Cancel;
use prune_core::clean::glob::FoundFile;
use prune_core::clean::guards::{CleanGuards, Removal};
use prune_core::clean::rules::{Action, load_builtin};
use prune_core::removal::quarantine::Store;

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("PruneTest-{}-deep-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("root")).unwrap();
        Scratch(dir)
    }
    fn root(&self) -> PathBuf {
        self.0.join("root")
    }
    fn path(&self, rel: &str) -> PathBuf {
        rel.split('/').fold(self.root(), |p, part| p.join(part))
    }
    /// A file under the root, last written 100 hours ago.
    fn touch(&self, rel: &str, body: &str) -> PathBuf {
        self.touch_aged(rel, body, 100)
    }
    fn touch_aged(&self, rel: &str, body: &str, hours: u64) -> PathBuf {
        let full = self.path(rel);
        std::fs::create_dir_all(full.parent().unwrap()).unwrap();
        std::fs::write(&full, body).unwrap();
        let when = SystemTime::now() - Duration::from_secs(hours * 3600);
        std::fs::File::options().write(true).open(&full).unwrap().set_modified(when).unwrap();
        full
    }
    fn store(&self) -> Store {
        Store { root: self.0.join("quarantine"), stats: self.0.join("stats.json") }
    }
    /// A target over the root with the given patterns, skipping nothing of its own.
    fn target(&self, patterns: &[&str]) -> DeepTarget {
        let patterns: Vec<String> = patterns.iter().map(|p| (*p).to_owned()).collect();
        let mut target = DeepTarget::new(&s(&self.root()), &patterns).unwrap();
        target.skip_dirs = Vec::new();
        target
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn s(p: &Path) -> String {
    p.display().to_string()
}

fn junction(link: &Path, target: &Path) {
    let ok = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(link)
        .arg(target)
        .output()
        .unwrap()
        .status
        .success();
    assert!(ok, "mklink /J failed");
}

fn names(sc: &Scratch, files: &[FoundFile]) -> Vec<String> {
    let prefix = format!(r"{}\", sc.root().display());
    let mut v: Vec<String> =
        files.iter().map(|f| f.path.strip_prefix(&prefix).unwrap_or(&f.path).replace('\\', "/")).collect();
    v.sort();
    v
}

fn find(sc: &Scratch, patterns: &[&str]) -> deepscan::FindResult {
    find_files(&sc.target(patterns), &[], &Cancel::never(), &mut ())
}

fn found(sc: &Scratch, patterns: &[&str]) -> Vec<String> {
    names(sc, &find(sc, patterns).files)
}

// ----------------------------------------- the standard deep-scan patterns

#[test]
fn backup_is_bak_in_any_case_or_one_to_four_letters_then_a_tilde_at_the_end() {
    let sc = Scratch::new("p1");
    for f in ["a/notes.bak", "a2/NOTES.BAK", "b/deep/er/config.Bak", "c/file.txt~", "c/x~"] {
        sc.touch(f, "x");
    }
    for f in ["d/notes.bak.txt", "d/backup.doc", "d/12345~"] {
        sc.touch(f, "x");
    }
    assert_eq!(found(&sc, BACKUP), ["a/notes.bak", "a2/NOTES.BAK", "b/deep/er/config.Bak", "c/file.txt~", "c/x~"]);
}

#[test]
fn tmp_is_only_words_and_powerpoints_autosaves_not_every_tmp() {
    let sc = Scratch::new("p2");
    for f in ["w/~wra0001.tmp", "w/~WRL1234.TMP", "p/ppt0001.tmp", "p/PPT9999.tmp"] {
        sc.touch(f, "x");
    }
    for f in ["o/random.tmp", "o/~wr1234.tmp", "o/ppt001.tmp", "o/ppt00012.tmp"] {
        sc.touch(f, "x");
    }
    assert_eq!(found(&sc, TMP), ["p/PPT9999.tmp", "p/ppt0001.tmp", "w/~WRL1234.TMP", "w/~wra0001.tmp"]);
}

#[test]
fn vim_swap_is_swn_swo_swp_at_the_end() {
    let sc = Scratch::new("p3");
    for f in ["v/.notes.txt.swp", "v/.notes.txt.swo", "v/.notes.txt.swn", "v/.notes.txt.swx", "v/swap", "v/.htpasswd"] {
        sc.touch(f, "x");
    }
    assert_eq!(found(&sc, VIM_SWAP_USER), ["v/.notes.txt.swn", "v/.notes.txt.swo", "v/.notes.txt.swp"]);
}

#[test]
fn ds_store_and_thumbs_db_match_the_whole_name_only() {
    let sc = Scratch::new("p4");
    for f in ["m/.DS_Store", "m/x.DS_Store", "t/Thumbs.db", "t2/thumbs.DB", "t/Thumbs.db.old"] {
        sc.touch(f, "x");
    }
    assert_eq!(found(&sc, DS_STORE), ["m/.DS_Store"]);
    assert_eq!(found(&sc, THUMBS_DB), ["t/Thumbs.db", "t2/thumbs.DB"]);
}

#[test]
fn patterns_match_the_name_only() {
    let sc = Scratch::new("p5");
    sc.touch("old.bak/inside.txt", "x");
    assert!(found(&sc, BACKUP).is_empty());
}

#[test]
fn a_name_with_letters_outside_ascii_still_matches_by_its_ending() {
    let sc = Scratch::new("p6");
    sc.touch("g/\u{3c3}\u{3b7}\u{3bc}\u{3b5}\u{3b9}\u{3ce}\u{3c3}\u{3b5}\u{3b9}\u{3c2}.bak", "x");
    sc.touch("g/.\u{3c3}.swp", "x");
    assert_eq!(found(&sc, BACKUP).len(), 1);
    assert_eq!(found(&sc, VIM_SWAP_USER).len(), 1);
}

#[test]
fn the_pattern_sets_are_the_ones_the_shipped_rules_use() {
    let used: Vec<Vec<String>> = load_builtin()
        .unwrap()
        .iter()
        .flat_map(|r| &r.actions)
        .filter_map(|a| match a {
            Action::Deepscan { patterns, .. } => Some(patterns.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(used.len(), 5);
    for set in [BACKUP, TMP, VIM_SWAP_USER, DS_STORE, THUMBS_DB] {
        assert!(used.iter().any(|u| u.iter().map(String::as_str).eq(set.iter().copied())), "{set:?}");
    }
}

#[test]
fn a_pattern_that_cannot_be_understood_is_an_error_not_an_empty_result() {
    assert!(DeepTarget::new("C:\\x", &["(".to_owned()]).is_err());
}

#[test]
fn descends_into_every_subfolder_including_node_modules_and_git() {
    let sc = Scratch::new("w1");
    sc.touch("proj/node_modules/pkg/index.js.bak", "x");
    sc.touch("proj/.git/hooks/pre-commit.bak", "x");
    assert_eq!(found(&sc, BACKUP), ["proj/.git/hooks/pre-commit.bak", "proj/node_modules/pkg/index.js.bak"]);
}

#[test]
fn reports_size_and_modified_time_for_each_match() {
    let sc = Scratch::new("w2");
    sc.touch("a/notes.bak", "12345");
    let files = find(&sc, BACKUP).files;
    assert_eq!(files[0].size_bytes, 5);
    assert!(files[0].mtime_ms > 0);
}

// ------------------------------------------------- what the walk will not do

#[test]
fn does_not_follow_a_directory_link_out_of_the_tree() {
    let sc = Scratch::new("n1");
    let outside = sc.0.join("outside");
    std::fs::create_dir_all(&outside).unwrap();
    std::fs::write(outside.join("secret.bak"), "x").unwrap();
    junction(&sc.path("escape"), &outside);
    sc.touch("real/kept.bak", "x");
    assert_eq!(found(&sc, BACKUP), ["real/kept.bak"]);
    assert!(outside.join("secret.bak").exists());
}

#[test]
fn skips_excluded_folders_and_never_enters_them() {
    let sc = Scratch::new("n2");
    sc.touch("keep/a.bak", "x");
    sc.touch("mine/b.bak", "x");
    let r = find_files(&sc.target(BACKUP), &[s(&sc.path("mine"))], &Cancel::never(), &mut ());
    assert_eq!(names(&sc, &r.files), ["keep/a.bak"]);
}

#[test]
fn skips_prunes_own_folders_wherever_they_are_and_nothing_merely_beside_them() {
    let sc = Scratch::new("n3");
    sc.touch("prune-data/batch/x.bak", "x");
    sc.touch("elsewhere/y.bak", "x");
    sc.touch("prune-data-2/z.bak", "x");
    let mut target = sc.target(BACKUP);
    target.skip_dirs = vec![s(&sc.path("prune-data"))];
    let r = find_files(&target, &[], &Cancel::never(), &mut ());
    assert_eq!(names(&sc, &r.files), ["elsewhere/y.bak", "prune-data-2/z.bak"]);
}

#[test]
fn by_default_it_skips_the_quarantine_and_the_data_folder() {
    let target = DeepTarget::new("C:\\x", &[]).unwrap();
    assert_eq!(target.skip_dirs, own_folders());
    let quarantine = s(&prune_core::data_dirs::quarantine_root());
    let settings = s(prune_core::settings::settings_path().parent().unwrap());
    assert!(own_folders().contains(&quarantine) && own_folders().contains(&settings));
    assert_eq!(target.limits, DEFAULT_LIMITS);
}

#[test]
fn survives_a_folder_that_is_not_there() {
    let sc = Scratch::new("n4");
    let target = DeepTarget::new(&s(&sc.path("does-not-exist")), &["a".to_owned()]).unwrap();
    let r = find_files(&target, &[], &Cancel::never(), &mut ());
    assert!(r.files.is_empty());
    assert!(!r.root_readable);
}

// --------------------------------------------------------------------- caps

fn capped(sc: &Scratch, limits: Limits) -> deepscan::FindResult {
    let mut target = sc.target(BACKUP);
    target.limits = limits;
    find_files(&target, &[], &Cancel::never(), &mut ())
}

#[test]
fn stops_at_the_entry_cap_and_says_it_did_keeping_what_it_found() {
    let sc = Scratch::new("c1");
    for i in 0..20 {
        sc.touch(&format!("f{i}.bak"), "x");
    }
    let r = capped(&sc, Limits { max_entries: 5, ..DEFAULT_LIMITS });
    assert_eq!(r.truncated, Some(Truncated::Entries));
    assert!(!r.files.is_empty() && r.files.len() < 20);
}

#[test]
fn stops_at_the_match_cap() {
    let sc = Scratch::new("c2");
    for i in 0..10 {
        sc.touch(&format!("f{i}.bak"), "x");
    }
    let r = capped(&sc, Limits { max_matches: 3, ..DEFAULT_LIMITS });
    assert_eq!(r.truncated, Some(Truncated::Matches));
    assert_eq!(r.files.len(), 3);
}

#[test]
fn stops_at_the_depth_cap_without_going_deeper() {
    let sc = Scratch::new("c3");
    sc.touch("a/b/c/d/deep.bak", "x");
    sc.touch("a/shallow.bak", "x");
    let r = capped(&sc, Limits { max_depth: 2, ..DEFAULT_LIMITS });
    assert_eq!(names(&sc, &r.files), ["a/shallow.bak"]);
    assert_eq!(r.truncated, Some(Truncated::Depth));
}

#[test]
fn stops_at_the_time_cap() {
    let sc = Scratch::new("c4");
    sc.touch("d/f.bak", "x");
    let r = capped(&sc, Limits { max_ms: 0, ..DEFAULT_LIMITS });
    assert_eq!(r.truncated, Some(Truncated::Time));
}

#[test]
fn a_complete_walk_is_not_truncated() {
    let sc = Scratch::new("c5");
    sc.touch("a.bak", "x");
    assert_eq!(find(&sc, BACKUP).truncated, None);
}

#[test]
fn limits_report_incomplete_not_total() {
    let sc = Scratch::new("c6");
    for i in 0..10 {
        sc.touch(&format!("f{i}.bak"), "x");
    }
    let mut target = sc.target(BACKUP);
    target.limits = Limits { max_entries: 3, ..DEFAULT_LIMITS };
    let r = deepscan::scan(&target, &CleanGuards::default(), &Cancel::never(), &mut ());
    assert_eq!(r.incomplete, Some(Truncated::Entries));
    assert_eq!(Truncated::Entries.as_str(), "entries");
    assert_eq!(Truncated::Cancelled.as_str(), "aborted", "the word 3.x sends");
}

#[test]
fn stops_promptly_when_cancelled_and_says_so() {
    let sc = Scratch::new("c7");
    for i in 0..30 {
        sc.touch(&format!("d{i}/f.bak"), "x");
    }
    let cancel = Cancel::new();
    cancel.cancel();
    let r = find_files(&sc.target(BACKUP), &[], &cancel, &mut ());
    assert_eq!(r.truncated, Some(Truncated::Cancelled));
    assert!(r.files.is_empty());
}

/// Records what the walk tells its caller, and can act on it.
#[derive(Default)]
struct Spy {
    progress: Vec<Progress>,
    matched: Vec<FoundFile>,
    asked: Vec<String>,
    refuse: Option<&'static str>,
    cancel_on_first_match: Option<Cancel>,
}

impl Watch for Spy {
    fn skip_dir(&mut self, dir: &str) -> bool {
        self.asked.push(dir.to_owned());
        self.refuse.is_some_and(|end| dir.ends_with(end))
    }
    fn on_match(&mut self, file: &FoundFile) {
        self.matched.push(file.clone());
        if let Some(cancel) = &self.cancel_on_first_match {
            cancel.cancel();
        }
    }
    fn on_progress(&mut self, progress: Progress) {
        self.progress.push(progress);
    }
}

#[test]
fn a_cancelled_walk_returns_no_figure() {
    let sc = Scratch::new("c8");
    for i in 0..30 {
        sc.touch(&format!("d{i}/f.bak"), "12345");
    }
    let cancel = Cancel::new();
    let mut spy = Spy { cancel_on_first_match: Some(cancel.clone()), ..Spy::default() };
    let r = deepscan::scan(&sc.target(BACKUP), &CleanGuards::default(), &cancel, &mut spy);
    assert_eq!(r.incomplete, Some(Truncated::Cancelled));
    assert_eq!((r.size_bytes, r.file_count, r.held_count), (0, 0, 0));
    assert!(r.files.is_empty());
    assert_eq!(spy.matched.len(), 1, "seen at the very next entry");
}

#[test]
fn reports_progress_while_it_walks() {
    let sc = Scratch::new("h1");
    for i in 0..5 {
        sc.touch(&format!("d{i}/f.bak"), "x");
    }
    let mut target = sc.target(BACKUP);
    target.progress_every = Duration::ZERO;
    let mut spy = Spy::default();
    find_files(&target, &[], &Cancel::never(), &mut spy);
    let last = spy.progress.last().expect("some progress");
    assert!(last.dirs >= 5);
    assert_eq!(last.matches, 5);
    assert!(last.entries >= 10);
}

#[test]
fn asks_about_every_folder_first_and_stays_out_of_the_ones_refused() {
    let sc = Scratch::new("h2");
    sc.touch("keep/one.bak", "x");
    sc.touch("skip/two.bak", "x");
    sc.touch("skip/deeper/three.bak", "x");
    let mut spy = Spy { refuse: Some("skip"), ..Spy::default() };
    let r = find_files(&sc.target(BACKUP), &[], &Cancel::never(), &mut spy);
    assert_eq!(names(&sc, &r.files), ["keep/one.bak"]);
    assert!(!spy.asked.iter().any(|d| d.contains("deeper")));
}

#[test]
fn tells_the_caller_about_each_match_as_it_is_found() {
    let sc = Scratch::new("h3");
    sc.touch("a/one.bak", "123");
    sc.touch("b/two.bak", "x");
    let mut spy = Spy::default();
    let r = find_files(&sc.target(BACKUP), &[], &Cancel::never(), &mut spy);
    assert_eq!(spy.matched, r.files);
    assert_eq!(spy.matched.iter().find(|f| f.path.ends_with("one.bak")).unwrap().size_bytes, 3);
}

// --------------------------------------------------------- scan and execute

fn execute(sc: &Scratch, guards: &CleanGuards, cancel: &Cancel) -> ActionResult {
    let store = sc.store();
    deepscan::execute(&sc.target(BACKUP), "Backup files", guards, &Hooks::new(&store), cancel, &mut ())
}

fn delete_now() -> CleanGuards {
    CleanGuards { removal: Removal::Delete, ..CleanGuards::default() }
}

#[test]
fn scan_measures_what_a_clean_would_take_and_touches_nothing() {
    let sc = Scratch::new("s1");
    let one = sc.touch("a/one.bak", "12345");
    sc.touch("a/two.bak", "1234567890");
    let r = deepscan::scan(&sc.target(BACKUP), &CleanGuards::default(), &Cancel::never(), &mut ());
    assert_eq!((r.size_bytes, r.file_count), (15, 2));
    assert!(r.accessible && r.incomplete.is_none() && r.dirs >= 2);
    assert_eq!(r.files[0].size_bytes, 10, "biggest first");
    assert!(one.exists());
}

#[test]
fn holds_back_recent_files_like_every_other_rule() {
    let sc = Scratch::new("s2");
    sc.touch_aged("a/fresh.bak", "x", 1);
    sc.touch("a/old.bak", "x");
    let guards = CleanGuards { skip_recent_hours: 24.0, ..CleanGuards::default() };
    let r = deepscan::scan(&sc.target(BACKUP), &guards, &Cancel::never(), &mut ());
    assert_eq!((r.file_count, r.held_count), (1, 1));
}

#[test]
fn execute_in_quarantine_mode_moves_the_matches() {
    let sc = Scratch::new("s3");
    let file = sc.touch("a/one.bak", "12345");
    let r = execute(&sc, &CleanGuards::default(), &Cancel::never());
    assert!(!file.exists());
    assert_eq!(r.moved_bytes, 5);
    assert!(r.quarantine_batch.is_some());
}

#[test]
fn execute_in_delete_mode_deletes_outright() {
    let sc = Scratch::new("s4");
    let file = sc.touch("a/one.bak", "12345");
    let r = execute(&sc, &delete_now(), &Cancel::never());
    assert!(!file.exists());
    assert_eq!(r.freed_bytes, 5);
    assert!(r.quarantine_batch.is_none());
    assert!(sc.store().list_batches().is_empty());
}

#[test]
fn execute_honours_the_exclusions_it_is_given() {
    let sc = Scratch::new("s5");
    let file = sc.touch("mine/one.bak", "12345");
    let guards = CleanGuards { exclude_folders: vec![s(&sc.path("mine"))], ..delete_now() };
    let r = execute(&sc, &guards, &Cancel::never());
    assert!(file.exists());
    assert_eq!(r.freed_bytes, 0);
}

#[test]
fn execute_deletes_nothing_when_cancelled() {
    let sc = Scratch::new("s6");
    let file = sc.touch("a/one.bak", "12345");
    let cancel = Cancel::new();
    cancel.cancel();
    let r = execute(&sc, &delete_now(), &cancel);
    assert!(file.exists());
    assert_eq!(r, ActionResult::default());
}

#[test]
fn several_searches_of_one_folder_are_one_walk_with_each_its_own_files() {
    let sc = Scratch::new("many");
    for file in ["a.bak", "one/Thumbs.db", "one/two/notes.swp", "one/two/.DS_Store", "plain.txt"] {
        sc.touch(file, "x");
    }
    let targets = [sc.target(BACKUP), sc.target(THUMBS_DB), sc.target(VIM_SWAP_USER)];
    let mut walked = Vec::new();
    struct Counting<'a>(&'a mut Vec<u64>);
    impl Watch for Counting<'_> {
        fn on_progress(&mut self, p: Progress) {
            self.0.push(p.dirs);
        }
    }
    let found = deepscan::find_many(&targets, &[], &Cancel::never(), &mut Counting(&mut walked));
    let each: Vec<Vec<String>> = found.iter().map(|f| names(&sc, &f.files)).collect();
    assert_eq!(each, [vec!["a.bak"], vec!["one/Thumbs.db"], vec!["one/two/notes.swp"]]);
    // The root and its two folders, once.
    assert_eq!(walked.last(), Some(&3));
    for one in &found {
        assert_eq!((one.dirs, one.entries, one.truncated, one.root_readable), (3, 7, None, true));
    }
}

#[test]
fn a_tree_is_listed_folder_by_folder_and_only_where_asked() {
    let sc = Scratch::new("tree");
    for n in 0..40 {
        sc.touch(&format!("in/{n}/deeper/file.txt"), "x");
    }
    sc.touch("out/never.txt", "x");
    let mut seen = Vec::new();
    prune_core::programs::walk::list_tree(s(&sc.root()), &mut |dir, _, listing, next| {
        seen.push(dir.to_owned());
        for entry in listing.unwrap() {
            if entry.is_dir && entry.name != "out" {
                next.push((format!(r"{dir}\{}", entry.name), 0));
            }
        }
        std::ops::ControlFlow::Continue(())
    });
    seen.sort();
    let many = seen.len();
    seen.dedup();
    // The root, `in`, and forty folders with one inside each.
    assert_eq!((many, seen.len()), (82, 82));
}

#[test]
fn several_trees_are_one_walk_and_each_folder_is_listed_once() {
    let sc = Scratch::new("trees");
    // Looked into at once, and too many for that.
    for count in [3, 40] {
        let roots: Vec<String> = (0..count).map(|n| format!(r"{}\{count}-{n}", s(&sc.root()))).collect();
        for n in 0..count {
            sc.touch(&format!("{count}-{n}/deeper/file.txt"), "x");
        }
        let mut seen = Vec::new();
        prune_core::programs::walk::list_trees(roots, &mut |dir, depth, listing, next| {
            seen.push(dir.to_owned());
            let folders = listing.unwrap().into_iter().filter(|e| e.is_dir);
            next.extend(folders.map(|e| (format!(r"{dir}\{}", e.name), depth + 1)));
            assert_eq!(depth, usize::from(dir.ends_with("deeper")));
            std::ops::ControlFlow::Continue(())
        });
        seen.sort();
        let many = seen.len();
        seen.dedup();
        assert_eq!((many, seen.len()), (2 * count, 2 * count));
    }
    let stopped = std::cell::Cell::new(0);
    prune_core::programs::walk::list_trees(vec![s(&sc.root()); 3], &mut |_, _, _, _| {
        stopped.set(stopped.get() + 1);
        std::ops::ControlFlow::Break(())
    });
    assert_eq!(stopped.get(), 1, "a stop is a stop for all of them");
}
