//! SQLite for the Deep Clean actions: compact a database in place, run SQL
//! against one, ask whether a table is there (3.x `cleanerActions/sqliteVacuum.js`,
//! `sqliteExec.js`, `sqliteInspect.js`).
//!
//! 3.x ships a `sqlite3.exe` and spawns it for every one of these. 4.0 runs SQLite
//! in process (`rusqlite`, with SQLite bundled), so nothing extra is shipped or
//! trusted, errors are typed rather than text, there is no command-line length
//! limit (3.x writes long scripts to a temp file to get round it), and a table name
//! is a bound value, never spliced into the SQL.
//!
//! Every database is opened for reading and writing **without** the create flag.
//! `sqlite3.exe` pointed at a file too small to fail cleanly exits 0 and creates a
//! new empty database, named after the query, in the working folder; this cannot.
//!
//! A database another program holds locked (a browser that is running) is a
//! [`SqliteError::Locked`], reported by the caller as a skipped file and never a
//! failure of the rule.
use std::fmt;
use std::io::Read;
use std::path::Path;
use std::time::Duration;

use rusqlite::{Connection, ErrorCode, OpenFlags};

use super::{ActionResult, modified_ms, single_file_hold};
use crate::clean::guards::{CleanGuards, Held};

/// Why a database could not be used.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SqliteError {
    /// Another connection (a program that is running) has it locked.
    Locked,
    /// The file is not a SQLite database.
    NotADatabase,
    Other(String),
}

impl fmt::Display for SqliteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SqliteError::Locked => f.write_str("database is locked"),
            SqliteError::NotADatabase => f.write_str("file is not a database"),
            SqliteError::Other(why) => f.write_str(why),
        }
    }
}

impl std::error::Error for SqliteError {}

pub(crate) fn classify(e: rusqlite::Error) -> SqliteError {
    match &e {
        rusqlite::Error::SqliteFailure(failure, _) => match failure.code {
            ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked => SqliteError::Locked,
            ErrorCode::NotADatabase => SqliteError::NotADatabase,
            _ => SqliteError::Other(e.to_string()),
        },
        _ => SqliteError::Other(e.to_string()),
    }
}

/// How long to wait on a lock before giving up: a program that has the database
/// open keeps it, so waiting longer would only make a clean slow.
const BUSY_WAIT: Duration = Duration::from_millis(250);

/// Opens `path` with these flags (never with the create flag: callers pass read-only or read-write).
pub(crate) fn open_with(path: &Path, flags: OpenFlags) -> Result<Connection, SqliteError> {
    open(path, flags | OpenFlags::SQLITE_OPEN_NO_MUTEX)
}

fn open(path: &Path, flags: OpenFlags) -> Result<Connection, SqliteError> {
    let conn = Connection::open_with_flags(path, flags).map_err(classify)?;
    conn.busy_timeout(BUSY_WAIT).map_err(classify)?;
    Ok(conn)
}

fn open_read_write(path: &Path) -> Result<Connection, SqliteError> {
    open(path, OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX)
}

/// Runs `sql` (any number of statements) against the database at `db`.
pub fn exec(db: &Path, sql: &str) -> Result<(), SqliteError> {
    open_read_write(db)?.execute_batch(sql).map_err(classify)
}

/// Which of `names` is a table in the database (the first that is), `None` when
/// none is. Unlike [`table_exists`] a file that is not a database, or is locked, is
/// an error that says which.
pub fn find_table(db: &Path, names: &[&str]) -> Result<Option<String>, SqliteError> {
    match read_header(db) {
        // ERROR_SHARING_VIOLATION, ERROR_LOCK_VIOLATION: a running program's file.
        Err(e) if matches!(e.raw_os_error(), Some(32 | 33)) => return Err(SqliteError::Locked),
        Ok(header) if &header == MAGIC => {}
        _ => return Err(SqliteError::NotADatabase),
    }
    let conn = open(db, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX)?;
    for name in names {
        let found =
            conn.query_row("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1", [name], |_| Ok(()));
        match found {
            Ok(()) => return Ok(Some((*name).to_owned())),
            Err(rusqlite::Error::QueryReturnedNoRows) => {}
            Err(e) => return Err(classify(e)),
        }
    }
    Ok(None)
}

