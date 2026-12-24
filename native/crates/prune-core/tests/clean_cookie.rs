//! The Deep Clean cookie action (3.x `cleanerActions/cookie.js`, `cookieSql.js`,
//! `cookieDomains.js`): remove a browser's cookie database whole, or delete every
//! row but the ones the person's keep list names. Real databases in temp folders;
//! never a real browser's.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use prune_core::clean::actions::cookie::{self, CookieTable};
use prune_core::clean::actions::cookie_domains::{DomainCount, cookie_db_paths, list_domains};
use prune_core::clean::actions::cookie_sql::normalize_domain;
use prune_core::clean::actions::{ActionResult, Hooks};
use prune_core::clean::guards::CleanGuards;
use prune_core::clean::rules::normalize;
use prune_core::removal::quarantine::Store;
use prune_core::removal::recycle::RecycleOutcome;
use rusqlite::Connection;
use serde_json::json;

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("PruneTest-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
    fn path(&self, rel: &str) -> PathBuf {
        rel.split('/').fold(self.0.clone(), |p, part| p.join(part))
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

fn s(p: &Path) -> String {
    p.display().to_string()
}

fn make(path: &Path, table: &str, column: &str, rows: &[(&str, &str)]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    let conn = Connection::open(path).unwrap();
    conn.execute_batch(&format!("CREATE TABLE {table} ({column} TEXT, name TEXT, value TEXT);")).unwrap();
    for (host, value) in rows {
        conn.execute(&format!("INSERT INTO {table} VALUES (?1, 'name', ?2)"), [*host, *value]).unwrap();
    }
}

fn chromium(path: &Path, hosts: &[&str]) {
    make(path, "cookies", "host_key", &hosts.iter().map(|h| (*h, "value")).collect::<Vec<_>>());
}

fn firefox(path: &Path, hosts: &[&str]) {
    make(path, "moz_cookies", "host", &hosts.iter().map(|h| (*h, "value")).collect::<Vec<_>>());
}

fn hosts(path: &Path, table: &str, column: &str) -> Vec<String> {
    let conn = Connection::open(path).unwrap();
    let mut q = conn.prepare(&format!("SELECT {column} FROM {table} ORDER BY {column}")).unwrap();
    q.query_map([], |r| r.get::<_, String>(0)).unwrap().map(Result::unwrap).collect()
}

fn keep(list: &[&str]) -> CleanGuards {
    CleanGuards { cookie_keep_list: list.iter().map(|x| (*x).to_owned()).collect(), ..CleanGuards::default() }
}

fn run(sc: &Scratch, file: &Path, guards: &CleanGuards) -> ActionResult {
    let store = sc.store();
    cookie::execute(&s(file), "Test Rule", guards, &Hooks::new(&store))
}

// --------------------------------------------------------------- scan

#[test]
fn reports_present_and_a_real_size_for_an_existing_cookie_database() {
    let sc = Scratch::new("cs1");
    let f = sc.path("Cookies");
    chromium(&f, &["example.com"]);
    let r = cookie::scan(&s(&f));
    assert!(r.present && r.size_bytes > 0);
}

#[test]
fn reports_absent_with_size_zero_for_a_missing_file() {
    let sc = Scratch::new("cs2");
    let r = cookie::scan(&s(&sc.path("nope")));
    assert!(!r.present);
    assert_eq!(r.size_bytes, 0);
}

// ------------------------------------------------------- whole-file removal

#[test]
fn quarantines_and_removes_the_whole_file_when_the_keep_list_is_empty() {
    let sc = Scratch::new("w1");
    let f = sc.path("Cookies");
    chromium(&f, &["example.com", "other.com"]);
    let before = std::fs::metadata(&f).unwrap().len();
    let r = run(&sc, &f, &CleanGuards::default());
    assert!(!f.exists());
    assert_eq!(r.moved_bytes, before, "moved to Quarantine, not freed");
    assert_eq!(r.freed_bytes, 0);
    assert!(r.quarantine_batch.is_some());
}

#[test]
fn deletes_the_whole_file_when_the_keep_list_matches_nothing_in_this_file() {
    let sc = Scratch::new("w2");
    let f = sc.path("Cookies");
    chromium(&f, &["example.com"]);
    let r = run(&sc, &f, &keep(&["totally-unrelated.com"]));
    assert!(!f.exists());
    assert!(r.quarantine_batch.is_some());
}

#[test]
fn delete_now_still_keeps_a_copy_of_a_cookie_database() {
    // 3.x's cookie action never consults the Delete-now setting: a removed cookie
    // database is always recoverable.
    let sc = Scratch::new("w3");
    let f = sc.path("Cookies");
    chromium(&f, &["example.com"]);
    let guards = CleanGuards { removal: prune_core::clean::guards::Removal::Delete, ..CleanGuards::default() };
    let r = run(&sc, &f, &guards);
    assert!(r.quarantine_batch.is_some());
}

#[test]
fn with_quarantine_off_the_whole_file_goes_to_the_recycle_bin_instead() {
    let sc = Scratch::new("w4");
    let f = sc.path("Cookies");
    chromium(&f, &["example.com"]);
    let before = std::fs::metadata(&f).unwrap().len();
    let sent = RefCell::new(Vec::new());
    let recycle = |paths: &[String]| {
        for p in paths {
            std::fs::remove_file(p).unwrap();
            sent.borrow_mut().push(p.clone());
        }
        RecycleOutcome { recycled: paths.to_vec(), ..RecycleOutcome::default() }
    };
    let store = sc.store();
    let hooks = Hooks { recycle: &recycle, ..Hooks::new(&store) };
    let guards = CleanGuards { auto_quarantine: false, ..CleanGuards::default() };
    let r = cookie::execute(&s(&f), "Test Rule", &guards, &hooks);
    assert!(r.recycled);
    assert!(r.quarantine_batch.is_none());
    assert_eq!(r.moved_bytes, before);
    assert_eq!(sent.borrow().len(), 1);
}

// ---------------------------------------------------------- surgical delete

#[test]
fn keeps_rows_for_a_kept_domain_and_its_subdomains_deletes_the_rest_and_quarantines_the_original() {
    let sc = Scratch::new("s1");
    let f = sc.path("Cookies");
    chromium(&f, &["example.com", "sub.example.com", ".example.com", "other.com", "notexample.com"]);
    let original = std::fs::read(&f).unwrap();
    let r = run(&sc, &f, &keep(&["example.com"]));
    assert_eq!(hosts(&f, "cookies", "host_key"), [".example.com", "example.com", "sub.example.com"]);
    let batch = PathBuf::from(r.quarantine_batch.clone().expect("a batch"));
    let kept: Vec<_> = std::fs::read_dir(&batch)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("file-0-"))
        .collect();
    assert_eq!(std::fs::read(kept[0].path()).unwrap(), original);
    assert_eq!(r.freed_bytes, 0);
}

#[test]
fn really_shrinks_the_file_once_delete_and_vacuum_reclaim_the_freed_pages() {
    let sc = Scratch::new("s2");
    let f = sc.path("Cookies");
    let padding = "x".repeat(600);
    let names: Vec<String> =
        (0..30).map(|i| if i == 0 { "example.com".to_owned() } else { format!("dropped-{i}.com") }).collect();
    let rows: Vec<(&str, &str)> = names.iter().map(|h| (h.as_str(), padding.as_str())).collect();
    make(&f, "cookies", "host_key", &rows);
    let before = std::fs::metadata(&f).unwrap().len();
    let r = run(&sc, &f, &keep(&["example.com"]));
    let after = std::fs::metadata(&f).unwrap().len();
    assert!(after < before);
    assert_eq!(r.moved_bytes, before - after);
    assert!(r.moved_bytes > 0);
}

#[test]
fn detects_the_firefox_schema_and_applies_the_same_keep_logic() {
    let sc = Scratch::new("s3");
    let f = sc.path("cookies.sqlite");
    firefox(&f, &["keep.com", "drop.com"]);
    run(&sc, &f, &keep(&["keep.com"]));
    assert_eq!(hosts(&f, "moz_cookies", "host"), ["keep.com"]);
}

#[test]
fn undo_puts_every_cookie_back() {
    let sc = Scratch::new("s4");
    let f = sc.path("Cookies");
    chromium(&f, &["example.com", "other.com"]);
    let r = run(&sc, &f, &keep(&["example.com"]));
    assert_eq!(hosts(&f, "cookies", "host_key"), ["example.com"]);
    sc.store().restore(Path::new(&r.quarantine_batch.unwrap())).unwrap();
    assert_eq!(hosts(&f, "cookies", "host_key"), ["example.com", "other.com"]);
}

#[test]
fn a_keep_list_is_normalized_case_and_leading_dot() {
    assert_eq!(normalize_domain(".Example.COM"), "example.com");
    assert_eq!(normalize_domain("..two.com"), ".two.com", "one leading dot only, as 3.x strips");
    let sc = Scratch::new("s5");
    let f = sc.path("Cookies");
    chromium(&f, &["example.com", "other.com"]);
    run(&sc, &f, &keep(&[".Example.COM"]));
    assert_eq!(hosts(&f, "cookies", "host_key"), ["example.com"]);
}

#[test]
fn a_quote_in_a_domain_is_compared_literally_and_breaks_nothing() {
    let sc = Scratch::new("s6");
    let f = sc.path("Cookies");
    chromium(&f, &["o'brien.com", "other.com"]);
    run(&sc, &f, &keep(&["o'brien.com"]));
    assert_eq!(hosts(&f, "cookies", "host_key"), ["o'brien.com"]);
}

#[test]
fn a_very_long_keep_list_still_works() {
    // 3.x builds one `OR` chain, which SQLite rejects past a few hundred terms
    // ("expression tree is too large"), and the rule then silently does nothing.
    let sc = Scratch::new("s7");
    let f = sc.path("Cookies");
    chromium(&f, &["site1499.com", "a.site7.com", "gone.com"]);
    let list: Vec<String> = (0..1500).map(|i| format!("site{i}.com")).collect();
    let guards = CleanGuards { cookie_keep_list: list, ..CleanGuards::default() };
    let r = run(&sc, &f, &guards);
    assert!(r.skipped.is_empty(), "{:?}", r.skipped);
    assert_eq!(hosts(&f, "cookies", "host_key"), ["a.site7.com", "site1499.com"]);
}

#[test]
fn a_row_with_no_host_is_not_deleted() {
    // `NOT (NULL = 'x')` is unknown in SQL, so 3.x keeps such a row.
    let sc = Scratch::new("s8");
    let f = sc.path("Cookies");
    chromium(&f, &["example.com", "other.com"]);
    Connection::open(&f).unwrap().execute("INSERT INTO cookies VALUES (NULL, 'n', 'v')", []).unwrap();
    run(&sc, &f, &keep(&["example.com"]));
    let conn = Connection::open(&f).unwrap();
    let nulls: i64 = conn.query_row("SELECT count(*) FROM cookies WHERE host_key IS NULL", [], |r| r.get(0)).unwrap();
    assert_eq!(nulls, 1);
}

// --------------------------------------------------------- guards and edges

#[test]
fn reports_nothing_for_a_missing_file_and_no_error() {
    let sc = Scratch::new("g1");
    let r = run(&sc, &sc.path("nope"), &CleanGuards::default());
    assert_eq!(r, ActionResult::default());
}

#[test]
fn skips_a_file_that_is_not_a_valid_cookie_database_rather_than_corrupting_it() {
    let sc = Scratch::new("g2");
    let f = sc.path("Cookies");
    std::fs::write(&f, "not a sqlite database at all").unwrap();
    let r = run(&sc, &f, &keep(&["example.com"]));
    assert_eq!(r.moved_bytes, 0);
    assert_eq!(r.skipped.len(), 1);
    assert!(r.skipped[0].reason.starts_with("not a valid cookie database"), "{}", r.skipped[0].reason);
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "not a sqlite database at all");
}

