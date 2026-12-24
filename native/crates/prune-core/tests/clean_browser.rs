//! The browser history actions (3.x `chromeAutofill.js`, `chromeKeywords.js`,
//! `chromeHistory.js`, `mozillaUrlHistory.js`, `mozillaFavicons.js`). Real SQLite
//! files built to each browser's schema in temp folders; never a real browser's.

use std::path::{Path, PathBuf};

use prune_core::clean::actions::browser::{
    chrome_autofill, chrome_history, chrome_keywords, mozilla_favicons, mozilla_url_history, scan,
};
use prune_core::clean::actions::{ActionResult, Hooks};
use prune_core::clean::guards::CleanGuards;
use prune_core::removal::quarantine::Store;
use rusqlite::Connection;

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("PruneTest-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
    fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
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

fn db(path: &Path, sql: &str) {
    Connection::open(path).unwrap().execute_batch(sql).unwrap();
}

fn column(path: &Path, sql: &str) -> Vec<String> {
    let conn = Connection::open(path).unwrap();
    let mut q = conn.prepare(sql).unwrap();
    q.query_map([], |r| r.get::<_, String>(0)).unwrap().map(Result::unwrap).collect()
}

fn count(path: &Path, table: &str) -> i64 {
    Connection::open(path).unwrap().query_row(&format!("SELECT count(*) FROM {table}"), [], |r| r.get(0)).unwrap()
}

fn run(
    sc: &Scratch,
    file: &Path,
    action: fn(&str, &str, &CleanGuards, &Hooks) -> ActionResult,
    guards: &CleanGuards,
) -> ActionResult {
    let store = sc.store();
    action(&s(file), "Test Rule", guards, &Hooks::new(&store))
}

fn go(sc: &Scratch, file: &Path, action: fn(&str, &str, &CleanGuards, &Hooks) -> ActionResult) -> ActionResult {
    run(sc, file, action, &CleanGuards::default())
}

// ------------------------------------------------------------------ builders

fn web_data(path: &Path) {
    db(path, "CREATE TABLE autofill (name TEXT, value TEXT);");
    let conn = Connection::open(path).unwrap();
    let mut insert = conn.prepare("INSERT INTO autofill VALUES ('field', ?1)").unwrap();
    for i in 0..60 {
        insert.execute([format!("{}{i}", "v".repeat(200))]).unwrap();
    }
}

const KEYWORD_COLUMNS: &str =
    "id INTEGER PRIMARY KEY, short_name TEXT, keyword TEXT, date_created INTEGER, usage_count INTEGER";

fn keywords(path: &Path, rows: &[(&str, i64, i64)], backup: bool) {
    db(path, &format!("CREATE TABLE keywords ({KEYWORD_COLUMNS});"));
    if backup {
        db(path, &format!("CREATE TABLE keywords_backup ({KEYWORD_COLUMNS});"));
    }
    let conn = Connection::open(path).unwrap();
    for (keyword, created, used) in rows {
        conn.execute(
            "INSERT INTO keywords (short_name, keyword, date_created, usage_count) VALUES ('n', ?1, ?2, ?3)",
            rusqlite::params![keyword, created, used],
        )
        .unwrap();
    }
}

fn history(path: &Path, urls: &[&str]) {
    db(
        path,
        "CREATE TABLE urls (id INTEGER PRIMARY KEY, url TEXT, title TEXT);
         CREATE TABLE visits (id INTEGER PRIMARY KEY, url INTEGER);
         CREATE TABLE keyword_search_terms (keyword_id INTEGER, url_id INTEGER, term TEXT);
         CREATE TABLE downloads (id INTEGER PRIMARY KEY, target_path TEXT);
         CREATE TABLE segments (id INTEGER PRIMARY KEY, name TEXT);
         CREATE TABLE segment_usage (id INTEGER PRIMARY KEY, segment_id INTEGER);
         CREATE TABLE meta (key TEXT, value TEXT);
         INSERT INTO visits VALUES (1, 1);
         INSERT INTO keyword_search_terms VALUES (1, 1, 'search term');
         INSERT INTO downloads VALUES (1, 'C:\\file.exe');
         INSERT INTO segments VALUES (1, 'segment');
         INSERT INTO segment_usage VALUES (1, 1);
         INSERT INTO meta VALUES ('version', '70');",
    );
    let conn = Connection::open(path).unwrap();
    for (i, url) in urls.iter().enumerate() {
        conn.execute("INSERT INTO urls VALUES (?1, ?2, ?3)", rusqlite::params![i as i64 + 1, url, "t".repeat(150)])
            .unwrap();
    }
}

fn bookmarks(dir: &Scratch, urls: &[String]) {
    let children: Vec<serde_json::Value> =
        urls.iter().map(|u| serde_json::json!({ "type": "url", "url": u })).collect();
    let text = serde_json::json!({ "roots": { "bookmark_bar": { "type": "folder", "children": children },
        "sync_transaction_version": "3" } })
    .to_string();
    std::fs::write(dir.path("Bookmarks"), text).unwrap();
}

fn places(path: &Path) {
    db(
        path,
        "CREATE TABLE moz_bookmarks (id INTEGER PRIMARY KEY, fk INTEGER);
         CREATE TABLE moz_places (id INTEGER PRIMARY KEY, url TEXT, visit_count INTEGER, frecency INTEGER, last_visit_date INTEGER);
         INSERT INTO moz_places (id, url, visit_count, frecency) VALUES
           (1, 'https://bookmarked.com', 5, 100), (2, 'https://not-bookmarked.com', 3, 50);
         INSERT INTO moz_bookmarks VALUES (1, 1);
         CREATE TABLE moz_historyvisits (id INTEGER PRIMARY KEY, place_id INTEGER);
         INSERT INTO moz_historyvisits VALUES (1, 1), (2, 2);
         CREATE TABLE moz_inputhistory (place_id INTEGER, input TEXT);
         INSERT INTO moz_inputhistory VALUES (2, 'typed text');
         CREATE TABLE moz_annos (id INTEGER PRIMARY KEY, place_id INTEGER, content TEXT);
         INSERT INTO moz_annos VALUES (1, 2, 'annotation');",
    );
}

fn favicons(path: &Path) {
    db(
        path,
        "CREATE TABLE moz_icons (id INTEGER PRIMARY KEY, icon_url TEXT, data BLOB);
         INSERT INTO moz_icons VALUES (1, 'https://bookmarked.com/favicon.ico', x'01'),
           (2, 'https://not-bookmarked.com/favicon.ico', x'02');
         CREATE TABLE moz_pages_w_icons (id INTEGER PRIMARY KEY, page_url TEXT);
         INSERT INTO moz_pages_w_icons VALUES (1, 'https://bookmarked.com/some/deep/page'),
           (2, 'https://not-bookmarked.com/');
         CREATE TABLE moz_icons_to_pages (page_id INTEGER, icon_id INTEGER);
         INSERT INTO moz_icons_to_pages VALUES (1, 1), (2, 2);",
    );
}

fn favicon_places(path: &Path) {
    db(
        path,
        "CREATE TABLE moz_bookmarks (id INTEGER PRIMARY KEY, fk INTEGER);
         CREATE TABLE moz_places (id INTEGER PRIMARY KEY, url TEXT);
         INSERT INTO moz_places VALUES (1, 'https://bookmarked.com/some/deep/page');
         INSERT INTO moz_bookmarks VALUES (1, 1);",
    );
}

// --------------------------------------------------------------------- scan

#[test]
fn reports_present_and_a_real_size_for_each_kind_of_file_and_absent_for_a_missing_one() {
    let sc = Scratch::new("scan");
    let f = sc.path("Web Data");
    web_data(&f);
    let r = scan(&s(&f));
    assert!(r.present && r.size_bytes == std::fs::metadata(&f).unwrap().len());
    let missing = scan(&s(&sc.path("nope")));
    assert!(!missing.present && missing.size_bytes == 0);
}

// ----------------------------------------------------------------- autofill

#[test]
fn clears_the_autofill_table_quarantines_the_original_and_reports_a_real_byte_delta() {
    let sc = Scratch::new("af1");
    let f = sc.path("Web Data");
    web_data(&f);
    let before = std::fs::metadata(&f).unwrap().len();
    let r = go(&sc, &f, chrome_autofill);
    assert_eq!(count(&f, "autofill"), 0);
    let after = std::fs::metadata(&f).unwrap().len();
    assert_eq!(r.moved_bytes, before - after);
    assert!(r.moved_bytes > 0);
    assert_eq!(r.freed_bytes, 0, "the original is in Quarantine");
    assert!(r.quarantine_batch.is_some());
}

#[test]
fn reports_nothing_for_a_missing_file_and_no_error() {
    let sc = Scratch::new("af2");
    assert_eq!(go(&sc, &sc.path("nope"), chrome_autofill), ActionResult::default());
}

#[test]
fn skips_a_file_with_no_autofill_table_with_a_reason() {
    let sc = Scratch::new("af3");
    let f = sc.path("Web Data");
    db(&f, "CREATE TABLE something_else (id INTEGER);");
    let r = go(&sc, &f, chrome_autofill);
    assert_eq!(r.skipped[0].reason, "not a recognized Chrome Web Data file");
    assert!(sc.store().list_batches().is_empty());
}

#[test]
fn autofill_respects_exclude_folders() {
    let sc = Scratch::new("af4");
    let f = sc.path("Web Data");
    web_data(&f);
    let guards = CleanGuards { exclude_folders: vec![s(&sc.0)], ..CleanGuards::default() };
    let r = run(&sc, &f, chrome_autofill, &guards);
    assert!(r.skipped[0].reason.contains("excluded"));
    assert_eq!(count(&f, "autofill"), 60);
}

// ------------------------------------------------------------ search engines

#[test]
fn deletes_only_user_added_engines_keeps_the_browsers_own_and_resets_usage() {
    let sc = Scratch::new("kw1");
    let f = sc.path("Web Data");
    keywords(&f, &[("default-engine.com", 0, 5), ("my-custom-search.com", 1_700_000_000, 3)], false);
    let r = go(&sc, &f, chrome_keywords);
    assert_eq!(column(&f, "SELECT keyword || '|' || usage_count FROM keywords ORDER BY id"), ["default-engine.com|0"]);
    assert!(r.quarantine_batch.is_some());
}

#[test]
fn also_clears_keywords_backup_when_that_table_exists() {
    let sc = Scratch::new("kw2");
    let f = sc.path("Web Data");
    keywords(&f, &[("custom.com", 1_700_000_000, 1)], true);
    db(&f, "INSERT INTO keywords_backup (short_name, keyword, date_created, usage_count) VALUES ('n', 'x', 5, 1)");
    go(&sc, &f, chrome_keywords);
    assert_eq!(count(&f, "keywords_backup"), 0);
}

#[test]
fn does_not_fail_when_keywords_backup_does_not_exist_the_current_chrome_case() {
    let sc = Scratch::new("kw3");
    let f = sc.path("Web Data");
    keywords(&f, &[("custom.com", 1_700_000_000, 1)], false);
    assert!(go(&sc, &f, chrome_keywords).quarantine_batch.is_some());
}

#[test]
fn skips_a_file_with_no_keywords_table() {
    let sc = Scratch::new("kw4");
    let f = sc.path("Web Data");
    db(&f, "CREATE TABLE something_else (id INTEGER);");
    assert_eq!(go(&sc, &f, chrome_keywords).skipped.len(), 1);
}

#[test]
fn keywords_really_shrink_the_file_proving_vacuum_ran() {
    let sc = Scratch::new("kw5");
    let f = sc.path("Web Data");
    let names: Vec<String> = (0..80).map(|i| format!("{}{i}", "x".repeat(300))).collect();
    let rows: Vec<(&str, i64, i64)> = names.iter().map(|n| (n.as_str(), 1_700_000_000, 1)).collect();
    keywords(&f, &rows, false);
    let before = std::fs::metadata(&f).unwrap().len();
    let r = go(&sc, &f, chrome_keywords);
    let after = std::fs::metadata(&f).unwrap().len();
    assert!(after < before);
    assert_eq!(r.moved_bytes, before - after);
}

// ------------------------------------------------------------------ history

#[test]
fn clears_history_but_keeps_a_bookmarked_url_row() {
    let sc = Scratch::new("hi1");
    let f = sc.path("History");
    history(&f, &["https://bookmarked.com", "https://not-bookmarked.com"]);
    bookmarks(&sc, &["https://bookmarked.com".to_owned()]);
    let r = go(&sc, &f, chrome_history);
    assert_eq!(column(&f, "SELECT url FROM urls"), ["https://bookmarked.com"]);
    for table in ["visits", "downloads", "keyword_search_terms", "segments", "segment_usage"] {
        assert_eq!(count(&f, table), 0, "{table}");
    }
    assert_eq!(count(&f, "meta"), 1, "everything else stays");
    assert!(r.quarantine_batch.is_some());
}

#[test]
fn clears_everything_when_there_is_no_bookmarks_file_at_all() {
    let sc = Scratch::new("hi2");
    let f = sc.path("History");
    history(&f, &["https://example.com"]);
    go(&sc, &f, chrome_history);
    assert_eq!(count(&f, "urls"), 0);
}

#[test]
fn skips_a_file_with_no_urls_table() {
    let sc = Scratch::new("hi3");
    let f = sc.path("History");
    db(&f, "CREATE TABLE something_else (id INTEGER);");
    let r = go(&sc, &f, chrome_history);
    assert_eq!(r.skipped[0].reason, "not a recognized Chrome History file");
}

#[test]
fn history_really_shrinks_the_file_proving_vacuum_ran() {
    let sc = Scratch::new("hi4");
    let f = sc.path("History");
    let urls: Vec<String> = (0..60).map(|i| format!("https://site{i}.example.com/{}", "p".repeat(100))).collect();
    history(&f, &urls.iter().map(String::as_str).collect::<Vec<_>>());
    let before = std::fs::metadata(&f).unwrap().len();
    let r = go(&sc, &f, chrome_history);
    let after = std::fs::metadata(&f).unwrap().len();
    assert!(after < before);
    assert_eq!(r.moved_bytes, before - after);
}

#[test]
fn handles_a_huge_bookmark_list_that_would_blow_an_argument_based_approach() {
    let sc = Scratch::new("hi5");
    let f = sc.path("History");
    history(&f, &["https://bookmarked.com", "https://not-bookmarked.com"]);
    let mut many: Vec<String> =
        (0..1200).map(|i| format!("https://bookmark-site-{i}.example.com/some/long/path/{}", "a".repeat(40))).collect();
    many.push("https://bookmarked.com".to_owned());
    bookmarks(&sc, &many);
    let r = go(&sc, &f, chrome_history);
    assert!(r.skipped.is_empty(), "{:?}", r.skipped);
    assert_eq!(column(&f, "SELECT url FROM urls"), ["https://bookmarked.com"]);
}

#[test]
fn a_bookmarked_url_with_a_quote_is_kept() {
    let sc = Scratch::new("hi6");
    let f = sc.path("History");
    history(&f, &["https://o'brien.com/", "https://gone.com/"]);
    bookmarks(&sc, &["https://o'brien.com/".to_owned()]);
    go(&sc, &f, chrome_history);
    assert_eq!(column(&f, "SELECT url FROM urls"), ["https://o'brien.com/"]);
}

#[test]
fn nested_bookmark_folders_are_walked() {
    let sc = Scratch::new("hi7");
    let f = sc.path("History");
    history(&f, &["https://deep.com/", "https://gone.com/"]);
    let text = serde_json::json!({ "roots": { "other": { "type": "folder", "children": [
        { "type": "folder", "children": [ { "type": "url", "url": "https://deep.com/" } ] } ] } } });
    std::fs::write(sc.path("Bookmarks"), text.to_string()).unwrap();
    go(&sc, &f, chrome_history);
    assert_eq!(column(&f, "SELECT url FROM urls"), ["https://deep.com/"]);
}

/// Every way of not knowing what is bookmarked leaves the history exactly as it was.
fn assert_history_untouched(name: &str, bookmarks_text: &str) {
    let sc = Scratch::new(name);
    let f = sc.path("History");
    history(&f, &["https://bookmarked.com", "https://not-bookmarked.com"]);
    std::fs::write(sc.path("Bookmarks"), bookmarks_text).unwrap();
    let r = go(&sc, &f, chrome_history);
    assert_eq!(r.skipped.len(), 1, "{bookmarks_text}");
    assert!(r.skipped[0].reason.contains("unreadable or corrupt"), "{}", r.skipped[0].reason);
    assert_eq!(count(&f, "urls"), 2, "{bookmarks_text}");
    assert!(sc.store().list_batches().is_empty());
}

#[test]
fn skips_the_whole_action_when_the_bookmarks_file_is_corrupt() {
    assert_history_untouched("hi8", "{ this is not valid JSON ][");
}

#[test]
fn a_bookmarks_file_that_does_not_say_what_is_bookmarked_also_skips() {
    // 3.x reads each of these as "nothing bookmarked" and then deletes all history.
    assert_history_untouched("hi9", "[]");
    assert_history_untouched("hi10", "null");
    assert_history_untouched("hi11", "{}");
    assert_history_untouched("hi12", r#"{"roots": "not an object"}"#);
}

// ---------------------------------------------------------- Firefox history

#[test]
fn keeps_a_bookmarked_place_and_clears_what_removing_the_others_orphans() {
    let sc = Scratch::new("mz1");
    let f = sc.path("places.sqlite");
    places(&f);
    let r = go(&sc, &f, mozilla_url_history);
    assert_eq!(
        column(&f, "SELECT url || '|' || visit_count || '|' || frecency FROM moz_places ORDER BY url"),
        ["https://bookmarked.com|0|-1"]
    );
    assert_eq!(count(&f, "moz_historyvisits"), 0);
    assert_eq!(count(&f, "moz_inputhistory"), 0);
    assert_eq!(count(&f, "moz_annos"), 0, "the annotation's place is gone");
    assert!(r.quarantine_batch.is_some());
}

#[test]
fn skips_a_file_with_neither_places_nor_visits() {
    let sc = Scratch::new("mz2");
    let f = sc.path("places.sqlite");
    db(&f, "CREATE TABLE something_else (id INTEGER);");
    let r = go(&sc, &f, mozilla_url_history);
    assert_eq!(r.skipped[0].reason, "not a recognized Firefox places database");
}

#[test]
fn clears_origins_meta_and_hosts_when_those_tables_exist() {
    let sc = Scratch::new("mz3");
    let f = sc.path("places.sqlite");
    places(&f);
    db(
        &f,
        "ALTER TABLE moz_places ADD COLUMN origin_id INTEGER; UPDATE moz_places SET origin_id = id;
         CREATE TABLE moz_origins (id INTEGER PRIMARY KEY, frecency INTEGER);
         INSERT INTO moz_origins VALUES (1, 9), (2, 9), (3, 9);
         CREATE TABLE moz_meta (key TEXT, value TEXT);
         INSERT INTO moz_meta VALUES ('origin_frecency_count', '1'), ('other', '2');
         CREATE TABLE moz_hosts (id INTEGER); INSERT INTO moz_hosts VALUES (1);",
    );
    go(&sc, &f, mozilla_url_history);
    assert_eq!(column(&f, "SELECT id || ':' || frecency FROM moz_origins"), ["1:-1"]);
    assert_eq!(column(&f, "SELECT key FROM moz_meta"), ["other"]);
    assert_eq!(count(&f, "moz_hosts"), 0);
}

#[test]
fn a_statement_that_fails_leaves_the_database_exactly_as_it_was() {
    // `moz_places` without `moz_bookmarks`: the first delete fails. 3.x's tool keeps
    // going after an error and leaves a half-edited file.
    let sc = Scratch::new("mz4");
    let f = sc.path("places.sqlite");
    db(
        &f,
        "CREATE TABLE moz_places (id INTEGER PRIMARY KEY, url TEXT, visit_count INTEGER, frecency INTEGER, last_visit_date INTEGER);
         INSERT INTO moz_places VALUES (1, 'x', 5, 5, 5);
         CREATE TABLE moz_historyvisits (id INTEGER PRIMARY KEY); INSERT INTO moz_historyvisits VALUES (1);",
    );
    let r = go(&sc, &f, mozilla_url_history);
    assert_eq!(r.skipped[0].reason, "could not clear history: the database may be in use or corrupted");
    assert_eq!(count(&f, "moz_places"), 1);
    assert_eq!(count(&f, "moz_historyvisits"), 1, "nothing was half-done");
}

#[test]
fn firefox_history_really_shrinks_the_file() {
    let sc = Scratch::new("mz5");
    let f = sc.path("places.sqlite");
    places(&f);
    let conn = Connection::open(&f).unwrap();
    for i in 10..90 {
        conn.execute(
            "INSERT INTO moz_places (id, url, visit_count, frecency) VALUES (?1, ?2, 1, 1)",
            rusqlite::params![i, "u".repeat(300)],
        )
        .unwrap();
    }
    drop(conn);
    let before = std::fs::metadata(&f).unwrap().len();
    let r = go(&sc, &f, mozilla_url_history);
    assert!(std::fs::metadata(&f).unwrap().len() < before);
    assert!(r.moved_bytes > 0);
}

// ----------------------------------------------------------------- favicons

#[test]
fn keeps_the_bookmarked_pages_icon_removes_the_others_and_leaves_places_untouched() {
    let sc = Scratch::new("fv1");
    let p = sc.path("places.sqlite");
    let f = sc.path("favicons.sqlite");
    favicon_places(&p);
    favicons(&f);
    let places_before = std::fs::read(&p).unwrap();
    let r = go(&sc, &f, mozilla_favicons);
    assert_eq!(column(&f, "SELECT page_url FROM moz_pages_w_icons"), ["https://bookmarked.com/some/deep/page"]);
    assert_eq!(count(&f, "moz_icons_to_pages"), 1);
    assert_eq!(count(&f, "moz_icons"), 1);
    assert_eq!(std::fs::read(&p).unwrap(), places_before);
    assert!(r.quarantine_batch.is_some());
}

#[test]
fn skips_gracefully_when_there_is_no_sibling_places_database() {
    let sc = Scratch::new("fv2");
    let f = sc.path("favicons.sqlite");
    favicons(&f);
    let r = go(&sc, &f, mozilla_favicons);
    assert!(r.skipped[0].reason.contains("places"), "{}", r.skipped[0].reason);
    assert_eq!(count(&f, "moz_pages_w_icons"), 2);
}

#[test]
fn skips_a_file_with_no_icons_pages_table() {
    let sc = Scratch::new("fv3");
    let f = sc.path("favicons.sqlite");
    db(&f, "CREATE TABLE something_else (id INTEGER);");
    assert_eq!(go(&sc, &f, mozilla_favicons).skipped.len(), 1);
}

// --------------------------------------------------- safety for every action

#[test]
fn a_database_in_use_is_skipped_untouched_and_nothing_is_copied_aside() {
    // A running browser holds the file. The check is made before the original is
    // copied, so no copy of browsing data lands in Quarantine for an edit that
    // never happened.
    let sc = Scratch::new("busy");
    let f = sc.path("History");
    history(&f, &["https://example.com"]);
    let holder = Connection::open(&f).unwrap();
    holder.execute_batch("BEGIN IMMEDIATE;").unwrap();
    let r = go(&sc, &f, chrome_history);
    assert_eq!(r.skipped.len(), 1);
    assert!(r.skipped[0].reason.contains("in use"), "{}", r.skipped[0].reason);
    assert!(sc.store().list_batches().is_empty());
    drop(holder);
    assert_eq!(count(&f, "urls"), 1);
}

#[test]
fn the_copy_kept_for_undo_holds_what_was_only_in_the_write_ahead_log() {
    // A browser that stopped without a checkpoint leaves its latest rows in the
    // `-wal` file. Copying only the main file would make Undo lose them.
    let sc = Scratch::new("wal");
    let live = sc.path("live.sqlite");
    let holder = Connection::open(&live).unwrap();
    holder
        .execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0;
             CREATE TABLE autofill (name TEXT, value TEXT); INSERT INTO autofill VALUES ('a', 'only in the log');",
        )
        .unwrap();
    // The state of a crashed browser: the database and its log, copied while it is open.
    let crashed = sc.path("crashed");
    std::fs::create_dir(&crashed).unwrap();
    let f = crashed.join("Web Data");
    std::fs::copy(&live, &f).unwrap();
    std::fs::copy(sc.path("live.sqlite-wal"), crashed.join("Web Data-wal")).unwrap();
    drop(holder);

    let r = go(&sc, &f, chrome_autofill);
    let batch = r.quarantine_batch.expect("a batch");
    sc.store().restore(Path::new(&batch)).unwrap();
    assert_eq!(column(&f, "SELECT value FROM autofill"), ["only in the log"]);
}

#[test]
fn undo_brings_the_history_back() {
    let sc = Scratch::new("undo");
    let f = sc.path("History");
    history(&f, &["https://a.com", "https://b.com"]);
    let r = go(&sc, &f, chrome_history);
    assert_eq!(count(&f, "urls"), 0);
    sc.store().restore(Path::new(&r.quarantine_batch.unwrap())).unwrap();
    assert_eq!(count(&f, "urls"), 2);
}

#[test]
fn a_file_another_program_opened_without_sharing_is_reported_as_in_use() {
    use std::os::windows::fs::OpenOptionsExt;
    let sc = Scratch::new("noshare");
    let f = sc.path("History");
    history(&f, &["https://example.com"]);
    let holder = std::fs::OpenOptions::new().read(true).share_mode(0).open(&f).unwrap();
    let r = go(&sc, &f, chrome_history);
    drop(holder);
    assert_eq!(r.skipped.len(), 1);
    assert!(r.skipped[0].reason.contains("in use"), "{}", r.skipped[0].reason);
    assert!(sc.store().list_batches().is_empty());
}

#[test]
fn a_write_ahead_log_still_being_read_means_the_database_is_in_use() {
    // The log cannot be folded into the main file while a reader holds it, so a
    // copy of the main file alone would be out of date.
    let sc = Scratch::new("walbusy");
    let f = sc.path("Web Data");
    let holder = Connection::open(&f).unwrap();
    holder
        .execute_batch(
            "PRAGMA journal_mode = WAL; PRAGMA wal_autocheckpoint = 0;
             CREATE TABLE autofill (name TEXT, value TEXT); INSERT INTO autofill VALUES ('a', 'b');
             BEGIN; SELECT count(*) FROM autofill;",
        )
        .unwrap();
    let r = go(&sc, &f, chrome_autofill);
    assert_eq!(r.skipped.len(), 1, "{r:?}");
    assert!(r.skipped[0].reason.contains("in use"), "{}", r.skipped[0].reason);
    assert!(sc.store().list_batches().is_empty());
    drop(holder);
    assert_eq!(count(&f, "autofill"), 1);
}
