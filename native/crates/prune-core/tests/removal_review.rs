//! Found by the Phase 2b whole-branch review (see native/perf/phase2b-review.md).

use prune_core::removal::quarantine::Manifest;
use prune_core::removal::regexe::split_hive;

/// The manifest 3.x's Disk Map and Duplicates screens write
/// (`services/quarantinePath.js`): the size was never measured, so both sizes
/// are `null`. Unreadable, it hid the batch and made its Undo impossible.
#[test]
fn reads_a_manifest_3x_wrote_with_unmeasured_sizes() {
    let text = r#"{
      "programName": "Old Game", "createdAt": 1700000000000,
      "batchDir": "C:\\Users\\u\\AppData\\Roaming\\Prune\\quarantine\\1700000000000-diskmap-Old Game",
      "source": "diskMap", "isDirectory": true,
      "files": [{ "originalPath": "D:\\Games\\Old Game",
                  "quarantinedPath": "C:\\q\\file-0-Old Game",
                  "sizeBytes": null, "sizeReported": false }],
      "registryKeys": [], "regFiles": [], "totalSizeBytes": null }"#;
    let m: Manifest = serde_json::from_str(text).expect("a 3.x Disk Map manifest reads");
    assert_eq!(m.files.len(), 1);
    assert_eq!(m.files[0].size_bytes, 0);
    assert_eq!(m.files[0].original_path, r"D:\Games\Old Game");
    assert_eq!(m.total_size_bytes, None);
}

#[test]
fn a_measured_size_still_reads_as_it_was() {
    let m: Manifest = serde_json::from_str(
        r#"{"files":[{"originalPath":"a","quarantinedPath":"b","sizeBytes":42}],"totalSizeBytes":42}"#,
    )
    .unwrap();
    assert_eq!(m.files[0].size_bytes, 42);
}

/// The delete used `canonical_key_path`, which upper-cases and turns `/` into
/// `\`: it removed a different key from the one it had just exported.
#[test]
fn the_key_to_delete_is_the_key_that_was_exported() {
    assert_eq!(split_hive(r"HKCU\Software\Acme\a/b"), Some(("HKCU", r"Software\Acme\a/b".to_owned())));
    // Letters keep their case; Unicode upper-casing (ß to SS) cannot reach a sibling.
    assert_eq!(split_hive(r"HKLM\SOFTWARE\Straße"), Some(("HKLM", r"SOFTWARE\Straße".to_owned())));
    // Only the hive's own spelling is normalised.
    assert_eq!(split_hive(r"HKCU:\Software\X"), Some(("HKCU", r"Software\X".to_owned())));
    assert_eq!(split_hive(r"hkey_local_machine\Software\X"), Some(("HKLM", r"Software\X".to_owned())));
    assert_eq!(split_hive(r"HKEY_USERS\S-1-5-21\Software"), Some(("HKU", r"S-1-5-21\Software".to_owned())));
}

#[test]
fn a_bare_hive_or_an_unknown_one_is_refused() {
    for key in ["HKCU", r"HKCU\", "HKLM:", r"HKCR\Software", r"HKCC\X", r"C:\Windows", "", r"\Software\X"] {
        assert_eq!(split_hive(key), None, "{key:?}");
    }
}
