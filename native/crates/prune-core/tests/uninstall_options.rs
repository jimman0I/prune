//! The settings an uninstall reads, each normalised the way 3.x reads it
//! (`services/settings.js`, `leftoverModes.normalizeScanMode`,
//! `lib/leftoverDestination.js`, `quarantineRetention.retentionDaysFrom`,
//! `quarantineSizeCap.maxBytesFrom`, `lib/shredFile.normalizePasses`).
use prune_core::leftovers::model::ScanMode;
use prune_core::removal::model::Destination;
use prune_core::settings::Settings;
use prune_core::uninstall::options::{UninstallOptions, from_settings};
use serde_json::{Value, json};

fn with(pairs: &[(&str, Value)]) -> UninstallOptions {
    let mut s = Settings::default();
    for (k, v) in pairs {
        s.set_rest(k, v.clone());
    }
    from_settings(&s)
}

#[test]
fn defaults_are_3x_defaults() {
    let o = from_settings(&Settings::default());
    assert_eq!(o.scan_mode, ScanMode::Moderate);
    assert_eq!(o.destination, Destination::Quarantine);
    assert!(!o.preselect);
    assert!(o.scan_after);
    // The one deliberate difference: 4.0 makes a restore point unless told not to.
    assert!(o.restore_point_before_uninstall);
    assert!(!o.registry_backup_before_uninstall);
    assert!(!o.answer_wizards);
    assert!(o.restore_point_before_removal);
    assert!(!o.delete_locked_on_restart);
    assert_eq!(o.overwrite_passes, 0);
    assert!(o.exclude_folders.is_empty());
    assert!(o.exclude_registry_keys.is_empty());
    assert_eq!(o.retention_days, None);
    assert_eq!(o.max_bytes, None);
}

#[test]
fn scan_mode_unknown_is_moderate() {
    assert_eq!(with(&[("leftoverScanMode", json!("safe"))]).scan_mode, ScanMode::Safe);
    assert_eq!(with(&[("leftoverScanMode", json!("advanced"))]).scan_mode, ScanMode::Advanced);
    assert_eq!(with(&[("leftoverScanMode", json!("ADVANCED"))]).scan_mode, ScanMode::Moderate);
    assert_eq!(with(&[("leftoverScanMode", json!(2))]).scan_mode, ScanMode::Moderate);
}

#[test]
fn destination_never_falls_back_to_the_irreversible() {
    assert_eq!(with(&[("leftoverDestination", json!("recycle"))]).destination, Destination::Recycle);
    assert_eq!(with(&[("leftoverDestination", json!("permanent"))]).destination, Destination::Permanent);
    assert_eq!(with(&[("leftoverDestination", json!("PERMANENT"))]).destination, Destination::Quarantine);
    assert_eq!(with(&[("leftoverDestination", Value::Null)]).destination, Destination::Quarantine);
}

#[test]
fn switches_read_as_3x_reads_them() {
    // `=== true` switches: only a real true turns them on.
    assert!(with(&[("preselectLeftovers", json!(true))]).preselect);
    assert!(!with(&[("preselectLeftovers", json!("true"))]).preselect);
    assert!(with(&[("answerUninstallWizards", json!(true))]).answer_wizards);
    assert!(with(&[("registryBackupBeforeUninstall", json!(true))]).registry_backup_before_uninstall);
    assert!(with(&[("deleteLockedFilesOnRestart", json!(true))]).delete_locked_on_restart);
    // `!== false` switches: only a real false turns them off. The restore point
    // before an uninstall is one now; 3.x had it off until switched on.
    assert!(with(&[]).restore_point_before_uninstall);
    assert!(with(&[("restorePointEveryUninstall", json!("false"))]).restore_point_before_uninstall);
    assert!(!with(&[("restorePointEveryUninstall", json!(false))]).restore_point_before_uninstall);
    // 3.x's own key says false in every file it wrote, chosen or not.
    assert!(with(&[("restorePointBeforeUninstall", json!(false))]).restore_point_before_uninstall);
    assert!(!with(&[("scanLeftoversAfterUninstall", json!(false))]).scan_after);
    assert!(with(&[("scanLeftoversAfterUninstall", json!(0))]).scan_after);
    assert!(!with(&[("createRestorePoint", json!(false))]).restore_point_before_removal);
    assert!(with(&[("createRestorePoint", Value::Null)]).restore_point_before_removal);
}

#[test]
fn overwrite_passes_only_when_switched_on() {
    assert_eq!(with(&[("overwritePasses", json!(3))]).overwrite_passes, 0);
    assert_eq!(with(&[("overwriteBeforeDelete", json!(true)), ("overwritePasses", json!(3))]).overwrite_passes, 3);
    assert_eq!(with(&[("overwriteBeforeDelete", json!(true)), ("overwritePasses", json!("3"))]).overwrite_passes, 3);
    assert_eq!(with(&[("overwriteBeforeDelete", json!(true)), ("overwritePasses", json!(7))]).overwrite_passes, 1);
}

#[test]
fn exclusion_lists_keep_strings_only() {
    let o = with(&[
        ("excludeFolders", json!([r"C:\Keep", 5, null, r"D:\Also"])),
        ("excludeRegistryKeys", json!(r"HKCU\Software\NotAList")),
    ]);
    assert_eq!(o.exclude_folders, vec![r"C:\Keep".to_owned(), r"D:\Also".to_owned()]);
    assert!(o.exclude_registry_keys.is_empty());
}

#[test]
fn quarantine_limits_zero_and_junk_mean_off() {
    assert_eq!(with(&[("quarantineRetentionDays", json!(30))]).retention_days, Some(30.0));
    assert_eq!(with(&[("quarantineRetentionDays", json!("14"))]).retention_days, Some(14.0));
    assert_eq!(with(&[("quarantineRetentionDays", json!(0))]).retention_days, None);
    assert_eq!(with(&[("quarantineRetentionDays", json!(-3))]).retention_days, None);
    assert_eq!(with(&[("quarantineRetentionDays", json!("soon"))]).retention_days, None);
    assert_eq!(with(&[("quarantineMaxSizeGb", json!(5))]).max_bytes, Some(5 * 1024 * 1024 * 1024));
    assert_eq!(with(&[("quarantineMaxSizeGb", json!(0.5))]).max_bytes, Some(512 * 1024 * 1024));
    assert_eq!(with(&[("quarantineMaxSizeGb", json!(0))]).max_bytes, None);
}

#[test]
fn set_rest_keeps_order_and_saves() {
    let mut s = Settings::default();
    let before: Vec<String> = serde_json::to_value(&s).unwrap().as_object().unwrap().keys().cloned().collect();
    s.set_rest("leftoverScanMode", json!("advanced"));
    let after = serde_json::to_value(&s).unwrap();
    let keys: Vec<String> = after.as_object().unwrap().keys().cloned().collect();
    assert_eq!(keys, before);
    assert_eq!(after["leftoverScanMode"], json!("advanced"));
    s.set_rest("brandNewKey", json!(1));
    let keys: Vec<String> = serde_json::to_value(&s).unwrap().as_object().unwrap().keys().cloned().collect();
    assert_eq!(keys.last().map(String::as_str), Some("brandNewKey"));
}
