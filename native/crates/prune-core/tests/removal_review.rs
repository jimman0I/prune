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

// ------------------------------------------------ quarantine, interrupted runs

mod quarantine {
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    use prune_core::removal::quarantine::{QuarantineOptions, Store};

    struct Dir(PathBuf);
    impl Drop for Dir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    fn dir(tag: &str) -> Dir {
        static N: AtomicU64 = AtomicU64::new(0);
        let p = std::env::temp_dir().join(format!(
            "PruneTest-rev-{tag}-{}-{}",
            std::process::id(),
            N.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&p);
        fs::create_dir_all(&p).unwrap();
        Dir(p)
    }

    /// Nothing may move into a quarantine that cannot record it: a move with
    /// no manifest is a file nothing can find again.
    #[test]
    fn moves_nothing_when_the_manifest_cannot_be_written() {
        let d = dir("nowrite");
        // The quarantine "folder" is a file, so no batch folder can exist.
        let root = d.0.join("not-a-folder");
        fs::write(&root, b"x").unwrap();
        let file = d.0.join("keep.txt");
        fs::write(&file, b"precious").unwrap();
        let store = Store { root, stats: d.0.join("stats.json") };
        let m = store.quarantine_and_delete("Thing", &[file.display().to_string()], &[], &QuarantineOptions::default());
        assert!(file.exists(), "the file was not touched");
        assert!(m.files.is_empty());
        assert_eq!(m.failed_files.len(), 1);
        assert!(m.failed_files[0].reason.contains("quarantine"), "{:?}", m.failed_files);
    }

    /// An item inside an earlier-moved folder: put back out of order it has
    /// no folder to go into and Undo can never succeed.
    #[test]
    fn restores_a_folder_and_what_was_taken_out_of_it_first() {
        let d = dir("nested");
        let outer = d.0.join("Game");
        fs::create_dir_all(outer.join("saves")).unwrap();
        fs::write(outer.join("saves").join("a.sav"), b"1").unwrap();
        fs::write(outer.join("game.exe"), b"2").unwrap();
        let store = Store { root: d.0.join("q"), stats: d.0.join("stats.json") };
        // The inner folder is listed first, so it is moved first.
        let m = store.quarantine_and_delete(
            "Game",
            &[outer.join("saves").display().to_string(), outer.display().to_string()],
            &[],
            &QuarantineOptions::default(),
        );
        assert_eq!(m.files.len(), 2, "{m:?}");
        assert!(!outer.exists());
        store.restore(std::path::Path::new(&m.batch_dir)).expect("Undo works");
        assert!(outer.join("game.exe").exists());
        assert!(outer.join("saves").join("a.sav").exists());
        assert!(!std::path::Path::new(&m.batch_dir).exists(), "the batch folder is gone after a restore");
    }

    #[test]
    fn leaves_no_temporary_manifest_behind_and_lists_the_batch() {
        let d = dir("tmp");
        let f = d.0.join("x.txt");
        fs::write(&f, b"x").unwrap();
        let store = Store { root: d.0.join("q"), stats: d.0.join("stats.json") };
        let m = store.quarantine_and_delete("X", &[f.display().to_string()], &[], &QuarantineOptions::default());
        let names: Vec<String> = fs::read_dir(&m.batch_dir)
            .unwrap()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect();
        assert!(names.contains(&"manifest.json".to_owned()), "{names:?}");
        assert!(!names.iter().any(|n| n.ends_with(".tmp")), "{names:?}");
        assert_eq!(store.list_batches().len(), 1);
    }
}

mod exclusions {
    use prune_core::leftovers::exclusions::without_excluded;
    use prune_core::leftovers::model::{Confidence, FileItem, Group, RegistryItem, ScanResult};

    fn file(path: &str) -> FileItem {
        FileItem { path: path.into(), size_bytes: 1, confidence: Some(Confidence::Likely), ..FileItem::default() }
    }
    fn key(path: &str) -> RegistryItem {
        RegistryItem { path: path.into(), confidence: Some(Confidence::Likely), ..RegistryItem::default() }
    }

    /// Excluding `D:\Keep\Saves` must also stop the scan offering `D:\Keep`:
    /// removing the parent takes the excluded folder with it.
    #[test]
    fn a_folder_that_holds_an_excluded_one_is_held_back_too() {
        let scan = ScanResult {
            files: Group::of(vec![
                file(r"D:\Keep"),
                file(r"D:\Keep\Cache"),
                file(r"D:\Keep\Saves"),
                file(r"D:\Keeper"),
                file(r"D:\Other"),
            ]),
            ..ScanResult::default()
        };
        let out = without_excluded(scan, &[r"D:\Keep\Saves".into()], &[]);
        let kept: Vec<&str> = out.files.items.iter().map(|i| i.path.as_str()).collect();
        assert_eq!(kept, [r"D:\Keep\Cache", r"D:\Keeper", r"D:\Other"]);
        assert_eq!(out.files.excluded, Some(2));
    }

    #[test]
    fn a_key_that_holds_an_excluded_one_is_held_back_too() {
        let scan = ScanResult {
            registry_keys: Group::of(vec![
                key(r"HKCU\Software\Vendor"),
                key(r"HKCU\Software\Vendor\Keep"),
                key(r"HKCU\Software\VendorTwo"),
            ]),
            ..ScanResult::default()
        };
        let out = without_excluded(scan, &[], &[r"HKCU\Software\Vendor\Keep".into()]);
        let kept: Vec<&str> = out.registry_keys.items.iter().map(|i| i.path.as_str()).collect();
        assert_eq!(kept, [r"HKCU\Software\VendorTwo"]);
    }
}
