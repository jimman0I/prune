//! SQLite in the Deep Clean actions: compact a database in place, run SQL
//! against one, and ask whether a table is there (3.x `sqliteVacuum.js`,
//! `sqliteExec.js`, `sqliteInspect.js`). In process, where 3.x spawns a bundled
//! `sqlite3.exe`: the statements are the same.

use std::path::{Path, PathBuf};

use prune_core::clean::actions::sqlite::{SqliteError, exec, table_exists, vacuum_execute, vacuum_scan};
use prune_core::clean::guards::CleanGuards;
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
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn s(p: &Path) -> String {
    p.display().to_string()
}

/// A real database with real reclaimable free space: rows added, then deleted,
/// so the file keeps its size and a vacuum can give it back.
fn bloated_db(path: &Path) {
    let conn = Connection::open(path).unwrap();
    conn.execute_batch("CREATE TABLE t (id INTEGER PRIMARY KEY, payload BLOB);").unwrap();
    {
        let mut insert = conn.prepare("INSERT INTO t (payload) VALUES (?1)").unwrap();
        for _ in 0..1500 {
            insert.execute([vec![0xABu8; 2048]]).unwrap();
        }
    }
    conn.execute_batch("DELETE FROM t;").unwrap();
}

fn size(p: &Path) -> u64 {
    std::fs::metadata(p).unwrap().len()
}

// -------------------------------------------------------------- vacuum scan

#[test]
fn reports_the_files_current_size_as_the_upper_bound_reclaimable_amount() {
    let sc = Scratch::new("vs1");
    let db = sc.path("test.db");
    bloated_db(&db);
    let r = vacuum_scan(&s(&db));
    assert_eq!(r.size_bytes, size(&db));
    assert!(r.present);
}

#[test]
fn reports_absent_for_a_file_that_does_not_exist() {
    let sc = Scratch::new("vs2");
    let r = vacuum_scan(&s(&sc.path("nope.db")));
    assert!(!r.present);
    assert_eq!(r.size_bytes, 0);
}

#[test]
fn a_file_that_is_not_a_database_is_still_present_for_the_scan_and_never_touched_by_it() {
    let sc = Scratch::new("vs3");
    let f = sc.path("notadb.db");
    std::fs::write(&f, "this is plain text, not a SQLite file").unwrap();
    let r = vacuum_scan(&s(&f));
    assert!(r.present && r.size_bytes > 0);
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "this is plain text, not a SQLite file");
}

// ----------------------------------------------------------- vacuum execute

#[test]
fn shrinks_a_real_bloated_database_and_reports_the_real_byte_delta() {
    let sc = Scratch::new("ve1");
    let db = sc.path("test.db");
    bloated_db(&db);
    let before = size(&db);
    let r = vacuum_execute(&s(&db), &CleanGuards::default());
    let after = size(&db);
    assert!(after < before, "{after} < {before}");
    assert_eq!(r.freed_bytes, before - after);
    assert!(r.freed_bytes > 0);
    assert_eq!(r.moved_bytes, 0, "compacted in place: freed, nothing moved");
    assert!(r.skipped.is_empty());
}

#[test]
fn never_reports_a_negative_figure_when_nothing_shrinks() {
    let sc = Scratch::new("ve2");
    let db = sc.path("empty.db");
    Connection::open(&db).unwrap().execute_batch("CREATE TABLE t (id INTEGER);").unwrap();
    let r = vacuum_execute(&s(&db), &CleanGuards::default());
    // A vacuum that does not shrink the file frees 0, not a fabricated negative number.
    assert_eq!(r.freed_bytes, 0);
    assert!(r.skipped.is_empty());
}

#[test]
fn skips_a_file_that_is_not_actually_a_sqlite_database_with_a_reason_rather_than_corrupting_it() {
    let sc = Scratch::new("ve3");
    let f = sc.path("notadb.db");
    std::fs::write(&f, "this is plain text, not a SQLite file").unwrap();
    let before = size(&f);
    let r = vacuum_execute(&s(&f), &CleanGuards::default());
    assert_eq!(r.freed_bytes, 0);
    assert_eq!(r.skipped.len(), 1);
    assert_eq!(r.skipped[0].path, s(&f));
    assert!(!r.skipped[0].reason.is_empty());
    assert_eq!(size(&f), before, "untouched");
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "this is plain text, not a SQLite file");
}

