//! The `json` action: delete one key from a JSON file in place (3.x
//! `cleanerActions/json.js`).
//!
//! Never a whole-file delete: the rest of the file's data (siblings, other
//! settings) must survive, so the file is parsed, the one key removed, and the
//! file rewritten, with the original saved in Quarantine first. A missing file,
//! an address that does not resolve and a file that is not valid JSON are all
//! reported without failing: "nothing to clean" and "cannot safely touch this"
//! are normal outcomes.
//!
//! The same two guards apply as to any single file an action edits (the excluded
//! folders and types, the recent window). The saved removal mode does not: an
//! edit always keeps the original, in Quarantine or, with Quarantine off, the
//! Recycle Bin.
//!
//! A rule without its `address` is the one thing this fails on rather than
//! reports, and it fails the same way at scan and at execute (3.x's scan once
//! swallowed that error and answered "not present" for ever).
//!
//! Numbers survive exactly: JavaScript reads every JSON number as a double, so
//! 3.x's rewrite silently changes any integer past 2^53 (browsers store
//! timestamps that large); here they come back as written.
use std::fmt;
use std::io;
use std::path::Path;

use serde_json::Value;

use super::json_address::{contains, remove};
use super::{ActionResult, Hooks, modified_ms, single_file_hold};
use crate::clean::guards::{CleanGuards, Held};
use crate::removal::quarantine::Edit;

#[derive(Debug)]
pub enum JsonError {
    /// A malformed rule: the `address` is missing.
    MissingAddress(String),
    Io(io::Error),
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            JsonError::MissingAddress(path) => write!(f, "json action for {path} is missing 'address'"),
            JsonError::Io(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for JsonError {}

impl From<io::Error> for JsonError {
    fn from(e: io::Error) -> Self {
        JsonError::Io(e)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct JsonScan {
    pub size_bytes: u64,
    /// The address genuinely resolves inside the file right now.
    pub present: bool,
}

/// Does the address resolve in this file? Never touches anything.
pub fn scan(path: &str, address: &str) -> Result<JsonScan, JsonError> {
    if address.is_empty() {
        return Err(JsonError::MissingAddress(path.to_owned()));
    }
    let Ok(meta) = std::fs::metadata(path) else {
        return Ok(JsonScan { size_bytes: 0, present: false });
    };
    let present = std::fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice::<Value>(&bytes).ok())
        .is_some_and(|value| contains(&value, address));
    Ok(JsonScan { size_bytes: meta.len(), present })
}

fn skipped(path: &str, reason: String) -> ActionResult {
    ActionResult { skipped: vec![Held { path: path.to_owned(), reason }], ..ActionResult::default() }
}

/// Removes the addressed key from the file.
pub fn execute(
    path: &str,
    address: &str,
    rule_name: &str,
    guards: &CleanGuards,
    hooks: &Hooks,
) -> Result<ActionResult, JsonError> {
    if address.is_empty() {
        return Err(JsonError::MissingAddress(path.to_owned()));
    }
    let Ok(before) = std::fs::metadata(path) else {
        return Ok(ActionResult::default());
    };
    if let Some(reason) = single_file_hold(path, modified_ms(&before), guards) {
        return Ok(skipped(path, reason.to_owned()));
    }
    let mut value: Value = match std::fs::read(path)
        .map_err(|e| e.to_string())
        .and_then(|b| serde_json::from_slice(&b).map_err(|e| e.to_string()))
    {
        Ok(v) => v,
        Err(why) => return Ok(skipped(path, format!("not valid JSON: {why}"))),
    };
    if !remove(&mut value, address) {
        return Ok(ActionResult::default());
    }
    let new_content = serde_json::to_string(&value).map_err(io::Error::other)?;

    if !guards.auto_quarantine {
        let outcome = (hooks.recycle)(&[path.to_owned()]);
        if !outcome.recycled.iter().any(|p| p == path) {
            let why = outcome.error.unwrap_or_else(|| "the operation did not report success".to_owned());
            return Ok(skipped(path, format!("failed to send to Recycle Bin: {why}")));
        }
        // The bin took the original away; the file still has to land as valid JSON even if
        // this write is interrupted, so it is written beside and swapped in.
        let temp = format!("{path}.prune-tmp");
        std::fs::write(&temp, new_content)?;
        std::fs::rename(&temp, path)?;
        let after = std::fs::metadata(path).map_or(0, |m| m.len());
        return Ok(ActionResult {
            moved_bytes: before.len().saturating_sub(after),
            recycled: true,
            ..ActionResult::default()
        });
    }

    let manifest = hooks.store.quarantine_file_edit(
        &format!("Deep Clean: {rule_name}"),
        Path::new(path),
        Edit::NewContent(new_content.into_bytes()),
    )?;
    let after = std::fs::metadata(path).map_or(0, |m| m.len());
    // What left the file is still in Quarantine: moved, not freed.
    Ok(ActionResult {
        moved_bytes: before.len().saturating_sub(after),
        quarantine_batch: Some(manifest.batch_dir),
        ..ActionResult::default()
    })
}
