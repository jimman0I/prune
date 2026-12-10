//! The running total of space Prune has given back (`stats.js`), in 3.x's
//! `stats.json`: `{ version: 1, freedBytes, since, updatedAt }`.
//!
//! Counted only when space really comes back: a permanent deletion, an
//! emptied Quarantine batch. Moving something into Quarantine frees nothing.
//! Recording never fails a removal: a write that fails leaves the old total.
use std::path::Path;
use std::sync::Mutex;

use serde_json::{Map, Value};

use crate::data_dirs::stats_file;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stats {
    pub freed_bytes: u64,
    /// When the first byte was counted (ms since 1970), or `None` before.
    pub since: Option<u64>,
}

/// JavaScript's `Number.MAX_SAFE_INTEGER`, which 3.x caps the total at.
const MAX_SAFE: u64 = (1 << 53) - 1;

/// Two removals finishing together each add to the other's result.
static WRITES: Mutex<()> = Mutex::new(());

/// What the file says, or an empty total if it is missing or not ours.
pub fn read_from(path: &Path) -> Stats {
    let Ok(text) = std::fs::read_to_string(path) else { return Stats::default() };
    let Ok(Value::Object(raw)) = serde_json::from_str::<Value>(&text) else { return Stats::default() };
    let total = match raw.get("freedBytes").and_then(Value::as_f64) {
        Some(t) if t.is_finite() && t >= 0.0 => t.floor() as u64,
        _ => return Stats::default(),
    };
    let since = raw.get("since").and_then(Value::as_f64).filter(|s| s.is_finite() && *s > 0.0).map(|s| s as u64);
    Stats { freed_bytes: total.min(MAX_SAFE), since }
}

pub fn read() -> Stats {
    read_from(&stats_file())
}

fn write(path: &Path, next: Stats, now: u64) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut map = Map::new();
    map.insert("version".into(), Value::from(1));
    map.insert("freedBytes".into(), Value::from(next.freed_bytes));
    map.insert("since".into(), next.since.map_or(Value::Null, Value::from));
    map.insert("updatedAt".into(), Value::from(now));
    // Beside the real file, then renamed over it: a reader, or a crash
    // mid-write, sees the old total or the new one, never half of one.
    let tmp = path.with_file_name(format!(
        "{}.{}.tmp",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("stats.json"),
        std::process::id()
    ));
    let result = std::fs::write(&tmp, Value::Object(map).to_string()).and_then(|()| std::fs::rename(&tmp, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// Adds `bytes` to the total in `path`. Nothing at all for 0. Never fails:
/// answers the total as it now stands, or as it stood if the write failed.
pub fn record_freed_in(path: &Path, bytes: u64, now: u64) -> Stats {
    let _guard = WRITES.lock().unwrap_or_else(|e| e.into_inner());
    let current = read_from(path);
    if bytes == 0 {
        return current;
    }
    let next = Stats {
        freed_bytes: current.freed_bytes.saturating_add(bytes).min(MAX_SAFE),
        since: current.since.or(Some(now)),
    };
    match write(path, next, now) {
        Ok(()) => next,
        Err(_) => current,
    }
}

/// `recordFreed`: into the app's own `stats.json`, now.
pub fn record_freed(bytes: u64) -> Stats {
    let now =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    record_freed_in(&stats_file(), bytes, now)
}
