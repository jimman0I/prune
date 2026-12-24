//! What the Disk Map and Duplicates screens remember between launches (3.x
//! `scanMode.js`, `fastScanDuration.js`, `growthSummary.js`,
//! `duplicatesRecentFolders.js`): 4.0's own file, since 3.x kept these in the
//! window's browser storage.
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::saved::Source;

const MAX_RECENT: usize = 5;
const MIN_MS: u64 = 1_000;
const MAX_MS: u64 = 10 * 60_000;

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Memory {
    /// How the person last chose to scan a drive.
    pub scan_mode: Option<Source>,
    /// How long the last fast scan took.
    pub fast_scan_ms: Option<u64>,
    pub growth_collapsed: bool,
    /// Folders last searched for duplicates, newest first.
    pub duplicate_folders: Vec<String>,
}

impl Memory {
    /// Damage reads as nothing remembered.
    pub fn load(path: &Path) -> Memory {
        std::fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        std::fs::write(&tmp, serde_json::to_vec(self)?).and_then(|()| std::fs::rename(&tmp, path)).inspect_err(|_| {
            let _ = std::fs::remove_file(&tmp);
        })
    }

    pub fn remember_fast_scan(&mut self, ms: u64) {
        self.fast_scan_ms = (ms > 0).then(|| ms.clamp(MIN_MS, MAX_MS));
    }

    pub fn remember_folder(&mut self, folder: &str) {
        let folder = folder.trim();
        if folder.is_empty() {
            return;
        }
        self.duplicate_folders.retain(|f| f.to_lowercase() != folder.to_lowercase());
        self.duplicate_folders.insert(0, folder.to_owned());
        self.duplicate_folders.truncate(MAX_RECENT);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Estimate {
    /// No earlier scan to go by.
    None,
    /// About this many seconds.
    Left(u64),
    /// Longer than the last one took.
    Overrun,
}

pub fn estimate(expected_ms: Option<u64>, elapsed_ms: u64) -> Estimate {
    match expected_ms.filter(|ms| *ms > 0).map(|ms| ms.clamp(MIN_MS, MAX_MS)) {
        None => Estimate::None,
        Some(expected) if elapsed_ms >= expected => Estimate::Overrun,
        Some(expected) => Estimate::Left((expected - elapsed_ms).div_ceil(1000)),
    }
}
