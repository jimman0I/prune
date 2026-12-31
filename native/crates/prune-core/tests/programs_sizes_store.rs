//! The folder walker and `folder-sizes.json`, ported from 3.x's
//! installSize.test.js and folderSizeStore.test.js.

#![cfg(windows)]

#[path = "support/gone.rs"]
mod gone;

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use prune_core::programs::folder_sizes::{FRESH_MS, FolderSizeStore, USABLE_MS, exclusion_key};
use prune_core::programs::walk::{holds_executable, measure_directory, measure_folder};
use serde_json::json;

fn scratch(name: &str) -> PathBuf {
    static N: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "prune-walk-{}-{name}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    gone::when_over(&dir);
    dir
}

/// `cmd.exe` from System32, never found by bare name.
fn cmd() -> std::process::Command {
    std::process::Command::new(prune_core::system::system_program("cmd.exe").expect("System32"))
}

fn file(path: PathBuf, bytes: usize) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, vec![7u8; bytes]).unwrap();
}

#[test]
fn a_folder_is_the_sum_of_its_files_at_any_depth() {
    let root = scratch("sum");
    file(root.join("a.bin"), 100);
    file(root.join("sub/b.bin"), 250);
    file(root.join("sub/deeper/c.bin"), 50);
    assert_eq!(measure_folder(root.to_str().unwrap(), &[]), 400);
    assert_eq!(measure_folder(r"C:\definitely\not\here", &[]), 0);
}

#[test]
fn a_nested_programs_folder_is_left_out_of_the_outer_one() {
    // Ubisoft Connect with a game installed inside it.
    let root = scratch("nested");
    file(root.join("launcher.bin"), 10);
    file(root.join("games/r6/data.bin"), 1000);
    let game = root.join("games").join("r6");
    assert_eq!(measure_folder(root.to_str().unwrap(), &[game.to_string_lossy().replace('\\', "/")]), 10);
}

#[test]
fn junctions_are_not_followed() {
    let root = scratch("junction");
    let target = scratch("junction-target");
    file(target.join("big.bin"), 5000);
    file(root.join("own.bin"), 1);
    let status = cmd().args(["/C", "mklink", "/J"]).arg(root.join("link")).arg(&target).output().unwrap();
    assert!(status.status.success(), "mklink failed");
    assert_eq!(measure_folder(root.to_str().unwrap(), &[]), 1);
}

#[test]
fn a_bounded_measure_stops_at_its_entry_budget() {
    let root = scratch("budget");
    for i in 0..20 {
        file(root.join(format!("f{i}.bin")), 1);
    }
    assert_eq!(measure_directory(root.to_str().unwrap(), 1000, Duration::from_secs(5)), 20);
    // The budget is checked before each directory is entered: with it spent on
    // the first, the second is never opened.
    let two = scratch("budget2");
    file(two.join("a/x.bin"), 1);
    file(two.join("a/y.bin"), 1);
    file(two.join("b/z.bin"), 1);
    assert_eq!(measure_directory(two.to_str().unwrap(), 1000, Duration::from_secs(5)), 3);
    let cut = measure_directory(two.to_str().unwrap(), 1, Duration::from_secs(5));
    assert!(cut > 0 && cut < 3, "stopped part way, got {cut}");
}

#[test]
fn a_bounded_measure_of_a_file_is_its_size_and_of_a_link_is_nothing() {
    let root = scratch("root");
    file(root.join("one.bin"), 123);
    assert_eq!(measure_directory(root.join("one.bin").to_str().unwrap(), 1000, Duration::from_secs(5)), 123);
    let target = scratch("root-target");
    file(target.join("big.bin"), 5000);
    let link = root.join("link");
    let status = cmd().args(["/C", "mklink", "/J"]).arg(&link).arg(&target).output().unwrap();
    assert!(status.status.success(), "mklink failed");
    assert_eq!(measure_directory(link.to_str().unwrap(), 1000, Duration::from_secs(5)), 0);
    assert_eq!(measure_directory(r"C:\definitely\not\here", 1000, Duration::from_secs(5)), 0);
}

#[test]
fn a_folder_holds_an_executable_only_if_one_is_in_it() {
    let data = scratch("data");
    file(data.join("a.txt"), 1);
    file(data.join("deep/b.dat"), 1);
    assert!(!holds_executable(data.to_str().unwrap(), 4000));
    let app = scratch("app");
    file(app.join("bin/tool.EXE"), 1);
    assert!(holds_executable(app.to_str().unwrap(), 4000));
}

fn day() -> u64 {
    FRESH_MS
}

