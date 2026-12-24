//! Quarantine for edits (3.x `quarantineFileEdit`): the original is saved in a
//! batch first, then the file is changed in place, so Undo puts the original
//! back over the edit. The batch is the same shape every other Quarantine batch
//! is, so listing, restoring and deleting need nothing new, and 3.2 can restore
//! it.

use std::os::windows::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

use prune_core::removal::quarantine::{Edit, Store};
use serde_json::Value;

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("PruneTest-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
    fn path(&self) -> &Path {
        &self.0
    }
    fn store(&self) -> Store {
        Store { root: self.0.join("quarantine"), stats: self.0.join("stats.json") }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write(path: &Path, bytes: &[u8]) {
    std::fs::write(path, bytes).unwrap();
}

#[test]
fn preserves_the_original_file_bytes_in_the_batch_and_writes_the_new_content_to_the_original_path() {
    let s = Scratch::new("edit1");
    let store = s.store();
    let file = s.path().join("prefs.json");
    write(&file, br#"{"a":1,"b":2}"#);

    let manifest =
        store.quarantine_file_edit("Test", &file, Edit::NewContent(br#"{"a":1}"#.to_vec())).expect("the edit works");

    // The original path now holds the new content.
    assert_eq!(std::fs::read_to_string(&file).unwrap(), r#"{"a":1}"#);
    // The manifest's one file entry points at a real copy of the original bytes.
    assert_eq!(manifest.files.len(), 1);
    assert_eq!(manifest.files[0].original_path, file.display().to_string());
    assert_eq!(std::fs::read_to_string(&manifest.files[0].quarantined_path).unwrap(), r#"{"a":1,"b":2}"#);
    assert_eq!(manifest.total_size_bytes, Some(13));
}

#[test]
fn restore_puts_the_original_content_back_overwriting_the_edited_file() {
    let s = Scratch::new("edit2");
    let store = s.store();
    let file = s.path().join("prefs.json");
    write(&file, br#"{"a":1,"b":2}"#);
    let manifest = store.quarantine_file_edit("Test", &file, Edit::NewContent(br#"{"a":1}"#.to_vec())).unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), r#"{"a":1}"#, "the edit landed");

    store.restore(Path::new(&manifest.batch_dir)).expect("restores");

    assert_eq!(std::fs::read_to_string(&file).unwrap(), r#"{"a":1,"b":2}"#);
}

#[test]
fn a_batch_made_this_way_appears_in_the_list_unchanged_code_path() {
    let s = Scratch::new("edit3");
    let store = s.store();
    let file = s.path().join("prefs.json");
    write(&file, br#"{"a":1}"#);
    let manifest = store.quarantine_file_edit("Test", &file, Edit::NewContent(b"{}".to_vec())).unwrap();
    assert!(store.list_batches().iter().any(|b| b.batch_dir == manifest.batch_dir));
}

#[test]
fn a_nonexistent_file_is_a_clear_error_not_an_orphaned_batch_directory() {
    let s = Scratch::new("edit4");
    let store = s.store();
    let file = s.path().join("does-not-exist.json");
    let err = store.quarantine_file_edit("Test", &file, Edit::NewContent(b"{}".to_vec())).unwrap_err();
    assert!(err.to_string().contains("does not exist"), "{err}");
    // The check runs before any batch folder is made.
    assert!(store.list_batches().is_empty());
    assert!(!store.root.exists() || std::fs::read_dir(&store.root).unwrap().next().is_none());
}

// ----------------------------------------------------------- with a callback

#[test]
fn backs_up_the_original_then_hands_the_real_path_to_the_callback_to_mutate_however_it_wants() {
    let s = Scratch::new("run1");
    let store = s.store();
    let file = s.path().join("data.bin");
    write(&file, &[1, 2, 3, 4]);
    let mut edit = |real: &Path| std::fs::write(real, [0xff]);
    let manifest = store.quarantine_file_edit("Test", &file, Edit::Run(&mut edit)).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), [0xff]);
    assert_eq!(manifest.files.len(), 1);
    assert_eq!(std::fs::read(&manifest.files[0].quarantined_path).unwrap(), [1, 2, 3, 4]);
}

#[test]
fn restore_recovers_the_pre_edit_original_after_a_callback_mutation() {
    let s = Scratch::new("run2");
    let store = s.store();
    let file = s.path().join("data.bin");
    write(&file, &[0xaa, 0xbb]);
    let mut edit = |real: &Path| std::fs::write(real, [0x00]);
    let manifest = store.quarantine_file_edit("Test", &file, Edit::Run(&mut edit)).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), [0x00]);
    store.restore(Path::new(&manifest.batch_dir)).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), [0xaa, 0xbb]);
}

#[test]
fn still_leaves_a_recoverable_batch_when_the_callback_fails_mid_mutation_and_reports_the_failure() {
    let s = Scratch::new("run3");
    let store = s.store();
    let file = s.path().join("data.bin");
    write(&file, &[0xde, 0xad, 0xbe, 0xef]);
    let mut edit = |real: &Path| {
        // The tool leaves the real file mutated, then errors out.
        std::fs::write(real, [0x00])?;
        Err(std::io::Error::other("the database tool exited with code 1"))
    };
    let err = store.quarantine_file_edit("Test", &file, Edit::Run(&mut edit)).unwrap_err();
    assert!(err.to_string().contains("exited with code 1"), "{err}");

    // The caller was told, but the batch is not invisible because of that.
    let batches = store.list_batches();
    assert_eq!(batches.len(), 1);
    store.restore(Path::new(&batches[0].batch_dir)).unwrap();
    assert_eq!(std::fs::read(&file).unwrap(), [0xde, 0xad, 0xbe, 0xef]);
}

// -------------------------------------------------- what 4.0 adds to the tests

#[test]
fn a_failed_new_content_write_leaves_the_original_intact_and_a_restorable_batch() {
    // The swap is a same-folder temp file renamed over the original, so a write that
    // fails part-way cannot leave the original truncated. Here the temp name is
    // taken by a folder, so the write fails.
    let s = Scratch::new("atomic");
    let store = s.store();
    let file = s.path().join("prefs.json");
    write(&file, br#"{"keep":"me"}"#);
    std::fs::create_dir(s.path().join("prefs.json.prune-tmp")).unwrap();

    let err = store.quarantine_file_edit("Test", &file, Edit::NewContent(b"{}".to_vec()));
    assert!(err.is_err());
    assert_eq!(std::fs::read_to_string(&file).unwrap(), r#"{"keep":"me"}"#, "never empty, never half-written");
    let batches = store.list_batches();
    assert_eq!(batches.len(), 1, "and the copy is a real, listable batch");
    assert_eq!(std::fs::read_to_string(&batches[0].files[0].quarantined_path).unwrap(), r#"{"keep":"me"}"#);
}

#[test]
fn a_file_that_cannot_be_read_leaves_no_orphan_batch() {
    // Another program has it open with no sharing, so even copying it fails.
    let s = Scratch::new("locked");
    let store = s.store();
    let file = s.path().join("busy.db");
    write(&file, b"data");
    let _held = std::fs::OpenOptions::new().read(true).write(true).share_mode(0).open(&file).unwrap();

    let err = store.quarantine_file_edit("Test", &file, Edit::NewContent(b"x".to_vec()));
    assert!(err.is_err());
    assert!(store.list_batches().is_empty());
    let leftover = std::fs::read_dir(&store.root).map(|d| d.count()).unwrap_or(0);
    assert_eq!(leftover, 0, "the empty batch folder is removed");
}

#[test]
fn manifest_json_matches_3x_shape_for_an_edit() {
    let s = Scratch::new("shape");
    let store = s.store();
    let file = s.path().join("prefs.json");
    write(&file, b"{}");
    let manifest = store.quarantine_file_edit("Deep Clean: Test", &file, Edit::NewContent(b"{ }".to_vec())).unwrap();

    let text = std::fs::read_to_string(Path::new(&manifest.batch_dir).join("manifest.json")).unwrap();
    let json: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(json["programName"], "Deep Clean: Test");
    assert!(json["createdAt"].as_u64().is_some());
    assert_eq!(json["batchDir"], manifest.batch_dir);
    assert_eq!(json["files"][0]["originalPath"], file.display().to_string());
    assert!(json["files"][0]["quarantinedPath"].as_str().unwrap().contains("file-0-prefs.json"));
    assert_eq!(json["files"][0]["sizeBytes"], 2);
    for empty in ["failedFiles", "scheduledForReboot", "registryKeys", "failedRegistryKeys", "regFiles"] {
        assert_eq!(json[empty], serde_json::json!([]), "{empty}");
    }
    assert_eq!(json["totalSizeBytes"], 2);
    // The batch folder is `<ms>-<program>` as every batch is.
    let name = Path::new(&manifest.batch_dir).file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.ends_with("-Deep_Clean_Test"), "{name}");
}

#[test]
fn two_edits_by_one_rule_in_the_same_moment_never_share_a_batch() {
    // The same rule edits a browser's file for every profile in a loop, quickly
    // enough to land in one millisecond. Sharing a folder would make the second
    // backup overwrite the first, losing an original.
    let s = Scratch::new("unique");
    let store = s.store();
    let a = s.path().join("a.db");
    let b = s.path().join("b.db");
    write(&a, b"original A");
    write(&b, b"original B");
    let mut manifests = Vec::new();
    for file in [&a, &b, &a, &b] {
        manifests
            .push(store.quarantine_file_edit("Deep Clean: Cookies", file, Edit::NewContent(b"x".to_vec())).unwrap());
    }
    let dirs: std::collections::HashSet<&str> = manifests.iter().map(|m| m.batch_dir.as_str()).collect();
    assert_eq!(dirs.len(), 4, "four edits, four batches");
    // The first backups still hold the first originals.
    assert_eq!(std::fs::read(&manifests[0].files[0].quarantined_path).unwrap(), b"original A");
    assert_eq!(std::fs::read(&manifests[1].files[0].quarantined_path).unwrap(), b"original B");
}

#[test]
fn a_new_batch_folder_is_never_one_that_already_exists() {
    let s = Scratch::new("unique2");
    let store = s.store();
    let (first_ms, first) = store.new_batch_dir(1_700_000_000_000, "Some App");
    let (second_ms, second) = store.new_batch_dir(1_700_000_000_000, "Some App");
    assert_ne!(first, second);
    assert_eq!(first_ms, 1_700_000_000_000);
    assert!(second_ms > first_ms, "the date moves on rather than the name gaining a suffix");
    assert!(first.is_dir() && second.is_dir());
    assert!(first.file_name().unwrap().to_string_lossy().starts_with("1700000000000-Some_App"));
}
