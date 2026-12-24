//! The browser history actions (3.x `chromeAutofill.js`, `chromeKeywords.js`,
//! `chromeHistory.js`, `mozillaUrlHistory.js`, `mozillaFavicons.js`).
//!
//! All five are one shape: the file must be there and clear of the guards, must
//! be the kind of database it claims to be, must be writable right now, and then
//! its original is copied into Quarantine and the rows are deleted **in one
//! transaction**, followed by a compaction. So a failure part-way leaves the file
//! exactly as it was (3.x's tool keeps going after an error and leaves a
//! half-edited one), and every edit can be undone.
//!
//! The history cleaners keep bookmarked pages. Where the bookmarks cannot be read
//! and understood, the history is not touched at all: "cannot verify what is
//! bookmarked" is a reason to hold back, never a licence to delete everything.
use std::path::Path;

use rusqlite::{Connection, OpenFlags};
use serde_json::Value;

use super::sqlite::{SqliteError, classify, find_table, open_with, prepare_for_edit, table_exists};
use super::{ActionResult, Hooks, modified_ms, single_file_hold};
use crate::clean::guards::{CleanGuards, Held};
use crate::removal::quarantine::Edit;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BrowserScan {
    pub size_bytes: u64,
    pub present: bool,
}

/// Every one of these scans the same way: the file's size, an upper bound on what
/// clearing could reclaim. Never opens the file.
pub fn scan(path: &str) -> BrowserScan {
    match std::fs::metadata(path) {
        Ok(meta) => BrowserScan { size_bytes: meta.len(), present: true },
        Err(_) => BrowserScan { size_bytes: 0, present: false },
    }
}

fn skip(path: &str, reason: &str) -> ActionResult {
    ActionResult { skipped: vec![Held { path: path.to_owned(), reason: reason.to_owned() }], ..ActionResult::default() }
}

/// The file's size, when it is there and the guards allow touching it; otherwise
/// the result to give back.
fn admit(path: &str, guards: &CleanGuards) -> Result<u64, Box<ActionResult>> {
    let Ok(meta) = std::fs::metadata(path) else {
        return Err(Box::default());
    };
    match single_file_hold(path, modified_ms(&meta), guards) {
        Some(reason) => Err(Box::new(skip(path, reason))),
        None => Ok(meta.len()),
    }
}

/// Is one of `tables` there? A file that is not such a database gets `unrecognized`;
/// one another program holds gets `in_use`.
fn recognize(path: &str, tables: &[&str], unrecognized: &str, in_use: &str) -> Result<(), Box<ActionResult>> {
    match find_table(Path::new(path), tables) {
        Ok(Some(_)) => Ok(()),
        Err(SqliteError::Locked) => Err(Box::new(skip(path, in_use))),
        _ => Err(Box::new(skip(path, unrecognized))),
    }
}