#[test]
fn a_database_without_a_cookie_table_is_not_a_recognized_cookie_database() {
    let sc = Scratch::new("g3");
    let f = sc.path("Cookies");
    Connection::open(&f).unwrap().execute_batch("CREATE TABLE other (x INTEGER);").unwrap();
    let r = run(&sc, &f, &keep(&["example.com"]));
    assert_eq!(r.skipped[0].reason, "not a recognized cookie database");
    assert!(f.exists());
}

#[test]
fn respects_exclude_folders() {
    let sc = Scratch::new("g4");
    let f = sc.path("Cookies");
    chromium(&f, &["example.com"]);
    let guards = CleanGuards { exclude_folders: vec![s(&sc.0)], ..CleanGuards::default() };
    let r = run(&sc, &f, &guards);
    assert!(r.skipped[0].reason.contains("excluded"), "{}", r.skipped[0].reason);
    assert!(f.exists());
}

#[test]
fn a_locked_cookie_file_is_skipped_with_a_keep_list() {
    let sc = Scratch::new("g5");
    let f = sc.path("Cookies");
    chromium(&f, &["example.com", "other.com"]);
    let holder = Connection::open(&f).unwrap();
    holder.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    let r = run(&sc, &f, &keep(&["example.com"]));
    assert_eq!(r.moved_bytes, 0);
    assert_eq!(r.skipped.len(), 1);
    assert!(r.skipped[0].reason.contains("in use"), "{}", r.skipped[0].reason);
    drop(holder);
    assert_eq!(hosts(&f, "cookies", "host_key"), ["example.com", "other.com"], "untouched");
    assert!(sc.store().list_batches().is_empty(), "nothing was copied aside for a file that was never edited");
}