#[test]
fn reports_nothing_and_no_error_for_a_file_that_does_not_exist() {
    let sc = Scratch::new("ve4");
    let r = vacuum_execute(&s(&sc.path("nope.db")), &CleanGuards::default());
    assert_eq!(r.freed_bytes, 0);
    assert!(r.skipped.is_empty());
    assert!(!sc.path("nope.db").exists(), "and no database was created in its place");
}

#[test]
fn respects_exclude_extensions_the_same_guard_a_delete_action_would_honor() {
    let sc = Scratch::new("ve5");
    let db = sc.path("test.db");
    bloated_db(&db);
    let before = size(&db);
    let guards = CleanGuards { exclude_extensions: vec![".db".into()], ..CleanGuards::default() };
    let r = vacuum_execute(&s(&db), &guards);
    assert_eq!(r.freed_bytes, 0);
    assert!(r.skipped[0].reason.contains("excluded"), "{}", r.skipped[0].reason);
    assert_eq!(size(&db), before);
}

#[test]
fn respects_skip_recent_hours_refuses_a_file_modified_inside_the_window() {
    let sc = Scratch::new("ve6");
    let db = sc.path("test.db");
    bloated_db(&db);
    let guards = CleanGuards { skip_recent_hours: 24.0, ..CleanGuards::default() };
    let r = vacuum_execute(&s(&db), &guards);
    assert_eq!(r.freed_bytes, 0);
    assert!(r.skipped[0].reason.contains("recently"), "{}", r.skipped[0].reason);
}

#[test]
fn is_exempt_from_quarantine_vacuums_even_with_quarantine_off_since_nothing_is_deleted() {
    let sc = Scratch::new("ve7");
    let db = sc.path("test.db");
    bloated_db(&db);
    let before = size(&db);
    let guards = CleanGuards { auto_quarantine: false, ..CleanGuards::default() };
    let r = vacuum_execute(&s(&db), &guards);
    assert!(size(&db) < before);
    assert!(r.freed_bytes > 0);
}

#[test]
fn a_database_another_connection_holds_is_skipped_not_failed() {
    // A browser that is running keeps its databases locked; the rule must say so and
    // go on, never fail or corrupt.
    let sc = Scratch::new("ve8");
    let db = sc.path("busy.db");
    bloated_db(&db);
    let before = size(&db);
    let holder = Connection::open(&db).unwrap();
    holder.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    let r = vacuum_execute(&s(&db), &CleanGuards::default());
    assert_eq!(r.freed_bytes, 0);
    assert_eq!(r.skipped.len(), 1);
    assert!(r.skipped[0].reason.contains("locked"), "{}", r.skipped[0].reason);
    drop(holder);
    assert_eq!(size(&db), before);
}

// --------------------------------------------------------------------- exec

#[test]
fn runs_real_sql_against_a_real_sqlite_file() {
    let sc = Scratch::new("ex1");
    let f = sc.path("test.sqlite");
    Connection::open(&f).unwrap().execute_batch("CREATE TABLE t (id INTEGER PRIMARY KEY, val TEXT);").unwrap();
    exec(&f, "INSERT INTO t (id, val) VALUES (1, 'hello');").unwrap();
    let got: String =
        Connection::open(&f).unwrap().query_row("SELECT val FROM t WHERE id = 1", [], |r| r.get(0)).unwrap();
    assert_eq!(got, "hello");
}

#[test]
fn a_file_that_is_not_a_database_is_an_error_and_nothing_is_created() {
    let sc = Scratch::new("ex2");
    let f = sc.path("not-a-database.sqlite");
    std::fs::write(&f, "this is not a sqlite file").unwrap();
    let err = exec(&f, "CREATE TABLE t (id INTEGER);").unwrap_err();
    assert_eq!(err, SqliteError::NotADatabase);
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "this is not a sqlite file");
}

#[test]
fn a_missing_file_is_an_error_and_no_database_is_created() {
    let sc = Scratch::new("ex3");
    let f = sc.path("missing.sqlite");
    assert!(exec(&f, "CREATE TABLE t (id INTEGER);").is_err());
    assert!(!f.exists());
}