/// Copies the original into Quarantine, then runs `change` (which does its own
/// transaction) on the real file and compacts it.
fn edit_database(
    path: &str,
    before: u64,
    rule_name: &str,
    failure: &str,
    hooks: &Hooks,
    change: &dyn Fn(&Connection) -> Result<(), SqliteError>,
) -> ActionResult {
    let file = Path::new(path);
    if prepare_for_edit(file).is_err() {
        return skip(path, failure);
    }
    let mut apply = |real: &Path| -> std::io::Result<()> {
        let run = || -> Result<(), SqliteError> {
            let conn = open_with(real, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
            change(&conn)?;
            conn.execute_batch("VACUUM;").map_err(classify)
        };
        run().map_err(std::io::Error::other)
    };
    match hooks.store.quarantine_file_edit(&format!("Deep Clean: {rule_name}"), file, Edit::Run(&mut apply)) {
        Ok(manifest) => {
            let after = std::fs::metadata(path).map_or(before, |m| m.len());
            // The original is in Quarantine: moved, not freed.
            ActionResult {
                moved_bytes: before.saturating_sub(after),
                quarantine_batch: Some(manifest.batch_dir),
                ..ActionResult::default()
            }
        }
        Err(_) => skip(path, failure),
    }
}

/// Runs `statements` as one transaction: all of them happen, or none.
fn atomically(conn: &Connection, statements: &str) -> Result<(), SqliteError> {
    conn.execute_batch(&format!("BEGIN IMMEDIATE; {statements} COMMIT;")).map_err(classify)
}

// ----------------------------------------------------------------- autofill

/// Clears the Chrome `Web Data` file's `autofill` table (the raw form-field value
/// history, and only that: saved addresses and cards are a different, riskier
/// feature).
pub fn chrome_autofill(path: &str, rule_name: &str, guards: &CleanGuards, hooks: &Hooks) -> ActionResult {
    const FAILED: &str = "could not clear autofill data: the database may be in use or corrupted";
    let before = match admit(path, guards) {
        Ok(size) => size,
        Err(result) => return *result,
    };
    if let Err(result) = recognize(path, &["autofill"], "not a recognized Chrome Web Data file", FAILED) {
        return *result;
    }
    edit_database(path, before, rule_name, FAILED, hooks, &|conn| atomically(conn, "DELETE FROM autofill;"))
}

// ----------------------------------------------------------- search engines

/// Deletes only the search engines the person added (`date_created != 0`; the
/// browser's own have 0) and resets usage counts, in `keywords` and, where old
/// Chrome left one, `keywords_backup`.
pub fn chrome_keywords(path: &str, rule_name: &str, guards: &CleanGuards, hooks: &Hooks) -> ActionResult {
    const FAILED: &str = "could not clear search engine data: the database may be in use or corrupted";
    let before = match admit(path, guards) {
        Ok(size) => size,
        Err(result) => return *result,
    };
    if let Err(result) = recognize(path, &["keywords"], "not a recognized Chrome Web Data file", FAILED) {
        return *result;
    }
    let has_backup = table_exists(Path::new(path), "keywords_backup");
    edit_database(path, before, rule_name, FAILED, hooks, &|conn| {
        let mut sql =
            "DELETE FROM keywords WHERE NOT date_created = 0; UPDATE keywords SET usage_count = 0;".to_owned();
        if has_backup {
            sql.push_str(
                "DELETE FROM keywords_backup WHERE NOT date_created = 0; UPDATE keywords_backup SET usage_count = 0;",
            );
        }
        atomically(conn, &sql)
    })
}

// ------------------------------------------------------------ Chrome history

/// Every URL in the `Bookmarks` file beside a History file. `Ok(empty)` when there
/// is no such file (nothing to keep, the normal case). `Err` when it exists but
/// cannot be read and understood: not JSON, or without a `roots` object (3.x
/// reads the latter as "nothing bookmarked" and then deletes all history).
fn bookmarked_urls(history: &Path) -> Result<Vec<String>, ()> {
    let file = history.parent().map(|d| d.join("Bookmarks")).ok_or(())?;
    // Not being able to tell whether it is there is not the same as it not being there.
    if !file.try_exists().map_err(|_| ())? {
        return Ok(Vec::new());
    }
    let data: Value = serde_json::from_slice(&std::fs::read(&file).map_err(|_| ())?).map_err(|_| ())?;
    let roots = data.get("roots").and_then(Value::as_object).ok_or(())?;
    let mut urls = Vec::new();
    let mut pending: Vec<&Value> = roots.values().collect();
    while let Some(node) = pending.pop() {
        match node.get("type").and_then(Value::as_str) {
            Some("folder") => pending.extend(node.get("children").and_then(Value::as_array).into_iter().flatten()),
            Some("url") => urls.extend(node.get("url").and_then(Value::as_str).map(str::to_owned)),
            _ => {}
        }
    }
    Ok(urls)
}

/// Clears browsing history, keeping bookmarked URLs' own rows in `urls`.
/// Bookmarks are read **before** anything is touched.
pub fn chrome_history(path: &str, rule_name: &str, guards: &CleanGuards, hooks: &Hooks) -> ActionResult {
    const FAILED: &str = "could not clear history: the database may be in use or corrupted";
    let before = match admit(path, guards) {
        Ok(size) => size,
        Err(result) => return *result,
    };
    if let Err(result) = recognize(path, &["urls"], "not a recognized Chrome History file", FAILED) {
        return *result;
    }
    let Ok(bookmarks) = bookmarked_urls(Path::new(path)) else {
        return skip(path, "could not verify bookmarked URLs \u{2014} Bookmarks file is unreadable or corrupt");
    };
    let extra: Vec<&str> = ["visits", "keyword_search_terms", "downloads", "segments", "segment_usage"]
        .into_iter()
        .filter(|table| table_exists(Path::new(path), table))
        .collect();
    edit_database(path, before, rule_name, FAILED, hooks, &|conn| {
        conn.execute_batch("CREATE TEMP TABLE prune_bookmarks (u TEXT);").map_err(classify)?;
        {
            let mut insert = conn.prepare("INSERT INTO temp.prune_bookmarks (u) VALUES (?1)").map_err(classify)?;
            for url in &bookmarks {
                insert.execute([url]).map_err(classify)?;
            }
        }
        let mut sql = "DELETE FROM urls WHERE url NOT IN (SELECT u FROM temp.prune_bookmarks);".to_owned();
        for table in &extra {
            sql.push_str(&format!("DELETE FROM {table};"));
        }
        atomically(conn, &sql)
    })
}

// ----------------------------------------------------------- Firefox history

/// Clears a Firefox-family `places.sqlite`'s history, keeping bookmarked places
/// (bookmarks live in `moz_bookmarks`, pointing at `moz_places`). Every other
/// table is checked for before it is touched: not all versions have them all.
pub fn mozilla_url_history(path: &str, rule_name: &str, guards: &CleanGuards, hooks: &Hooks) -> ActionResult {
    const FAILED: &str = "could not clear history: the database may be in use or corrupted";
    let before = match admit(path, guards) {
        Ok(size) => size,
        Err(result) => return *result,
    };
    if let Err(result) =
        recognize(path, &["moz_places", "moz_historyvisits"], "not a recognized Firefox places database", FAILED)
    {
        return *result;
    }
    let file = Path::new(path);
    let has = |table: &str| table_exists(file, table);
    let places = has("moz_places");
    let mut sql = String::new();
    if places {
        sql.push_str(
            "DELETE FROM moz_places WHERE id IN (SELECT moz_places.id FROM moz_places
               LEFT JOIN moz_bookmarks ON moz_bookmarks.fk = moz_places.id WHERE moz_bookmarks.id IS NULL);
             UPDATE moz_places SET visit_count = 0, frecency = -1, last_visit_date = NULL;",
        );
    }
    if places && has("moz_annos") {
        sql.push_str(
            "DELETE FROM moz_annos WHERE id IN (SELECT moz_annos.id FROM moz_annos
               LEFT JOIN moz_places ON moz_annos.place_id = moz_places.id WHERE moz_places.id IS NULL);",
        );
    }
    if has("moz_historyvisits") {
        sql.push_str("DELETE FROM moz_historyvisits;");
    }
    if places && has("moz_inputhistory") {
        sql.push_str("DELETE FROM moz_inputhistory WHERE place_id NOT IN (SELECT id FROM moz_places);");
    }
    if has("moz_origins") {
        sql.push_str(
            "DELETE FROM moz_origins WHERE id NOT IN (SELECT DISTINCT origin_id FROM moz_places);
             UPDATE moz_origins SET frecency = -1;",
        );
    }
    if has("moz_meta") {
        sql.push_str("DELETE FROM moz_meta WHERE key LIKE 'origin_frecency_%';");
    }
    if has("moz_hosts") {
        sql.push_str("DELETE FROM moz_hosts;");
    }
    edit_database(path, before, rule_name, FAILED, hooks, &|conn| atomically(conn, &sql))
}

