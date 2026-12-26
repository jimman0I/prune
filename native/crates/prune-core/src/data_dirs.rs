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

/// What the Organizer moved, so it can be put back.
pub fn organizer_journal_file() -> PathBuf {
    app_data().join("organizer-journal.json")
}

/// Storage watch's days.
pub fn storage_watch_file() -> PathBuf {
    app_data().join("storage-watch.json")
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

fn beside_settings(name: &str) -> PathBuf {
    let settings = settings_path();
    settings.parent().unwrap_or(Path::new("")).join(name)
}

/// The cleaner files the person imported, one JSON file each, beside
/// `settings.json` so an upgrade never touches them (`userRules.importedDir`).
pub fn imported_cleaners_dir() -> PathBuf {
    beside_settings("imported-cleaners")
}

/// The services Prune itself set to start manually, so they stay on the
/// Startup list to be switched back on (`startupSystemToggle.servicesOffPath`).
pub fn startup_services_off_file() -> PathBuf {
    beside_settings("startup-services-off.json")
}

/// Where the free-space wipe's filler lives on the profile's own drive, beside
/// `settings.json` (`wipeFreeSpace.wipeDir`), so nothing is created at the root
/// of C:.
pub fn wipe_dir() -> PathBuf {
    beside_settings("wipe")
}

/// Held open while a free-space wipe runs, so a second one (this process or
/// another) is refused and the start-up sweep leaves its filler alone.
pub fn wipe_lock_file() -> PathBuf {
    beside_settings("wipe.lock")
}

/// `UNREVO_REPORT_PATH`, else `scheduled-clean-report.json` beside
/// `settings.json`: what an unattended clean leaves for the app to read
/// (`scheduledCleanReport.reportPath`).
pub fn scheduled_clean_report_file() -> PathBuf {
    var("UNREVO_REPORT_PATH").unwrap_or_else(|| beside_settings("scheduled-clean-report.json"))
}

/// The marker the app writes once it has counted a report's freed bytes, beside
/// the report (`scheduledCleanReport.countedPath`).
pub fn scheduled_clean_counted_file() -> PathBuf {
    let report = scheduled_clean_report_file();
    report.parent().unwrap_or(Path::new("")).join("scheduled-clean-counted.json")
}

/// Saved Disk Map scans (`savedScans.scansDir`).
pub fn scans_dir() -> PathBuf {
    var("UNREVO_SCANS_DIR").unwrap_or_else(|| beside_settings("disk-scans"))
}

/// What the Disk Map and Duplicates screens remember, kept as
/// [`deep_clean_ui_file`] is.
pub fn disk_ui_file() -> PathBuf {
    if var("UNREVO_SETTINGS_PATH").is_some() {
        return beside_settings("disk-ui.json");
    }
    known("LOCALAPPDATA").join("Prune").join("disk-ui.json")
}

/// Deep Clean's remembered scan and which categories were open:
/// `%LOCALAPPDATA%\Prune\deep-clean-ui.json`. 3.x kept both in the window's
/// browser storage, which 4.0 has none of, so this is 4.0's own file. That
/// storage belonged to the profile, so one moved by `UNREVO_SETTINGS_PATH`
/// keeps its own, beside its settings.
pub fn deep_clean_ui_file() -> PathBuf {
    if var("UNREVO_SETTINGS_PATH").is_some() {
        return beside_settings("deep-clean-ui.json");
    }
    known("LOCALAPPDATA").join("Prune").join("deep-clean-ui.json")
}