#[test]
fn a_locked_cookie_file_is_skipped_when_the_whole_file_would_go() {
    let sc = Scratch::new("g6");
    let f = sc.path("Cookies");
    chromium(&f, &["example.com"]);
    // A browser that has it open: SQLite's own handle refuses deletion sharing.
    let holder = Connection::open(&f).unwrap();
    holder.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    let r = run(&sc, &f, &CleanGuards::default());
    assert!(f.exists());
    assert_eq!(r.moved_bytes, 0);
    assert_eq!(r.skipped.len(), 1, "{:?}", r.skipped);
    drop(holder);
}

// --------------------------------------------------------------- detection

#[test]
fn detection_finds_whichever_of_the_two_tables_is_there() {
    let sc = Scratch::new("d1");
    let a = sc.path("a");
    let b = sc.path("b");
    chromium(&a, &["x.com"]);
    firefox(&b, &["x.com"]);
    assert_eq!(cookie::detect_table(&s(&a)).unwrap(), Some(CookieTable::Chromium));
    assert_eq!(cookie::detect_table(&s(&b)).unwrap(), Some(CookieTable::Firefox));
}

// ------------------------------------------------------------- the domain list

#[test]
fn aggregates_counts_for_the_same_domain_across_two_profiles() {
    let sc = Scratch::new("l1");
    let p1 = sc.path("Browser/Default/Cookies");
    let p2 = sc.path("Browser/Profile 1/Cookies");
    chromium(&p1, &["example.com", "example.com"]);
    chromium(&p2, &["example.com"]);
    let r = list_domains(&[s(&p1), s(&p2)]);
    assert_eq!(r.domains, vec![DomainCount { domain: "example.com".into(), count: 3 }]);
    assert!(r.errors.is_empty());
}

