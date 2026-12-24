//! The `cookie` action: a browser's cookie database (3.x
//! `cleanerActions/cookie.js`).
//!
//! Two real outcomes, chosen by whether a keep list matches anything **in this
//! file**:
//!
//! - No keep list, or one that matches no row here: the whole file is removed,
//!   like a `delete` action's file, through Quarantine (or the Recycle Bin with
//!   Quarantine off). The outcome is the same whatever the reason nothing
//!   survived, so it is the same road.
//! - A keep list that matches: a surgical `DELETE` of every other row and a
//!   `VACUUM`, with the original copied into Quarantine first.
//!
//! The saved "Delete now" mode does not apply: a removed or edited cookie
//! database is always recoverable. A file that is not a recognised cookie
//! database is skipped with a reason rather than risked.
use std::path::Path;

use rusqlite::{Connection, OpenFlags};

use super::cookie_sql::{KEEP_TABLE, kept_condition, normalize_domain};
use super::sqlite::{SqliteError, classify, find_table, open_with, prepare_for_edit};
use super::{ActionResult, Hooks, modified_ms, single_file_hold};
use crate::clean::guards::{CleanGuards, Held};
use crate::removal::model::FailedFile;
use crate::removal::quarantine::{Edit, QuarantineOptions};

/// Which of the two real cookie-table shapes a database has: Chromium's
/// (`cookies`, `host_key`) or Firefox's (`moz_cookies`, `host`). The action never
/// needs to know which browser wrote the file, only which of these it holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CookieTable {
    Chromium,
    Firefox,
}

impl CookieTable {
    pub fn table(self) -> &'static str {
        match self {
            CookieTable::Chromium => "cookies",
            CookieTable::Firefox => "moz_cookies",
        }
    }
    pub fn host_column(self) -> &'static str {
        match self {
            CookieTable::Chromium => "host_key",
            CookieTable::Firefox => "host",
        }
    }
}

/// The cookie table in this database, `None` when it has neither.
pub fn detect_table(path: &str) -> Result<Option<CookieTable>, SqliteError> {
    Ok(find_table(Path::new(path), &["cookies", "moz_cookies"])?
        .map(|name| if name == "cookies" { CookieTable::Chromium } else { CookieTable::Firefox }))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CookieScan {
    pub size_bytes: u64,
    pub present: bool,
}

/// Whether the file is there and how big: never opens it, never changes it.
pub fn scan(path: &str) -> CookieScan {
    match std::fs::metadata(path) {
        Ok(meta) => CookieScan { size_bytes: meta.len(), present: true },
        Err(_) => CookieScan { size_bytes: 0, present: false },
    }
}

/// The user-facing reason for a database that could not be edited. Deliberately not
/// the tool's own text, which would carry real paths and SQL to the screen.
const COULD_NOT_CLEAN: &str = "could not clean cookies: the database may be in use or corrupted";

fn skip(path: &str, reason: impl Into<String>) -> ActionResult {
    ActionResult { skipped: vec![Held { path: path.to_owned(), reason: reason.into() }], ..ActionResult::default() }
}

fn fill_keep_table(conn: &Connection, keep: &[String]) -> Result<(), SqliteError> {
    conn.execute_batch(&format!("CREATE TEMP TABLE {} (d TEXT);", KEEP_TABLE.trim_start_matches("temp.")))
        .map_err(classify)?;
    let mut insert = conn.prepare(&format!("INSERT INTO {KEEP_TABLE} (d) VALUES (?1)")).map_err(classify)?;
    for domain in keep {
        insert.execute([normalize_domain(domain)]).map_err(classify)?;
    }
    Ok(())
}

/// How many rows the keep list keeps in this file.
fn count_kept(path: &Path, table: CookieTable, keep: &[String]) -> Result<i64, SqliteError> {
    let conn = open_with(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    fill_keep_table(&conn, keep)?;
    conn.query_row(
        &format!("SELECT COUNT(*) FROM {} WHERE {}", table.table(), kept_condition(table.host_column())),
        [],
        |row| row.get(0),
    )
    .map_err(classify)
}

/// Deletes every row the keep list does not keep, then compacts the file.
fn delete_all_but(path: &Path, table: CookieTable, keep: &[String]) -> Result<(), SqliteError> {
    let conn = open_with(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    fill_keep_table(&conn, keep)?;
    conn.execute_batch(&format!(
        "DELETE FROM {} WHERE NOT {}; VACUUM;",
        table.table(),
        kept_condition(table.host_column())
    ))
    .map_err(classify)
}

/// Executes a `cookie` action on one database.
pub fn execute(path: &str, rule_name: &str, guards: &CleanGuards, hooks: &Hooks) -> ActionResult {
    let Ok(before) = std::fs::metadata(path) else {
        return ActionResult::default();
    };
    if let Some(reason) = single_file_hold(path, modified_ms(&before), guards) {
        return skip(path, reason);
    }
    let file = Path::new(path);
    let keep = &guards.cookie_keep_list;
    let program = format!("Deep Clean: {rule_name}");

    if !keep.is_empty() {
        let table = match detect_table(path) {
            Ok(Some(table)) => table,
            Ok(None) => return skip(path, "not a recognized cookie database"),
            Err(SqliteError::Locked) => return skip(path, COULD_NOT_CLEAN),
            Err(e) => return skip(path, format!("not a valid cookie database: {e}")),
        };
        let kept = match count_kept(file, table, keep) {
            Ok(n) => n,
            Err(SqliteError::Locked) => return skip(path, COULD_NOT_CLEAN),
            Err(e) => return skip(path, format!("not a valid cookie database: {e}")),
        };
        if kept > 0 {
            if prepare_for_edit(file).is_err() {
                return skip(path, COULD_NOT_CLEAN);
            }
            let mut edit = |real: &Path| delete_all_but(real, table, keep).map_err(std::io::Error::other);
            return match hooks.store.quarantine_file_edit(&program, file, Edit::Run(&mut edit)) {
                Ok(manifest) => {
                    let after = std::fs::metadata(path).map_or(before.len(), |m| m.len());
                    // The original is in Quarantine: moved, not freed.
                    ActionResult {
                        moved_bytes: before.len().saturating_sub(after),
                        quarantine_batch: Some(manifest.batch_dir),
                        ..ActionResult::default()
                    }
                }
                Err(_) => skip(path, COULD_NOT_CLEAN),
            };
        }
        // Nothing here is kept: the whole file goes, the same road as below.
    }

    if !guards.auto_quarantine {
        let outcome = (hooks.recycle)(&[path.to_owned()]);
        if !outcome.failed.is_empty() {
            let reason = match outcome.error {
                Some(e) => format!("could not be recycled: {e}"),
                None => "could not be recycled".to_owned(),
            };
            return skip(path, reason);
        }
        return ActionResult { moved_bytes: before.len(), recycled: true, ..ActionResult::default() };
    }

    // Best effort: fold a write-ahead log into the file, so the copy Undo restores is
    // complete. A file that is not a database, or is in use, is left to the removal.
    let _ = prepare_for_edit(file);
    let manifest = hooks.store.quarantine_and_delete(&program, &[path.to_owned()], &[], &QuarantineOptions::default());
    if manifest.files.is_empty() {
        let skipped =
            manifest.failed_files.into_iter().map(|FailedFile { path, reason }| Held { path, reason }).collect();
        return ActionResult { skipped, ..ActionResult::default() };
    }
    ActionResult {
        moved_bytes: manifest.total_size_bytes.unwrap_or(before.len()),
        quarantine_batch: Some(manifest.batch_dir),
        ..ActionResult::default()
    }
}