#[test]
fn reads_and_writes_the_shape_3x_uses() {
    let dir = scratch("store");
    let path = dir.join("folder-sizes.json");
    // Exactly what 3.x writes.
    fs::write(&path, json!({"version":1,"entries":{r"c:\program files\app":{"bytes":500,"at":0,"ex":""}}}).to_string())
        .unwrap();
    let mut store = FolderSizeStore::load_with_clock(Some(path.clone()), || 10 * FRESH_MS);
    // Written with another case and a forward slash: the same folder.
    let got = store.lookup("C:/Program Files/App/", "").unwrap();
    assert_eq!(got.bytes, 500);
    assert!(!got.fresh, "ten days old is usable but stale");
    // A different set of exclusions is a different number.
    assert!(store.lookup(r"C:\Program Files\App", "x").is_none());

    store.set(r"C:\Program Files\Other", &exclusion_key(r"C:\Program Files\Other\Sub\"), 900);
    store.save();
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert_eq!(saved["version"], 1);
    assert_eq!(saved["entries"][r"c:\program files\other"]["bytes"], 900);
    assert_eq!(saved["entries"][r"c:\program files\other"]["ex"], r"c:\program files\other\sub");
    assert_eq!(saved["entries"][r"c:\program files\app"]["bytes"], 500);
    assert!(fs::read_dir(&dir).unwrap().all(|e| !e.unwrap().file_name().to_string_lossy().ends_with(".tmp")));
}

#[test]
fn two_saves_at_once_leave_a_whole_file() {
    // Two loads overlapping in one process (Retry pressed mid-load) save the
    // same file from two threads. With one temp name per process they wrote
    // into each other's temp file and could rename a half-written one.
    let dir = scratch("concurrent");
    let path = dir.join("folder-sizes.json");
    let check = |saved: &serde_json::Value| {
        assert_eq!(saved["version"], 1);
        let entries = saved["entries"].as_object().unwrap();
        assert!(entries.values().all(|e| e["bytes"].is_u64() && e["at"].is_u64() && e["ex"].is_string()));
    };
    std::thread::scope(|scope| {
        for writer in 0..2 {
            let path = path.clone();
            scope.spawn(move || {
                let mut store = FolderSizeStore::load(Some(path));
                for round in 0..200 {
                    // Each save carries every earlier entry: long enough to be caught half-written.
                    store.set(&format!(r"C:\Writer{writer}\Program {round} with a long enough name"), "", round + 1);
                    store.save();
                }
            });
        }
        scope.spawn(|| {
            for _ in 0..400 {
                if let Ok(bytes) = fs::read(&path) {
                    check(&serde_json::from_slice(&bytes).expect("a whole file at every moment"));
                }
            }
        });
    });
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    check(&saved);
    assert!(saved["entries"].as_object().unwrap().len() >= 200, "one writer's last save is the file");
    let left: Vec<_> =
        fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).filter(|n| n != "folder-sizes.json").collect();
    assert!(left.is_empty(), "temp files left behind: {left:?}");
}

#[test]
fn old_entries_are_not_shown_or_carried_forward() {
    let dir = scratch("old");
    let path = dir.join("folder-sizes.json");
    fs::write(&path, json!({"version":1,"entries":{r"c:\old":{"bytes":5,"at":0,"ex":""}}}).to_string()).unwrap();
    let mut store = FolderSizeStore::load_with_clock(Some(path.clone()), || USABLE_MS + day());
    assert!(store.lookup(r"C:\Old", "").is_none());
    store.set(r"C:\New", "", 7);
    store.save();
    let saved: serde_json::Value = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
    assert!(saved["entries"].get(r"c:\old").is_none());
    assert_eq!(saved["entries"][r"c:\new"]["bytes"], 7);
}

#[test]
fn a_corrupt_or_foreign_file_is_an_empty_store_and_zero_is_not_remembered() {
    let dir = scratch("bad");
    let path = dir.join("folder-sizes.json");
    fs::write(&path, "{not json").unwrap();
    let mut store = FolderSizeStore::load(Some(path.clone()));
    assert!(store.lookup(r"C:\x\y\z", "").is_none());
    store.set(r"C:\x\y\z", "", 0);
    store.save();
    assert_eq!(fs::read_to_string(&path).unwrap(), "{not json", "nothing worth writing, nothing written");
    fs::write(&path, json!({"version":2,"entries":{r"c:\x":{"bytes":1,"at":0,"ex":""}}}).to_string()).unwrap();
    assert!(FolderSizeStore::load_with_clock(Some(path), || 1).lookup(r"C:\x", "").is_none());
}
