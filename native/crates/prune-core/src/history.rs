//! The uninstall history (3.x `uninstallHistory.js` + `historyFields.js`):
//! one JSON line per uninstall in `%LOCALAPPDATA%\Prune\uninstall-history.jsonl`,
//! appended, never rewritten except to add a review's outcome to its entry.
//! Only the fields below are kept, so a caller can never fill the log with
//! anything else; 3.x and 4.0 read each other's lines.
use std::io::{self, Write};
use std::path::Path;

use serde_json::{Map, Value};

const STRING_FIELDS: [&str; 9] = [
    "programName",
    "publisher",
    "version",
    "scanMode",
    "destination",
    "outcome",
    "kind",
    "quarantineBatch",
    "registryBackup",
];
const NUMBER_FIELDS: [&str; 13] = [
    "sizeBytes",
    "leftoversFound",
    "leftoversRemoved",
    "bytesFreed",
    "tasksRemoved",
    "failedCount",
    "filesFound",
    "registryKeysFound",
    "tasksFound",
    "folderCount",
    "fileCount",
    "registryKeyCount",
    "registryValueCount",
];
pub const MAX_TEXT: usize = 500;

/// At most `MAX_TEXT` UTF-16 units, as JavaScript's `slice` counts.
fn clip(text: &str) -> String {
    let mut units = 0;
    text.chars()
        .take_while(|c| {
            units += c.len_utf16();
            units <= MAX_TEXT
        })
        .collect()
}

/// The known string fields (clipped), finite numbers, and a restore point
/// as `{ created, reason? }`; nothing else.
pub fn clean_entry_fields(input: &Value) -> Map<String, Value> {
    let mut out = Map::new();
    for field in STRING_FIELDS {
        if let Some(text) = input.get(field).and_then(Value::as_str) {
            out.insert(field.into(), Value::String(clip(text)));
        }
    }
    for field in NUMBER_FIELDS {
        if let Some(n) = input.get(field).filter(|v| v.is_number()) {
            out.insert(field.into(), n.clone());
        }
    }
    if let Some(created) = input.get("restorePoint").and_then(|r| r.get("created")).and_then(Value::as_bool) {
        let mut point = Map::new();
        point.insert("created".into(), Value::Bool(created));
        if let Some(reason) = input["restorePoint"].get("reason").and_then(Value::as_str) {
            point.insert("reason".into(), Value::String(clip(reason)));
        }
        out.insert("restorePoint".into(), Value::Object(point));
    }
    out
}

fn new_id() -> String {
    let mut bytes = [0u8; 6];
    #[cfg(windows)]
    {
        use windows::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};
        // SAFETY: a plain buffer fill.
        let _ = unsafe { BCryptGenRandom(None, &mut bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    }
    if bytes == [0; 6] {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(1);
        bytes.copy_from_slice(&t.to_le_bytes()[..6]);
    }
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// `{ id, ...fields, timestamp }` appended as one line; the entry written.
pub fn append_in(path: &Path, fields: &Value, now: u64) -> io::Result<Value> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut entry = Map::new();
    entry.insert("id".into(), Value::String(new_id()));
    entry.extend(clean_entry_fields(fields));
    entry.insert("timestamp".into(), now.into());
    let entry = Value::Object(entry);
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(path)?;
    file.write_all(format!("{entry}\n").as_bytes())?;
    Ok(entry)
}

fn lines(path: &Path) -> Vec<String> {
    std::fs::read_to_string(path)
        .map(|t| t.split('\n').filter(|l| !l.is_empty()).map(str::to_owned).collect())
        .unwrap_or_default()
}

/// Every entry, newest first. A line from before ids existed is
/// `legacy-<line>`; a damaged line is skipped, never hiding the rest.
pub fn all_in(path: &Path) -> Vec<Value> {
    let mut entries: Vec<Value> = lines(path)
        .iter()
        .enumerate()
        .filter_map(|(index, line)| {
            let mut entry: Value = serde_json::from_str(line).ok()?;
            let object = entry.as_object_mut()?;
            if object.get("id").is_none_or(|id| id.as_str().is_none_or(str::is_empty)) {
                object.insert("id".into(), Value::String(format!("legacy-{index}")));
            }
            Some(entry)
        })
        .collect();
    entries.reverse();
    entries
}

pub fn recent_in(path: &Path, limit: usize) -> Vec<Value> {
    all_in(path).into_iter().take(limit).collect()
}

/// Adds `fields` (cleaned) to the entry with this id; false when there is
/// none. Written to a temporary file and renamed over the log.
pub fn update_in(path: &Path, id: &str, fields: &Value) -> bool {
    let patch = clean_entry_fields(fields);
    let mut found = false;
    let rewritten: Vec<String> = lines(path)
        .into_iter()
        .enumerate()
        .map(|(index, line)| {
            let Ok(Value::Object(mut entry)) = serde_json::from_str::<Value>(&line) else { return line };
            let entry_id =
                entry.get("id").and_then(Value::as_str).map(str::to_owned).unwrap_or_else(|| format!("legacy-{index}"));
            if entry_id != id {
                return line;
            }
            found = true;
            entry.insert("id".into(), Value::String(entry_id));
            entry.extend(patch.clone());
            Value::Object(entry).to_string()
        })
        .collect();
    if !found {
        return false;
    }
    let temp = path.with_extension(format!("jsonl.{}.tmp", std::process::id()));
    std::fs::write(&temp, rewritten.join("\n") + "\n").and_then(|()| std::fs::rename(&temp, path)).is_ok()
}

/// Removes the log; how many entries it held.
pub fn clear_in(path: &Path) -> usize {
    let count = all_in(path).len();
    if path.exists() {
        let _ = std::fs::remove_file(path);
    }
    count
}

/// The route's rule: a program name is required; nothing is written when
/// the history is turned off (`keepUninstallHistory: false`). The new id.
pub fn record_in(path: &Path, fields: &Value, keep_history: bool, now: u64) -> Result<Option<String>, String> {
    if fields.get("programName").and_then(Value::as_str).is_none_or(str::is_empty) {
        return Err("programName is required".into());
    }
    if !keep_history {
        return Ok(None);
    }
    let entry = append_in(path, fields, now).map_err(|e| e.to_string())?;
    Ok(entry["id"].as_str().map(str::to_owned))
}

/// Into the app's own log.
pub fn record(fields: &Value, keep_history: bool) -> Result<Option<String>, String> {
    record_in(&crate::data_dirs::history_file(), fields, keep_history, now_ms())
}

pub fn update(id: &str, fields: &Value) -> bool {
    update_in(&crate::data_dirs::history_file(), id, fields)
}

pub fn all() -> Vec<Value> {
    all_in(&crate::data_dirs::history_file())
}

pub fn clear() -> usize {
    clear_in(&crate::data_dirs::history_file())
}
