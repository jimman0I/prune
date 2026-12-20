//! Where Phase 2b keeps what it writes, in 3.x's packaged locations.
//!
//! 3.x's Electron shell pointed its backend at `app.getPath('userData')`
//! (`%APPDATA%\Prune`) for the quarantine and settings; the registry and
//! task backups sit beside the quarantine folder; the uninstall history
//! stayed at the backend's own default under `%LOCALAPPDATA%`. Each is read
//! at call time, so tests redirect them with 3.x's own variables. An empty
//! variable counts as unset, as 3.x's `||` does.
use std::path::{Path, PathBuf};

use crate::settings::settings_path;

fn var(name: &str) -> Option<PathBuf> {
    std::env::var_os(name).filter(|v| !v.is_empty()).map(PathBuf::from)
}

fn known(name: &str) -> PathBuf {
    var(name).unwrap_or_default()
}

/// `%APPDATA%\Prune`.
pub fn app_data() -> PathBuf {
    known("APPDATA").join("Prune")
}

/// `UNREVO_QUARANTINE_ROOT`, else `%APPDATA%\Prune\quarantine`.
pub fn quarantine_root() -> PathBuf {
    var("UNREVO_QUARANTINE_ROOT").unwrap_or_else(|| app_data().join("quarantine"))
}

fn beside_quarantine(name: &str) -> PathBuf {
    let root = quarantine_root();
    root.parent().unwrap_or(Path::new("")).join(name)
}

/// Before-uninstall registry exports (`preUninstall.registryBackupRoot`).
pub fn registry_backup_root() -> PathBuf {
    beside_quarantine("registry-backups")
}

/// Exported task definitions (`scheduledTaskRemoval.taskBackupRoot`).
pub fn task_backup_root() -> PathBuf {
    beside_quarantine("task-backups")
}

/// What the install monitor recorded, one JSON file per install, beside the
/// quarantine so an upgrade never touches it (`installTraceRoot`).
pub fn install_trace_root() -> PathBuf {
    beside_quarantine("install-traces")
}

/// `UNREVO_HISTORY_FILE`, else `%LOCALAPPDATA%\Prune\uninstall-history.jsonl`.
pub fn history_file() -> PathBuf {
    var("UNREVO_HISTORY_FILE").unwrap_or_else(|| known("LOCALAPPDATA").join("Prune").join("uninstall-history.jsonl"))
}

/// `UNREVO_STATS_PATH`, else `stats.json` beside `settings.json`
/// (`stats.statsPath`).
pub fn stats_file() -> PathBuf {
    if let Some(p) = var("UNREVO_STATS_PATH") {
        return p;
    }
    let settings = settings_path();
    settings.parent().unwrap_or(Path::new("")).join("stats.json")
}
