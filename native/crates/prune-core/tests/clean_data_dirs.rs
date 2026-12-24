//! Where Deep Clean keeps what it writes, in 3.x's places, redirected by 3.x's
//! own variables. One test, because it changes the process environment and
//! test threads share it.
use std::path::PathBuf;

use prune_core::data_dirs::{
    deep_clean_ui_file, imported_cleaners_dir, scheduled_clean_counted_file, scheduled_clean_report_file, wipe_dir,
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

    set("UNREVO_SETTINGS_PATH", None);
    set("UNREVO_REPORT_PATH", None);
    let beside_settings = appdata.join("Prune");
    // `userRules.importedDir()` and `wipeFreeSpace.wipeDir()`: beside settings.json.
    assert_eq!(imported_cleaners_dir(), beside_settings.join("imported-cleaners"));
    assert_eq!(wipe_dir(), beside_settings.join("wipe"));
    // `scheduledCleanReport.reportPath()` and its marker.
    assert_eq!(scheduled_clean_report_file(), beside_settings.join("scheduled-clean-report.json"));
    assert_eq!(scheduled_clean_counted_file(), beside_settings.join("scheduled-clean-counted.json"));
    // 4.0's own file (a deliberate difference from 3.x's browser storage).
    assert_eq!(deep_clean_ui_file(), local.join("Prune").join("deep-clean-ui.json"));

    set("UNREVO_SETTINGS_PATH", Some(r"C:\scratch\s\settings.json"));
    assert_eq!(imported_cleaners_dir(), PathBuf::from(r"C:\scratch\s\imported-cleaners"));
    assert_eq!(wipe_dir(), PathBuf::from(r"C:\scratch\s\wipe"));
    // 3.x's browser storage moved with the profile: a moved one never reads or
    // writes the real one's remembered scan.
    assert_eq!(deep_clean_ui_file(), PathBuf::from(r"C:\scratch\s\deep-clean-ui.json"));
    assert_eq!(scheduled_clean_report_file(), PathBuf::from(r"C:\scratch\s\scheduled-clean-report.json"));
    assert_eq!(scheduled_clean_counted_file(), PathBuf::from(r"C:\scratch\s\scheduled-clean-counted.json"));

    // The report has its own variable, and the marker follows the report.
    set("UNREVO_REPORT_PATH", Some(r"C:\scratch\r\report.json"));
    assert_eq!(scheduled_clean_report_file(), PathBuf::from(r"C:\scratch\r\report.json"));
    assert_eq!(scheduled_clean_counted_file(), PathBuf::from(r"C:\scratch\r\scheduled-clean-counted.json"));

    // An empty variable is unset, as 3.x's `||` treats it.
    set("UNREVO_REPORT_PATH", Some(""));
    assert_eq!(scheduled_clean_report_file(), PathBuf::from(r"C:\scratch\s\scheduled-clean-report.json"));

    set("UNREVO_SETTINGS_PATH", None);
    set("UNREVO_REPORT_PATH", None);
}