#[test]
fn the_domain_list_detects_the_firefox_schema_too() {
    let sc = Scratch::new("l2");
    let f = sc.path("cookies.sqlite");
    firefox(&f, &["keep.com"]);
    assert_eq!(list_domains(&[s(&f)]).domains, vec![DomainCount { domain: "keep.com".into(), count: 1 }]);
}

#[test]
fn the_domain_list_is_sorted_by_count_descending() {
    let sc = Scratch::new("l3");
    let f = sc.path("Cookies");
    chromium(&f, &["a.com", "b.com", "b.com", "b.com"]);
    let got: Vec<(String, u64)> = list_domains(&[s(&f)]).domains.into_iter().map(|d| (d.domain, d.count)).collect();
    assert_eq!(got, [("b.com".to_owned(), 3), ("a.com".to_owned(), 1)]);
}

#[test]
fn an_unreadable_file_goes_into_the_errors_rather_than_failing_the_list() {
    let sc = Scratch::new("l4");
    let f = sc.path("Cookies");
    std::fs::write(&f, "not a sqlite database at all").unwrap();
    let r = list_domains(&[s(&f)]);
    assert!(r.domains.is_empty());
    assert_eq!(r.errors.len(), 1);
    assert_eq!(r.errors[0].path, s(&f));
}

