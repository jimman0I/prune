//! Deep Clean's remembered scan (3.x `deepCleanScanCache`, `deepCleanExpansion`
//! and `deepCleanAfterClean` tests). Temp files only.
use std::collections::BTreeMap;
use std::path::PathBuf;

use prune_core::clean::engine::{RuleResult, RuleScan};
use prune_core::clean::guards::Held;
use prune_core::clean::rules::{Rule, parse_rules};
use prune_core::clean::top_files::TopFile;
use prune_core::clean::ui_memory::{MAX_BYTES, Measured, Memory, Scan, fingerprint};
use prune_core::settings::Settings;
use serde_json::json;

struct File(PathBuf);

impl File {
    fn new(name: &str) -> File {
        let dir = std::env::temp_dir().join(format!("PruneTest-{}-memory-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        File(dir.join("deep-clean-ui.json"))
    }
    fn text(&self, text: &str) {
        std::fs::create_dir_all(self.0.parent().unwrap()).unwrap();
        std::fs::write(&self.0, text).unwrap();
    }
}

impl Drop for File {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(self.0.parent().unwrap());
    }
}

fn rules() -> Vec<Rule> {
    parse_rules(
        r#"[{"id":"files","category":"C","name":"Files","paths":["C:\\x\\*"]},
            {"id":"db","category":"C","name":"Database","actions":[{"type":"sqlite.vacuum","path":"C:\\x.db"}]},
            {"id":"search","category":"D","name":"Search","actions":[{"type":"deepscan","patterns":["a$"]}]}]"#,
    )
    .unwrap()
}

fn rule(id: &str) -> Rule {
    rules().into_iter().find(|r| r.id == id).unwrap()
}

fn settings(pairs: &[(&str, serde_json::Value)]) -> Settings {
    let mut s = Settings::default();
    for (key, value) in pairs {
        s.set_rest(key, value.clone());
    }
    s
}

fn size(bytes: u64) -> Measured {
    Measured {
        size_bytes: Some(bytes),
        file_count: Some(3),
        held_count: 1,
        present: true,
        accessible: true,
        ..Measured::default()
    }
}

fn scan(rows: &[(&str, Measured)]) -> Scan {
    Scan {
        saved_at: 1_700_000_000_000,
        fingerprint: "f".into(),
        rules: rows.iter().map(|(id, m)| ((*id).to_owned(), m.clone())).collect(),
    }
}

// ---------------------------------------------------------------- fingerprint

#[test]
fn the_fingerprint_is_the_same_for_the_same_inputs_in_any_order() {
    let a = settings(&[("excludeFolders", json!(["C:\\a", "C:\\b"])), ("skipRecentHours", json!(24))]);
    let b = settings(&[("excludeFolders", json!(["C:\\b", "C:\\a"])), ("skipRecentHours", json!(24))]);
    let mut reversed = rules();
    reversed.reverse();
    assert_eq!(fingerprint(&rules(), &a, "4.0.0"), fingerprint(&reversed, &b, "4.0.0"));
}

#[test]
fn the_fingerprint_changes_with_each_thing_that_changes_a_scan() {
    let base = fingerprint(&rules(), &settings(&[]), "4.0.0");
    for (key, value) in [
        ("excludeFolders", json!(["C:\\a"])),
        ("excludeExtensions", json!([".log"])),
        ("skipRecentHours", json!(7)),
        ("hideUnavailableRules", json!(false)),
        ("customLocations", json!(["C:\\mine"])),
        ("cookieKeepList", json!(["example.com"])),
    ] {
        assert_ne!(fingerprint(&rules(), &settings(&[(key, value)]), "4.0.0"), base, "{key}");
    }
    assert_ne!(fingerprint(&rules(), &settings(&[]), "4.0.1"), base);
    assert_ne!(fingerprint(&rules()[1..], &settings(&[]), "4.0.0"), base);
    let mut edited = rules();
    edited[0].description = "changed".into();
    assert_ne!(fingerprint(&edited, &settings(&[]), "4.0.0"), base);
    // A setting a scan does not read changes nothing.
    assert_eq!(fingerprint(&rules(), &settings(&[("deepCleanSelection", json!(["files"]))]), "4.0.0"), base);
}

