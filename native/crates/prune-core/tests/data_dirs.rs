//! Where 2b keeps what it writes: 3.x's packaged locations, redirected by
//! 3.x's own variables. One test, because it changes the process
//! environment and test threads share it.
use std::path::PathBuf;

use prune_core::data_dirs::{
    app_data, history_file, quarantine_root, registry_backup_root, stats_file, task_backup_root,
};

fn set(key: &str, value: Option<&str>) {
    // SAFETY: this test binary has one test, so nothing else reads the
    // environment while it changes.
    unsafe {
        match value {
            Some(v) => std::env::set_var(key, v),
            None => std::env::remove_var(key),
        }
    }
}

#[test]
fn locations_follow_3x() {
    let appdata = PathBuf::from(std::env::var_os("APPDATA").unwrap());
    let local = PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap());

    set("UNREVO_QUARANTINE_ROOT", None);
    set("UNREVO_HISTORY_FILE", None);
    set("UNREVO_SETTINGS_PATH", None);
    assert_eq!(app_data(), appdata.join("Prune"));
    assert_eq!(quarantine_root(), appdata.join("Prune").join("quarantine"));
    assert_eq!(registry_backup_root(), appdata.join("Prune").join("registry-backups"));
    assert_eq!(task_backup_root(), appdata.join("Prune").join("task-backups"));
    assert_eq!(history_file(), local.join("Prune").join("uninstall-history.jsonl"));
    assert_eq!(stats_file(), appdata.join("Prune").join("stats.json"));

    set("UNREVO_QUARANTINE_ROOT", Some(r"C:\scratch\q\quarantine"));
    set("UNREVO_HISTORY_FILE", Some(r"C:\scratch\h.jsonl"));
    set("UNREVO_SETTINGS_PATH", Some(r"C:\scratch\s\settings.json"));
    assert_eq!(quarantine_root(), PathBuf::from(r"C:\scratch\q\quarantine"));
    assert_eq!(registry_backup_root(), PathBuf::from(r"C:\scratch\q\registry-backups"));
    assert_eq!(task_backup_root(), PathBuf::from(r"C:\scratch\q\task-backups"));
    assert_eq!(history_file(), PathBuf::from(r"C:\scratch\h.jsonl"));
    assert_eq!(stats_file(), PathBuf::from(r"C:\scratch\s\stats.json"));

    // An empty variable is unset, as 3.x's `||` treats it.
    set("UNREVO_QUARANTINE_ROOT", Some(""));
    assert_eq!(quarantine_root(), appdata.join("Prune").join("quarantine"));
}
