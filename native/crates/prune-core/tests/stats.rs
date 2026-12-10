//! `stats.test.js`: the running total of space Prune has given back, in
//! 3.x's `stats.json`. Each test uses its own file, so they run in parallel;
//! where the file lives is checked in `data_dirs.rs`.
use std::fs;
use std::path::PathBuf;

use prune_core::stats::{Stats, read_from, record_freed_in};

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn scratch(tag: &str) -> (Scratch, PathBuf) {
    let dir = std::env::temp_dir().join(format!("PruneTest-stats-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let file = dir.join("stats.json");
    (Scratch(dir), file)
}

#[test]
fn is_zero_with_no_date_before_anything_was_freed() {
    let (_d, file) = scratch("zero");
    assert_eq!(read_from(&file), Stats { freed_bytes: 0, since: None });
}

#[test]
fn adds_up_what_is_freed_and_dates_the_total_from_the_first_time() {
    let (_d, file) = scratch("add");
    record_freed_in(&file, 100, 1_000);
    let after = record_freed_in(&file, 50, 2_000);
    assert_eq!(after, Stats { freed_bytes: 150, since: Some(1_000) });
}

#[test]
fn persists_to_a_file_a_later_read_finds_in_3x_shape() {
    let (_d, file) = scratch("persist");
    record_freed_in(&file, 42, 5_000);
    assert_eq!(read_from(&file), Stats { freed_bytes: 42, since: Some(5_000) });
    let raw: serde_json::Value = serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(raw, serde_json::json!({ "version": 1, "freedBytes": 42, "since": 5000, "updatedAt": 5000 }));
    let keys: Vec<&str> = raw.as_object().unwrap().keys().map(String::as_str).collect();
    assert_eq!(keys, vec!["version", "freedBytes", "since", "updatedAt"]);
}

#[test]
fn writes_nothing_at_all_for_nothing() {
    let (_d, file) = scratch("nothing");
    assert_eq!(record_freed_in(&file, 0, 1), Stats::default());
    assert!(!file.exists());
}

#[test]
fn does_not_lose_counts_when_many_land_at_once() {
    let (_d, file) = scratch("many");
    std::thread::scope(|s| {
        for _ in 0..16 {
            s.spawn(|| record_freed_in(&file, 10, 7));
        }
    });
    assert_eq!(read_from(&file).freed_bytes, 160);
}

#[test]
fn leaves_no_temporary_file_behind() {
    let (d, file) = scratch("tmp");
    record_freed_in(&file, 1, 1);
    let names: Vec<String> =
        fs::read_dir(&d.0).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names, vec!["stats.json".to_owned()]);
}

#[test]
fn reads_as_zero_when_it_is_not_json_and_the_next_count_starts_it_afresh() {
    let (_d, file) = scratch("junk");
    fs::write(&file, "not json").unwrap();
    assert_eq!(read_from(&file), Stats::default());
    assert_eq!(record_freed_in(&file, 7, 9), Stats { freed_bytes: 7, since: Some(9) });
}

#[test]
fn drops_a_date_that_is_not_a_date_but_keeps_the_total() {
    let (_d, file) = scratch("date");
    fs::write(&file, r#"{"freedBytes": 12.9, "since": "yesterday"}"#).unwrap();
    assert_eq!(read_from(&file), Stats { freed_bytes: 12, since: None });
}

#[test]
fn never_fails_because_a_counter_must_not_break_a_removal() {
    let (d, _) = scratch("never");
    // The "file" sits under a path that is a file, so it cannot be written.
    let blocker = d.0.join("blocker");
    fs::write(&blocker, "x").unwrap();
    let file = blocker.join("stats.json");
    assert_eq!(record_freed_in(&file, 5, 1), Stats::default());
}