// ---------------------------------------------------------- Firefox favicons

/// Removes favicon entries for pages that are not bookmarked, reading the sibling
/// `places.sqlite` (no row of it is changed, so it is not quarantined).
pub fn mozilla_favicons(path: &str, rule_name: &str, guards: &CleanGuards, hooks: &Hooks) -> ActionResult {
    const FAILED: &str = "could not clear favicons: the database may be in use or corrupted";
    let before = match admit(path, guards) {
        Ok(size) => size,
        Err(result) => return *result,
    };
    if let Err(result) = recognize(path, &["moz_pages_w_icons"], "not a recognized Firefox favicons database", FAILED) {
        return *result;
    }
    let file = Path::new(path);
    let Some(places) = file.parent().map(|d| d.join("places.sqlite")).filter(|p| p.exists()) else {
        return skip(path, "no sibling places.sqlite found to check bookmarks against");
    };
    let to_pages = table_exists(file, "moz_icons_to_pages");
    let icons = table_exists(file, "moz_icons");
    edit_database(path, before, rule_name, FAILED, hooks, &|conn| {
        conn.execute("ATTACH DATABASE ?1 AS places", [places.to_string_lossy()]).map_err(classify)?;
        let mut sql = "DELETE FROM moz_pages_w_icons WHERE page_url NOT IN (SELECT url FROM places.moz_places
             WHERE id IN (SELECT DISTINCT fk FROM places.moz_bookmarks WHERE fk IS NOT NULL));"
            .to_owned();
        if to_pages {
            sql.push_str("DELETE FROM moz_icons_to_pages WHERE page_id NOT IN (SELECT id FROM moz_pages_w_icons);");
        }
        if icons && to_pages {
            sql.push_str("DELETE FROM moz_icons WHERE id NOT IN (SELECT icon_id FROM moz_icons_to_pages);");
        }
        atomically(conn, &sql)?;
        // Detached so the compaction below is of the favicons file alone.
        conn.execute_batch("DETACH DATABASE places;").map_err(classify)
    })
}
