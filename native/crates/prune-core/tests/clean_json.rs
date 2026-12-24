//! The Deep Clean `json` action: delete one key from a JSON file in place (3.x
//! `cleanerActions/json.js` and `jsonAddress.js`). Never a whole-file delete: the
//! rest of the file's data must survive, and the original is in Quarantine first.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use prune_core::clean::actions::json::{self, JsonError};
use prune_core::clean::actions::json_address::{contains, remove};
use prune_core::clean::actions::{ActionResult, Hooks};
use prune_core::clean::guards::CleanGuards;
use prune_core::removal::quarantine::Store;
use prune_core::removal::recycle::RecycleOutcome;
use serde_json::{Value, json};

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("PruneTest-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
    fn file(&self, name: &str, content: &str) -> PathBuf {
        let p = self.0.join(name);
        std::fs::write(&p, content).unwrap();
        p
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

fn s(p: &Path) -> String {
    p.display().to_string()
}

fn run(sc: &Scratch, file: &Path, address: &str, guards: &CleanGuards) -> Result<ActionResult, JsonError> {
    let store = sc.store();
    json::execute(&s(file), address, "Test Rule", guards, &Hooks::new(&store))
}

// -------------------------------------------------------------- jsonAddress

#[test]
fn resolves_a_top_level_key() {
    assert!(contains(&json!({ "account_info": { "email": "x" } }), "account_info"));
}

#[test]
fn resolves_a_nested_key_by_slash_path() {
    let v = json!({ "dns_prefetching": { "host_referral_list": ["a", "b"], "startup_list": [] } });
    assert!(contains(&v, "dns_prefetching/host_referral_list"));
    assert!(contains(&v, "dns_prefetching/startup_list"));
}

#[test]
fn is_none_for_a_key_that_does_not_exist() {
    assert!(!contains(&json!({ "dns_prefetching": {} }), "dns_prefetching/host_referral_list"));
}

#[test]
fn is_none_when_an_intermediate_segment_does_not_exist() {
    assert!(!contains(&json!({}), "dns_prefetching/host_referral_list"));
}

#[test]
fn is_none_when_an_intermediate_segment_is_not_an_object() {
    assert!(!contains(&json!({ "dns_prefetching": "not an object" }), "dns_prefetching/host_referral_list"));
    // An array is not an object either: addresses are plain keys, never an index.
    assert!(!contains(&json!({ "a": [1, 2] }), "a/0"));
    assert!(!contains(&json!({ "a": [1, 2] }), "a/length"));
}

#[test]
fn a_key_whose_value_is_null_still_exists() {
    assert!(contains(&json!({ "account_info": null }), "account_info"));
}

#[test]
fn actually_deleting_the_resolved_key_removes_it_from_the_real_object() {
    let mut v = json!({ "sync": { "enabled": true } });
    assert!(remove(&mut v, "sync"));
    assert_eq!(v, json!({}));
    assert!(!remove(&mut v, "sync"), "a second removal finds nothing");
}

#[test]
fn is_none_when_a_middle_segment_of_a_three_level_path_is_null() {
    assert!(!contains(&json!({ "profile": { "content_settings": null } }), "profile/content_settings/exceptions"));
}

#[test]
fn resolves_a_genuine_three_level_nested_key() {
    let mut v = json!({ "profile": { "content_settings": { "exceptions": { "notifications": {} } }, "keep": 1 } });
    assert!(contains(&v, "profile/content_settings/exceptions"));
    assert!(remove(&mut v, "profile/content_settings/exceptions"));
    assert_eq!(v, json!({ "profile": { "content_settings": {}, "keep": 1 } }));
}

#[test]
fn an_inherited_name_is_not_a_key() {
    // In JavaScript `{}["constructor"]` is a function, so 3.x reads it as present.
    assert!(!contains(&json!({}), "constructor"));
    assert!(!contains(&json!({}), "__proto__"));
    assert!(!contains(&json!({}), "toString"));
}

// ----------------------------------------------------------------- json scan

#[test]
fn reports_present_when_the_address_genuinely_resolves() {
    let sc = Scratch::new("scan1");
    let f = sc.file("Preferences", &json!({ "dns_prefetching": { "host_referral_list": ["a"] } }).to_string());
    let r = json::scan(&s(&f), "dns_prefetching/host_referral_list").unwrap();
    assert!(r.present);
    assert!(r.size_bytes > 0);
}

#[test]
fn reports_absent_when_the_address_does_not_resolve() {
    let sc = Scratch::new("scan2");
    let f = sc.file("Preferences", &json!({ "dns_prefetching": {} }).to_string());
    assert!(!json::scan(&s(&f), "dns_prefetching/host_referral_list").unwrap().present);
}

#[test]
fn reports_absent_with_size_zero_for_a_file_that_does_not_exist() {
    let sc = Scratch::new("scan3");
    let r = json::scan(&s(&sc.0.join("nope.json")), "x").unwrap();
    assert!(!r.present);
    assert_eq!(r.size_bytes, 0);
}

#[test]
fn reports_absent_not_an_error_for_a_file_that_is_not_valid_json() {
    let sc = Scratch::new("scan4");
    let f = sc.file("Preferences", "not json at all");
    let r = json::scan(&s(&f), "x").unwrap();
    assert!(!r.present);
    assert!(r.size_bytes > 0, "it is there and has a size");
}

#[test]
fn a_file_with_a_byte_order_mark_is_not_valid_json_and_is_left_alone() {
    let sc = Scratch::new("bom");
    let f = sc.0.join("Preferences");
    std::fs::write(&f, b"\xEF\xBB\xBF{\"sync\":{}}").unwrap();
    assert!(!json::scan(&s(&f), "sync").unwrap().present);
    let r = run(&sc, &f, "sync", &CleanGuards::default()).unwrap();
    assert_eq!(r.skipped.len(), 1);
    assert_eq!(std::fs::read(&f).unwrap(), b"\xEF\xBB\xBF{\"sync\":{}}");
}

// ----------------------------------------- scan/execute agree on a bad rule

#[test]
fn both_fail_the_same_clear_way_for_a_rule_missing_its_address() {
    let sc = Scratch::new("badrule");
    let f = sc.file("Preferences", &json!({ "sync": {} }).to_string());
    let expected = format!("json action for {} is missing 'address'", s(&f));
    assert_eq!(json::scan(&s(&f), "").unwrap_err().to_string(), expected);
    assert_eq!(run(&sc, &f, "", &CleanGuards::default()).unwrap_err().to_string(), expected);
}

// ------------------------------------------------------------- json execute

#[test]
fn removes_the_real_key_quarantines_the_original_and_reports_a_real_byte_delta() {
    let sc = Scratch::new("exec1");
    let hosts: Vec<String> = (0..200).map(|i| format!("host{i}.example.com")).collect();
    let f = sc.file(
        "Preferences",
        &json!({ "dns_prefetching": { "host_referral_list": hosts }, "keep_this": true }).to_string(),
    );
    let before = std::fs::metadata(&f).unwrap().len();

    let r = run(&sc, &f, "dns_prefetching/host_referral_list", &CleanGuards::default()).unwrap();

    let after: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
    assert!(after["dns_prefetching"].get("host_referral_list").is_none());
    assert_eq!(after["keep_this"], true, "untouched sibling data survives");
    assert!(r.moved_bytes > 0 && r.moved_bytes <= before);
    assert_eq!(r.freed_bytes, 0, "the original is still in Quarantine: moved, not freed");
    assert!(r.quarantine_batch.is_some());
    assert!(r.skipped.is_empty());
}

#[test]
fn the_original_content_is_recoverable_from_the_reported_quarantine_batch() {
    let sc = Scratch::new("exec2");
    let original = json!({ "sync": { "enabled": true } }).to_string();
    let f = sc.file("Preferences", &original);
    let r = run(&sc, &f, "sync", &CleanGuards::default()).unwrap();
    let batch = PathBuf::from(r.quarantine_batch.unwrap());
    let kept: Vec<_> = std::fs::read_dir(&batch)
        .unwrap()
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("file-0-"))
        .collect();
    assert_eq!(kept.len(), 1);
    assert_eq!(std::fs::read_to_string(kept[0].path()).unwrap(), original);
    // And Undo puts it back over the edit.
    sc.store().restore(&batch).unwrap();
    assert_eq!(std::fs::read_to_string(&f).unwrap(), original);
}

#[test]
fn reports_nothing_and_no_error_for_a_file_that_does_not_exist() {
    let sc = Scratch::new("exec3");
    let r = run(&sc, &sc.0.join("nope.json"), "x", &CleanGuards::default()).unwrap();
    assert_eq!(r, ActionResult::default());
}

#[test]
fn nothing_to_clean_is_not_a_failure_no_batch_when_the_key_is_genuinely_absent() {
    let sc = Scratch::new("exec4");
    let f = sc.file("Preferences", &json!({ "dns_prefetching": {} }).to_string());
    let r = run(&sc, &f, "dns_prefetching/host_referral_list", &CleanGuards::default()).unwrap();
    assert_eq!((r.freed_bytes, r.moved_bytes), (0, 0));
    assert!(r.quarantine_batch.is_none() && r.skipped.is_empty());
}

#[test]
fn skips_a_file_that_is_not_valid_json_with_a_reason_rather_than_corrupting_it() {
    let sc = Scratch::new("exec5");
    let f = sc.file("Preferences", "not json at all");
    let r = run(&sc, &f, "x", &CleanGuards::default()).unwrap();
    assert_eq!(r.moved_bytes, 0);
    assert_eq!(r.skipped.len(), 1);
    assert!(r.skipped[0].reason.contains("JSON"), "{}", r.skipped[0].reason);
    assert_eq!(std::fs::read_to_string(&f).unwrap(), "not json at all");
}

#[test]
fn respects_exclude_folders() {
    let sc = Scratch::new("exec6");
    let f = sc.file("Preferences", &json!({ "sync": {} }).to_string());
    let guards = CleanGuards { exclude_folders: vec![s(&sc.0)], ..CleanGuards::default() };
    let r = run(&sc, &f, "sync", &guards).unwrap();
    assert_eq!(r.moved_bytes, 0);
    assert!(r.skipped[0].reason.contains("excluded"), "{}", r.skipped[0].reason);
    assert_eq!(serde_json::from_str::<Value>(&std::fs::read_to_string(&f).unwrap()).unwrap(), json!({ "sync": {} }));
}

#[test]
fn respects_skip_recent_hours() {
    let sc = Scratch::new("exec7");
    let f = sc.file("Preferences", &json!({ "sync": {} }).to_string());
    let guards = CleanGuards { skip_recent_hours: 24.0, ..CleanGuards::default() };
    let r = run(&sc, &f, "sync", &guards).unwrap();
    assert_eq!(r.moved_bytes, 0);
    assert!(r.skipped[0].reason.contains("recently"), "{}", r.skipped[0].reason);
}

#[test]
fn with_quarantine_off_it_recycles_the_original_instead_and_the_edit_still_lands() {
    let sc = Scratch::new("exec8");
    let f = sc.file("Preferences", &json!({ "sync": { "enabled": true }, "keep": 1 }).to_string());
    let sent = RefCell::new(Vec::new());
    // A stand-in bin that takes the file away, as the real one does.
    let recycle = |paths: &[String]| {
        for p in paths {
            std::fs::remove_file(p).unwrap();
            sent.borrow_mut().push(p.clone());
        }
        RecycleOutcome { recycled: paths.to_vec(), ..RecycleOutcome::default() }
    };
    let store = sc.store();
    let hooks = Hooks { recycle: &recycle, ..Hooks::new(&store) };
    let guards = CleanGuards { auto_quarantine: false, ..CleanGuards::default() };
    let r = json::execute(&s(&f), "sync", "Test Rule", &guards, &hooks).unwrap();
    assert!(r.recycled);
    assert!(r.quarantine_batch.is_none());
    assert_eq!(*sent.borrow(), vec![s(&f)]);
    let after: Value = serde_json::from_str(&std::fs::read_to_string(&f).unwrap()).unwrap();
    assert!(after.get("sync").is_none());
    assert_eq!(after["keep"], 1);
}

#[test]
fn a_file_the_bin_will_not_take_is_skipped_and_left_exactly_as_it_was() {
    let sc = Scratch::new("exec9");
    let original = json!({ "sync": {} }).to_string();
    let f = sc.file("Preferences", &original);
    let recycle = |paths: &[String]| RecycleOutcome {
        failed: paths.to_vec(),
        error: Some("Access is denied".into()),
        ..RecycleOutcome::default()
    };
    let store = sc.store();
    let hooks = Hooks { recycle: &recycle, ..Hooks::new(&store) };
    let guards = CleanGuards { auto_quarantine: false, ..CleanGuards::default() };
    let r = json::execute(&s(&f), "sync", "Test Rule", &guards, &hooks).unwrap();
    assert!(!r.recycled);
    assert_eq!(r.skipped.len(), 1);
    assert!(
        r.skipped[0].reason.starts_with("failed to send to Recycle Bin: Access is denied"),
        "{}",
        r.skipped[0].reason
    );
    assert_eq!(std::fs::read_to_string(&f).unwrap(), original);
}

// ------------------------------------------------------------ what 4.0 adds

#[test]
fn key_order_and_the_rest_of_the_file_survive_the_rewrite() {
    let sc = Scratch::new("order");
    // Order matters to a person diffing it; and a number past 2^53 (Chrome writes
    // timestamps that large) must come back exactly, which JavaScript's numbers cannot do.
    let text = r#"{"zeta":1,"profile":{"exceptions":{"x":1},"stamp":13251251251251251,"ratio":0.25},"alpha":[3,2,1],"name":"caf\u00e9 \u2603"}"#;
    let f = sc.file("Preferences", text);
    run(&sc, &f, "profile/exceptions", &CleanGuards::default()).unwrap();
    let after = std::fs::read_to_string(&f).unwrap();
    assert_eq!(
        after,
        r#"{"zeta":1,"profile":{"stamp":13251251251251251,"ratio":0.25},"alpha":[3,2,1],"name":"café ☃"}"#
    );
}

#[test]
fn a_failed_rewrite_leaves_the_original_in_place_and_a_restorable_batch() {
    let sc = Scratch::new("atomic");
    let original = json!({ "sync": {}, "keep": 1 }).to_string();
    let f = sc.file("Preferences", &original);
    // The temp name is taken by a folder, so the write fails.
    std::fs::create_dir(sc.0.join("Preferences.prune-tmp")).unwrap();
    let err = run(&sc, &f, "sync", &CleanGuards::default());
    assert!(err.is_err());
    assert_eq!(std::fs::read_to_string(&f).unwrap(), original);
    assert_eq!(sc.store().list_batches().len(), 1);
}