#[test]
fn the_domain_list_is_empty_when_no_cookie_files_exist() {
    let sc = Scratch::new("l5");
    let r = list_domains(&[s(&sc.path("DoesNotExist/Cookies"))]);
    assert!(r.domains.is_empty() && r.errors.is_empty());
}

#[test]
fn hosts_differing_only_in_case_or_a_leading_dot_are_counted_together() {
    let sc = Scratch::new("l6");
    let a = sc.path("A/Cookies");
    let b = sc.path("B/Cookies");
    chromium(&a, &["Example.COM"]);
    chromium(&b, &[".example.com"]);
    assert_eq!(list_domains(&[s(&a), s(&b)]).domains, vec![DomainCount { domain: "example.com".into(), count: 2 }]);
}

#[test]
fn the_databases_come_from_the_rules_cookie_actions_so_the_two_cannot_drift() {
    let sc = Scratch::new("r1");
    chromium(&sc.path("U/Default/Cookies"), &["x.com"]);
    chromium(&sc.path("U/Profile 1/Cookies"), &["x.com"]);
    let pattern = format!(r"{}\U\*\Cookies", sc.0.display());
    let rules = vec![
        normalize(json!({ "id": "c", "actions": [{ "type": "cookie", "path": pattern }] })).unwrap(),
        normalize(json!({ "id": "other", "paths": ["C:\\nothing"] })).unwrap(),
    ];
    let mut paths = cookie_db_paths(&rules);
    paths.sort();
    assert_eq!(paths.len(), 2);
    assert!(paths[0].ends_with(r"U\Default\Cookies") && paths[1].ends_with(r"U\Profile 1\Cookies"), "{paths:?}");
}

#[test]
fn a_cookie_file_opened_without_sharing_is_reported_as_in_use_not_as_broken() {
    use std::os::windows::fs::OpenOptionsExt;
    let sc = Scratch::new("g7");
    let f = sc.path("Cookies");
    chromium(&f, &["example.com", "other.com"]);
    let holder = std::fs::OpenOptions::new().read(true).share_mode(0).open(&f).unwrap();
    let r = run(&sc, &f, &keep(&["example.com"]));
    drop(holder);
    assert!(r.skipped[0].reason.contains("in use"), "{}", r.skipped[0].reason);
}

#[test]
fn removing_the_whole_file_keeps_what_was_only_in_the_write_ahead_log() {
    let sc = Scratch::new("g8");
    let live = sc.path("live.sqlite");
    let holder = Connection::open(&live).unwrap();
    holder
        .execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0;
             CREATE TABLE moz_cookies (host TEXT, name TEXT, value TEXT);
             INSERT INTO moz_cookies VALUES ('only-in-the-log.com', 'n', 'v');",
        )
        .unwrap();
    // A browser that stopped without a checkpoint: database and log, copied while open.
    let f = sc.path("crashed/cookies.sqlite");
    std::fs::create_dir(f.parent().unwrap()).unwrap();
    std::fs::copy(&live, &f).unwrap();
    std::fs::copy(sc.path("live.sqlite-wal"), sc.path("crashed/cookies.sqlite-wal")).unwrap();
    drop(holder);

    let r = run(&sc, &f, &CleanGuards::default());
    assert!(!f.exists());
    // The browser starts again before Undo: a log left beside a missing database is discarded.
    let _ = std::fs::remove_file(sc.path("crashed/cookies.sqlite-wal"));
    sc.store().restore(Path::new(&r.quarantine_batch.unwrap())).unwrap();
    assert_eq!(hosts(&f, "moz_cookies", "host"), ["only-in-the-log.com"]);
}
