//! The uninstall history (`uninstallHistory.test.js`, the route's tests and
//! `historyFields`): one JSON line per uninstall, in a temp file here.
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use prune_core::history::{all_in, append_in, clean_entry_fields, clear_in, recent_in, record_in, update_in};
use serde_json::{Value, json};

struct File(PathBuf);
impl Drop for File {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(self.0.parent().unwrap().parent().unwrap());
    }
}
fn file() -> File {
    static N: AtomicU64 = AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!(
        "PruneTest-history-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    File(dir.join(r"Prune\uninstall-history.jsonl"))
}

#[test]
fn is_empty_when_no_history_file_exists_yet() {
    let f = file();
    assert!(all_in(&f.0).is_empty());
}

#[test]
fn appends_an_entry_and_reads_it_back_newest_first() {
    let f = file();
    let written = append_in(&f.0, &json!({ "programName": "7-Zip 22.01", "sizeBytes": 4194304 }), 1000).unwrap();
    assert!(
        written["id"].as_str().unwrap().len() == 12
            && written["id"].as_str().unwrap().chars().all(|c| c.is_ascii_hexdigit())
    );
    append_in(&f.0, &json!({ "programName": "Second" }), 2000).unwrap();
    let entries = all_in(&f.0);
    assert_eq!(
        entries.iter().map(|e| e["programName"].as_str().unwrap()).collect::<Vec<_>>(),
        ["Second", "7-Zip 22.01"]
    );
    assert_eq!(entries[1]["sizeBytes"], 4194304);
    assert_eq!(entries[1]["timestamp"], 1000);
    assert_eq!(entries[1]["id"], written["id"]);
    // The order 3.x wrote: id, the fields, then the time.
    let line = fs::read_to_string(&f.0).unwrap();
    assert!(line.starts_with(r#"{"id":""#) && line.lines().next().unwrap().ends_with(r#""timestamp":1000}"#), "{line}");
}

#[test]
fn records_the_richer_fields_and_only_those() {
    let cleaned = clean_entry_fields(&json!({
        "programName": "Thing", "publisher": "Acme", "scanMode": "moderate", "destination": "recycle", "outcome": "partial",
        "leftoversFound": 4, "leftoversRemoved": 3, "bytesFreed": 10, "tasksRemoved": 1, "failedCount": 1,
        "folderCount": "2", "fileCount2": 5, "surprise": true, "sizeBytes": "big",
        "restorePoint": { "created": false, "reason": "turned off", "extra": 1 }
    }));
    let v = Value::Object(cleaned);
    assert_eq!(v["programName"], "Thing");
    assert_eq!(v["leftoversRemoved"], 3);
    assert_eq!(v["restorePoint"], json!({ "created": false, "reason": "turned off" }));
    for gone in ["surprise", "sizeBytes", "folderCount", "fileCount2"] {
        assert!(v.get(gone).is_none(), "{gone}");
    }
    let long = clean_entry_fields(&json!({ "programName": "x".repeat(900) }));
    assert_eq!(long["programName"].as_str().unwrap().len(), 500);
    assert!(clean_entry_fields(&json!({ "restorePoint": { "reason": "no created flag" } })).is_empty());
}

#[test]
fn lists_all_of_them_and_the_recent_five() {
    let f = file();
    for i in 0..12 {
        append_in(&f.0, &json!({ "programName": format!("App {i}") }), i).unwrap();
    }
    assert_eq!(all_in(&f.0).len(), 12);
    let recent = recent_in(&f.0, 5);
    assert_eq!(recent.len(), 5);
    assert_eq!(recent[0]["programName"], "App 11");
}

#[test]
fn reads_an_entry_from_before_ids_existed_and_skips_a_damaged_line() {
    let f = file();
    fs::create_dir_all(f.0.parent().unwrap()).unwrap();
    fs::write(
        &f.0,
        "{\"programName\":\"Old One\",\"timestamp\":1}\nnot json\n{\"programName\":\"Old Two\",\"timestamp\":2}\n",
    )
    .unwrap();
    let entries = all_in(&f.0);
    assert_eq!(entries.iter().map(|e| e["programName"].as_str().unwrap()).collect::<Vec<_>>(), ["Old Two", "Old One"]);
    assert_eq!(entries[0]["id"], "legacy-2");
    assert_eq!(entries[1]["id"], "legacy-0");
}

#[test]
fn adds_the_outcome_of_the_review_to_an_entry_even_an_old_one() {
    let f = file();
    fs::create_dir_all(f.0.parent().unwrap()).unwrap();
    fs::write(&f.0, "{\"programName\":\"Old\",\"timestamp\":1}\n").unwrap();
    let newest = append_in(&f.0, &json!({ "programName": "New" }), 2).unwrap();
    let id = newest["id"].as_str().unwrap();
    assert!(update_in(
        &f.0,
        id,
        &json!({ "leftoversRemoved": 3, "outcome": "removed", "programName": "Renamed?", "evil": "x" })
    ));
    assert!(update_in(&f.0, "legacy-0", &json!({ "outcome": "uninstalled" })));
    let after = all_in(&f.0);
    assert_eq!(after[0]["programName"], "Renamed?");
    assert_eq!(after[0]["leftoversRemoved"], 3);
    assert_eq!(after[0]["id"], id);
    assert!(after[0].get("evil").is_none());
    assert_eq!(after[1]["outcome"], "uninstalled");
    assert_eq!(after[1]["id"], "legacy-0", "an old entry keeps the id it was found by");
}

#[test]
fn says_so_when_the_entry_is_not_there_or_the_file_is_missing() {
    let f = file();
    assert!(!update_in(&f.0, "nope", &json!({ "outcome": "x" })));
    append_in(&f.0, &json!({ "programName": "A" }), 1).unwrap();
    assert!(!update_in(&f.0, "nope", &json!({ "outcome": "x" })));
}

#[test]
fn clears_the_log_and_says_how_many_entries_it_held() {
    let f = file();
    append_in(&f.0, &json!({ "programName": "A" }), 1).unwrap();
    append_in(&f.0, &json!({ "programName": "B" }), 2).unwrap();
    assert_eq!(clear_in(&f.0), 2);
    assert!(all_in(&f.0).is_empty());
    assert_eq!(clear_in(&f.0), 0);
}

#[test]
fn records_by_default_writes_nothing_when_turned_off_and_needs_a_name() {
    let f = file();
    let id = record_in(&f.0, &json!({ "programName": "Thing", "publisher": "Acme", "sizeBytes": 5 }), true, 1).unwrap();
    assert!(id.is_some());
    assert_eq!(record_in(&f.0, &json!({ "programName": "Thing" }), false, 2).unwrap(), None);
    assert_eq!(all_in(&f.0).len(), 1);
    assert!(record_in(&f.0, &json!({ "publisher": "x" }), true, 3).is_err());
}