// ---------------------------------------------------------------- the file

#[test]
fn what_was_remembered_comes_back() {
    let f = File::new("round");
    let partial = Measured { incomplete: Some("time".into()), ..size(5) };
    let again = Measured { rescan_needed: true, size_bytes: None, ..size(0) };
    let protected = Measured { accessible: false, size_bytes: Some(0), ..size(0) };
    let memory = Memory {
        scan: Some(scan(&[("files", size(9)), ("search", partial), ("db", again), ("p", protected)])),
        folded: ["Browsers".to_owned(), "Games".to_owned()].into(),
    };
    memory.save(&f.0).unwrap();
    assert_eq!(Memory::load(&f.0), memory);
    assert_eq!(std::fs::read_dir(f.0.parent().unwrap()).unwrap().count(), 1, "no temp file is left");
}

#[test]
fn a_remembered_scan_for_another_app_version_is_ignored() {
    let mine = fingerprint(&rules(), &settings(&[]), "4.0.0");
    let memory =
        Memory { scan: Some(Scan { fingerprint: mine.clone(), ..scan(&[("files", size(1))]) }), ..Memory::default() };
    assert!(memory.fresh_scan(&mine).is_some());
    assert!(memory.fresh_scan(&fingerprint(&rules(), &settings(&[]), "4.0.1")).is_none());
}