#[test]
fn sql_far_longer_than_the_command_line_limit_runs() {
    // 3.x writes the script to a temp file because a long `NOT IN (...)` list (a real
    // bookmark list) crosses Windows' ~32,767-character command-line limit. In process
    // there is no command line.
    let sc = Scratch::new("ex4");
    let f = sc.path("long.sqlite");
    Connection::open(&f).unwrap().execute_batch("CREATE TABLE urls (id INTEGER PRIMARY KEY, url TEXT);").unwrap();
    let keep: Vec<String> = (0..4000).map(|i| format!("'https://example.com/{}/{}'", "x".repeat(40), i)).collect();
    let sql = format!("INSERT INTO urls (url) VALUES ('a'); DELETE FROM urls WHERE url NOT IN ({});", keep.join(","));
    assert!(sql.len() > 100_000);
    exec(&f, &sql).unwrap();
    let n: i64 = Connection::open(&f).unwrap().query_row("SELECT count(*) FROM urls", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 0);
}

#[test]
fn a_database_another_connection_holds_is_a_locked_error() {
    let sc = Scratch::new("ex5");
    let f = sc.path("busy.sqlite");
    Connection::open(&f).unwrap().execute_batch("CREATE TABLE t (id INTEGER);").unwrap();
    let holder = Connection::open(&f).unwrap();
    holder.execute_batch("BEGIN EXCLUSIVE;").unwrap();
    assert_eq!(exec(&f, "INSERT INTO t VALUES (1);").unwrap_err(), SqliteError::Locked);
}

// ------------------------------------------------------------------ inspect

#[test]
fn returns_true_when_the_table_genuinely_exists() {
    let sc = Scratch::new("in1");
    let f = sc.path("db.sqlite");
    Connection::open(&f).unwrap().execute_batch("CREATE TABLE urls (id INTEGER);").unwrap();
    assert!(table_exists(&f, "urls"));
}

#[test]
fn returns_false_when_the_table_does_not_exist() {
    let sc = Scratch::new("in2");
    let f = sc.path("db.sqlite");
    Connection::open(&f).unwrap().execute_batch("CREATE TABLE urls (id INTEGER);").unwrap();
    assert!(!table_exists(&f, "visits"));
}

#[test]
fn returns_false_not_a_failure_for_a_file_that_is_not_a_valid_database() {
    let sc = Scratch::new("in3");
    let f = sc.path("notadb.txt");
    std::fs::write(&f, "plain text").unwrap();
    assert!(!table_exists(&f, "urls"));
}

#[test]
fn a_file_too_small_for_a_full_header_is_false_and_leaves_no_stray_file_behind() {
    // 3.x's CLI, pointed at a file too small to fail cleanly, exits 0 and creates a new
    // database named after the query in the working folder. Opening without the
    // create flag cannot do that, and the header is checked first as well.
    let sc = Scratch::new("in4");
    let f = sc.path("tiny.db");
    std::fs::write(&f, "short").unwrap();
    let cwd_before: Vec<_> = std::fs::read_dir(".").unwrap().flatten().map(|e| e.file_name()).collect();
    assert!(!table_exists(&f, "urls"));
    let cwd_after: Vec<_> = std::fs::read_dir(".").unwrap().flatten().map(|e| e.file_name()).collect();
    assert_eq!(cwd_before.len(), cwd_after.len());
    assert!(!cwd_after.iter().any(|n| n.to_string_lossy().starts_with("SELECT")));
    assert_eq!(std::fs::read(&f).unwrap(), b"short");
}

#[test]
fn a_real_header_with_garbage_after_it_is_still_false() {
    let sc = Scratch::new("in5");
    let f = sc.path("fakedb.db");
    let mut bytes = b"SQLite format 3\0".to_vec();
    bytes.extend_from_slice(b"garbage garbage garbage");
    std::fs::write(&f, bytes).unwrap();
    assert!(!table_exists(&f, "urls"));
}

#[test]
fn a_table_name_is_never_spliced_into_the_sql() {
    // 3.x interpolates the name into SQL text because its CLI has no parameter binding
    // and so requires a hard-coded name. Here it is a bound value, so even a hostile
    // one is only ever compared.
    let sc = Scratch::new("in6");
    let f = sc.path("db.sqlite");
    Connection::open(&f).unwrap().execute_batch("CREATE TABLE urls (id INTEGER);").unwrap();
    assert!(!table_exists(&f, "urls' OR '1'='1"));
    assert!(table_exists(&f, "urls"));
}
