//! `folder-sizes.json`, the measured install-folder sizes 3.x keeps beside
//! `settings.json` (`services/folderSizeStore.js`). Same file, same shape:
//! `{"version":1,"entries":{"<folder>":{"bytes":n,"at":ms,"ex":"<exclusions>"}}}`,
//! so a profile moves between 3.2 and 4.0 without either re-measuring.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::{Map, Value, json};

use super::paths::norm_path;

/// A measured size counts as fresh for a day. Past that it is still shown
/// and measured again once the app has settled; past thirty days it is too
/// old to show and the folder is measured on the spot.
pub const FRESH_MS: u64 = 24 * 60 * 60 * 1000;
pub const USABLE_MS: u64 = 30 * FRESH_MS;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Remembered {
    pub bytes: u64,
    /// `false`: usable but due to be measured again.
    pub fresh: bool,
}

#[derive(Debug, Clone)]
struct Entry {
    bytes: u64,
    at: u64,
    ex: String,
}

pub struct FolderSizeStore {
    path: Option<PathBuf>,
    entries: Vec<(String, Entry)>,
    dirty: bool,
    now: fn() -> u64,
}

fn system_now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// A folder as it is written into the "what was left out" part of an entry.
pub fn exclusion_key(folder: &str) -> String {
    norm_path(folder)
}

/// The file beside settings.json (3.x: only when the app knows where that is).
pub fn default_path(settings_path: &Path) -> PathBuf {
    settings_path.parent().map_or_else(|| PathBuf::from("folder-sizes.json"), |d| d.join("folder-sizes.json"))
}

impl FolderSizeStore {
    /// Reads the file. A missing, unreadable or corrupt file is an empty
    /// store: the folders are simply measured again.
    pub fn load(path: Option<PathBuf>) -> Self {
        Self::load_with_clock(path, system_now)
    }

    pub fn load_with_clock(path: Option<PathBuf>, now: fn() -> u64) -> Self {
        let mut entries = Vec::new();
        let parsed =
            path.as_ref().and_then(|p| std::fs::read(p).ok()).and_then(|b| serde_json::from_slice::<Value>(&b).ok());
        if let Some(map) = parsed.as_ref().filter(|v| v["version"] == 1).and_then(|v| v["entries"].as_object()) {
            for (key, value) in map {
                let (bytes, at, ex) = (value["bytes"].as_f64(), value["at"].as_f64(), value["ex"].as_str());
                if let (Some(bytes), Some(at), Some(ex)) = (bytes, at, ex) {
                    entries.push((key.clone(), Entry { bytes: bytes as u64, at: at as u64, ex: ex.to_owned() }));
                }
            }
        }
        FolderSizeStore { path, entries, dirty: false, now }
    }

    /// A kept size, or `None` when there is none, it is too old, or it was
    /// measured with a different set of exclusions.
    pub fn lookup(&self, folder: &str, exclusions: &str) -> Option<Remembered> {
        let key = norm_path(folder);
        let entry = &self.entries.iter().find(|(k, _)| *k == key)?.1;
        if entry.ex != exclusions {
            return None;
        }
        let age = (self.now)().checked_sub(entry.at)?;
        (age < USABLE_MS).then_some(Remembered { bytes: entry.bytes, fresh: age < FRESH_MS })
    }

    /// A zero is not worth remembering (the folder is gone or empty).
    pub fn set(&mut self, folder: &str, exclusions: &str, bytes: u64) {
        if self.path.is_none() || bytes == 0 {
            return;
        }
        let key = norm_path(folder);
        let entry = Entry { bytes, at: (self.now)(), ex: exclusions.to_owned() };
        match self.entries.iter_mut().find(|(k, _)| *k == key) {
            Some(slot) => slot.1 = entry,
            None => self.entries.push((key, entry)),
        }
        self.dirty = true;
    }

    /// Saves atomically: written beside the target, then renamed. Entries too
    /// old to ever be shown are not carried forward. Best effort, like 3.x.
    pub fn save(&mut self) {
        let Some(path) = self.path.clone().filter(|_| self.dirty) else { return };
        self.dirty = false;
        let now = (self.now)();
        let mut live = Map::new();
        for (key, e) in &self.entries {
            if now.saturating_sub(e.at) < USABLE_MS {
                live.insert(key.clone(), json!({ "bytes": e.bytes, "at": e.at, "ex": e.ex }));
            }
        }
        // A temp name of its own per save: 3.x's `.{pid}.tmp` is shared by two
        // saves in one process (two loads overlapping), which then write into
        // the same file and can rename a half-written one into place.
        static SAVES: AtomicU64 = AtomicU64::new(0);
        let mut tmp = path.as_os_str().to_owned();
        tmp.push(format!(".{}.{}.tmp", std::process::id(), SAVES.fetch_add(1, Ordering::Relaxed)));
        let tmp = PathBuf::from(tmp);
        let write = || -> std::io::Result<()> {
            if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
                std::fs::create_dir_all(dir)?;
            }
            std::fs::write(&tmp, json!({ "version": 1, "entries": live }).to_string())?;
            std::fs::rename(&tmp, &path)
        };
        if write().is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
    }
}