/// Gets a database ready for an edit that must be undoable: it must be writable
/// now (so a running program's file is refused *before* anything is copied
/// aside), and anything still sitting in its write-ahead log is folded into the
/// main file, which is the only file Quarantine copies.
pub fn prepare_for_edit(db: &Path) -> Result<(), SqliteError> {
    let conn = open_read_write(db)?;
    // A checkpoint that could not finish (something is still reading the log) says so
    // in its first column rather than failing.
    let busy: i64 = conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0)).map_err(classify)?;
    if busy != 0 {
        return Err(SqliteError::Locked);
    }
    conn.execute_batch("BEGIN IMMEDIATE; ROLLBACK;").map_err(classify)
}

/// Every valid SQLite file starts with this exact 16-byte header.
const MAGIC: &[u8; 16] = b"SQLite format 3\0";

fn read_header(path: &Path) -> std::io::Result<[u8; 16]> {
    let mut header = [0u8; 16];
    std::fs::File::open(path)?.read_exact(&mut header)?;
    Ok(header)
}

fn has_magic_header(path: &Path) -> bool {
    read_header(path).is_ok_and(|header| &header == MAGIC)
}

/// Whether `table` is in the database: `false` for a missing table **or** a file
/// that is not a database at all (every caller treats the two alike: nothing to do).
/// The header is checked first, so a file that is not one is never opened as one.
pub fn table_exists(db: &Path, table: &str) -> bool {
    if !has_magic_header(db) {
        return false;
    }
    let Ok(conn) = open(db, OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX) else {
        return false;
    };
    conn.query_row("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1", [table], |_| Ok(())).is_ok()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VacuumScan {
    /// The file's current size: an upper bound on what a vacuum could reclaim, not a
    /// promise. SQLite's free-page figure is only knowable by running VACUUM, and a
    /// scan never changes anything.
    pub size_bytes: u64,
    pub present: bool,
}

/// How much a `sqlite.vacuum` action could give back, without touching anything. A
/// file the guards would hold back still reports its real size; only `execute` skips it.
pub fn vacuum_scan(path: &str) -> VacuumScan {
    match std::fs::metadata(path) {
        Ok(meta) => VacuumScan { size_bytes: meta.len(), present: true },
        Err(_) => VacuumScan { size_bytes: 0, present: false },
    }
}

fn skip(path: &str, reason: String) -> ActionResult {
    ActionResult { skipped: vec![Held { path: path.to_owned(), reason }], ..ActionResult::default() }
}

/// Compacts the database in place: the file's size before, `VACUUM`, its size
/// after. The figure is the real byte delta and never negative: a vacuum that does
/// not shrink the file frees 0, not an invented negative number.
///
/// A file that is not a database, or is locked, is skipped with a reason rather than
/// risking corruption; a missing file is nothing to clean, not an error. The
/// excluded folders and types and the recent window apply as to a `delete`; the
/// Quarantine choice does not: the file is not removed, it is rewritten in place, so
/// "move it to Quarantine first" has no meaning here.
pub fn vacuum_execute(path: &str, guards: &CleanGuards) -> ActionResult {
    let Ok(before) = std::fs::metadata(path) else {
        return ActionResult::default();
    };
    if let Some(reason) = single_file_hold(path, modified_ms(&before), guards) {
        return skip(path, reason.to_owned());
    }
    if let Err(e) = exec(Path::new(path), "VACUUM;") {
        return skip(path, e.to_string());
    }
    let after = std::fs::metadata(path).map_or(before.len(), |m| m.len());
    ActionResult { freed_bytes: before.len().saturating_sub(after), ..ActionResult::default() }
}