#[test]
fn names_paths_and_file_lists_are_never_stored() {
    let f = File::new("private");
    let found = RuleScan {
        id: "files".into(),
        size_bytes: Some(4),
        present: true,
        accessible: true,
        files: Some(vec![TopFile { path: r"C:\x\secret.txt".into(), size_bytes: 4 }]),
        files_listed: true,
        ..RuleScan::default()
    };
    let memory = Memory { scan: Some(scan(&[("files", Measured::from(&found))])), ..Memory::default() };
    memory.save(&f.0).unwrap();
    let text = std::fs::read_to_string(&f.0).unwrap();
    assert!(!text.contains("secret") && !text.contains("name"), "{text}");
    assert!(text.contains(r#""filesListed":true"#), "only that there was a list: {text}");
}

#[test]
fn a_damaged_foreign_or_oversized_file_is_nothing_remembered() {
    let f = File::new("damaged");
    assert_eq!(Memory::load(&f.0), Memory::default());
    let row = r#"{"sizeBytes":1,"fileCount":1,"present":true,"accessible":true}"#;
    for text in [
        "{ nope".to_owned(),
        "[]".into(),
        r#"{"version":2,"folded":["a"]}"#.into(),
        format!(r#"{{"version":1,"scan":{{"savedAt":0,"fingerprint":"f","rules":{{"a":{row}}}}}}}"#),
        format!(r#"{{"version":1,"scan":{{"savedAt":5,"fingerprint":"","rules":{{"a":{row}}}}}}}"#),
        r#"{"version":1,"scan":{"savedAt":5,"fingerprint":"f","rules":{}}}"#.into(),
        r#"{"version":1,"scan":{"savedAt":5,"fingerprint":"f","rules":{"a":{"sizeBytes":-1,"present":true,"accessible":true}}}}"#.into(),
        r#"{"version":1,"scan":{"savedAt":5,"fingerprint":"f","rules":{"a":{"sizeBytes":"big","present":true,"accessible":true}}}}"#.into(),
        format!("{}{}", r#"{"version":1,"folded":["a"]}"#, " ".repeat(MAX_BYTES)),
    ] {
        f.text(&text);
        assert_eq!(Memory::load(&f.0), Memory::default(), "{}", &text[..text.len().min(120)]);
    }
    // Damage to the scan does not cost the folded categories, and the other way.
    f.text(r#"{"version":1,"scan":{"savedAt":"x"},"folded":["Games",7,""]}"#);
    let read = Memory::load(&f.0);
    assert_eq!((read.scan, read.folded), (None, ["Games".to_owned()].into()));
    f.text(&format!(r#"{{"version":1,"scan":{{"savedAt":5,"fingerprint":"f","rules":{{"a":{row}}}}},"folded":5}}"#));
    assert!(Memory::load(&f.0).scan.is_some());
}

#[test]
fn a_scan_too_big_to_be_ours_is_dropped_rather_than_an_older_one_left() {
    let f = File::new("big");
    let small = Memory { scan: Some(scan(&[("files", size(1))])), folded: ["Games".to_owned()].into() };
    small.save(&f.0).unwrap();
    let rules: BTreeMap<String, Measured> = (0..1999).map(|i| (format!("{i}-{}", "x".repeat(80)), size(i))).collect();
    let big = Memory { scan: Some(Scan { rules, ..scan(&[]) }), ..small };
    big.save(&f.0).unwrap();
    let read = Memory::load(&f.0);
    assert_eq!((read.scan, read.folded.len()), (None, 1));
}

#[test]
fn a_place_that_cannot_be_written_is_an_error_and_nothing_worse() {
    let f = File::new("refused");
    f.text("in the way");
    assert!(Memory::default().save(&f.0.join("below-a-file.json")).is_err());
}

// ---------------------------------------------------------------- after a clean

fn took(freed: u64, moved: u64) -> RuleResult {
    RuleResult { freed_bytes: freed, moved_bytes: moved, ..RuleResult::default() }
}

fn left(result: RuleResult) -> RuleResult {
    RuleResult { skipped: vec![Held { path: "C:\\x\\a".into(), reason: "in use".into() }], ..result }
}

#[test]
fn a_rule_that_was_removed_completely_is_empty() {
    for result in [took(100, 0), took(0, 100), took(0, 0)] {
        let after = Measured { files_listed: true, ..size(100) }.settled(&rule("files"), &result);
        assert_eq!(
            (after.size_bytes, after.file_count, after.rescan_needed, after.files_listed),
            (Some(0), Some(0), false, false)
        );
    }
}

#[test]
fn what_was_locked_or_waits_for_a_restart_is_what_is_left() {
    let after = size(100).settled(&rule("files"), &left(took(0, 60)));
    assert_eq!((after.size_bytes, after.file_count), (Some(40), None));
    let waiting = RuleResult { scheduled_for_restart: Some(1), ..took(60, 0) };
    assert_eq!(size(100).settled(&rule("files"), &waiting).size_bytes, Some(40));
    assert_eq!(size(100).settled(&rule("files"), &left(took(500, 0))).size_bytes, Some(0), "never below zero");
}

#[test]
fn what_cannot_be_subtracted_says_measure_again() {
    let after = size(100).settled(&rule("db"), &took(10, 0));
    assert_eq!((after.size_bytes, after.rescan_needed), (None, true));
    let partial = Measured { incomplete: Some("time".into()), ..size(100) };
    let after = partial.settled(&rule("search"), &took(100, 0));
    assert_eq!((after.size_bytes, after.rescan_needed, after.incomplete), (None, true, None));
    assert_eq!(size(100).settled(&rule("db"), &took(0, 0)), size(100), "it did nothing, so the row is still true");
}

#[test]
fn a_rule_that_failed_or_never_had_a_size_is_left_alone() {
    let failed = RuleResult { error: Some("no".into()), ..took(5, 0) };
    assert_eq!(size(100).settled(&rule("files"), &failed), size(100));
    let never = Measured { size_bytes: None, ..size(0) };
    assert_eq!(never.settled(&rule("files"), &took(5, 0)), never);
}

#[test]
fn an_unreadable_rule_becomes_readable_only_when_something_came_off() {
    let protected = Measured { accessible: false, ..size(0) };
    let after = protected.settled(&rule("files"), &took(50, 0));
    assert_eq!((after.accessible, after.size_bytes, after.rescan_needed), (true, None, true));
    assert_eq!(protected.settled(&rule("files"), &left(took(0, 0))), protected);
}
