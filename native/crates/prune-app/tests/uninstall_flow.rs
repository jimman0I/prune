//! The uninstall dialogs' pure rules: `searchTerm`, `leftoverScanMode`'s
//! anchors, `leftoverTiers`, `mergeLeftovers`, `undoQuarantine`,
//! `historyRecord`'s `removalFields`, `removalCounts`, `UninstallModal`'s
//! `selectionToRemoval` and `RemovalResult`'s helpers.
use std::collections::BTreeSet;

use prune_app::uninstall::flow::{
    STALL, SummaryCounts, anchors_for, batch_dir_of_manifest, counts_of_manifest, derive_search_term, has_tiers,
    is_gone_error, item_total, merge_leftovers, preselect_keys, preselect_keys_in, protected_count,
    removal_fields_value, restore_batches, selection_to_removal, split_size, tier_of,
};
use prune_core::leftovers::model::{Confidence, FileItem, Group, RegistryItem, ScanResult, TaskItem};
use prune_core::programs::model::Program;
use prune_core::removal::model::{RegistryTarget, TaskRef};
use serde_json::json;

// ---------------------------------------------------------- search term

#[test]
fn derives_the_search_term_from_a_display_name() {
    for (name, term) in [
        ("TriClaude 0.1.0", "TriClaude"),
        ("7-Zip 22.01", "7-Zip"),
        ("7-Zip 25.01 (x64)", "7-Zip"),
        ("Python 3.12.1 (64-bit)", "Python"),
        ("Google Chrome", "Google Chrome"),
        ("Overwolf", "Overwolf"),
        ("Visual Studio Code", "Visual Studio Code"),
        ("Microsoft 365 Apps", "Microsoft 365 Apps"),
        ("7-Zip", "7-Zip"),
        ("Foo Bar version 1.2", "Foo Bar"),
        ("Foo v3.4.5", "Foo"),
        ("Foo 1.2b", "Foo"),
        ("1.2.3", "1.2.3"),
        ("(x64)", "(x64)"),
        ("", ""),
        ("  Notepad++ 8.6.9  ", "Notepad++"),
        ("Thing (user) 2.0 (x64)", "Thing"),
    ] {
        assert_eq!(derive_search_term(name), term, "{name:?}");
    }
}

// ------------------------------------------------------------- anchors

#[test]
fn carries_the_install_location_key_icon_and_uninstall_command_when_there() {
    let p = Program {
        install_location: Some(r"D:\Games\Acme".into()),
        registry_key: Some(r"HKCU:\Software\Acme".into()),
        display_icon: Some(r"D:\A\a.exe,0".into()),
        uninstall_string: Some(r#""D:\A\u.exe" /S"#.into()),
        ..Program::default()
    };
    let a = anchors_for(&p);
    assert_eq!(a.install_location.as_deref(), Some(r"D:\Games\Acme"));
    assert_eq!(a.registry_key.as_deref(), Some(r"HKCU:\Software\Acme"));
    assert_eq!(a.display_icon.as_deref(), Some(r"D:\A\a.exe,0"));
    assert_eq!(a.uninstall_string.as_deref(), Some(r#""D:\A\u.exe" /S"#));
    let blank = anchors_for(&Program {
        install_location: Some("  ".into()),
        registry_key: Some(String::new()),
        ..Program::default()
    });
    assert_eq!(blank, Default::default());
}

// --------------------------------------------------------------- tiers

fn file(path: &str, c: Option<Confidence>) -> FileItem {
    FileItem { path: path.into(), confidence: c, ..FileItem::default() }
}
fn key(path: &str, value: Option<&str>, c: Option<Confidence>) -> RegistryItem {
    RegistryItem { path: path.into(), value_name: value.map(Into::into), confidence: c, ..RegistryItem::default() }
}
fn task(name: &str, path: &str, c: Option<Confidence>) -> TaskItem {
    TaskItem { name: name.into(), path: path.into(), confidence: c, ..TaskItem::default() }
}
fn group<T>(items: Vec<T>) -> Group<T> {
    Group { ok: true, items, protected: None, excluded: None, truncated: false }
}
fn scan(files: Vec<FileItem>, keys: Vec<RegistryItem>, tasks: Vec<TaskItem>) -> ScanResult {
    ScanResult {
        files: group(files),
        registry_keys: group(keys),
        scheduled_tasks: group(tasks),
        ..ScanResult::default()
    }
}
use Confidence::{Certain, Likely, Possible};

fn tiered() -> ScanResult {
    scan(
        vec![file("a", Some(Certain)), file("b", Some(Likely)), file("c", Some(Possible))],
        vec![key("k0", None, Some(Possible)), key("k1", None, Some(Likely))],
        vec![task("t", r"\", Some(Certain))],
    )
}

#[test]
fn reads_an_items_tier_treating_an_untiered_one_as_likely() {
    assert_eq!(tier_of(Some(Certain)), Certain);
    assert_eq!(tier_of(Some(Possible)), Possible);
    assert_eq!(tier_of(None), Likely);
    assert!(has_tiers(&tiered()));
    assert!(!has_tiers(&scan(vec![file("x", None)], vec![], vec![])));
}

#[test]
fn ticks_certain_and_likely_items_and_never_possible_ones() {
    let keys: Vec<String> = preselect_keys(&tiered()).into_iter().collect();
    assert_eq!(keys, ["files:0", "files:1", "registryKeys:1", "scheduledTasks:0"]);
    assert_eq!(preselect_keys_in(&tiered(), &["scheduledTasks"]).into_iter().collect::<Vec<_>>(), ["scheduledTasks:0"]);
    let plain = scan(vec![file("x", None), file("y", None)], vec![key("k", None, None)], vec![]);
    assert_eq!(preselect_keys(&plain).into_iter().collect::<Vec<_>>(), ["files:0", "files:1", "registryKeys:0"]);
    let mut failed = tiered();
    failed.files.ok = false;
    assert!(!preselect_keys(&failed).iter().any(|k| k.starts_with("files:")));
}

#[test]
fn adds_up_what_the_scan_held_back() {
    let mut s = tiered();
    s.files.protected = Some(2);
    s.registry_keys.protected = Some(1);
    assert_eq!(protected_count(&s), 3);
    assert_eq!(protected_count(&ScanResult::default()), 0);
}

// --------------------------------------------------------------- merge

#[test]
fn combines_every_programs_findings_labelled_and_without_repeats() {
    let a = scan(
        vec![file("C:/A/one", Some(Likely))],
        vec![key(r"HKCU\A", None, Some(Likely))],
        vec![task("T", r"\", Some(Likely))],
    );
    let b = scan(vec![file("C:/B/two", Some(Likely)), file("c:/a/ONE", Some(Certain))], vec![], vec![]);
    let (merged, owners) = merge_leftovers(&[("App A".into(), a.clone()), ("App B".into(), b)]);
    assert_eq!(merged.files.items.iter().map(|i| i.path.as_str()).collect::<Vec<_>>(), ["C:/A/one", "C:/B/two"]);
    assert_eq!(merged.files.items[0].confidence, Some(Certain), "the surest tier wins");
    assert_eq!(owners["files:0"], "App A", "and keeps the first program's label");
    assert_eq!(owners["files:1"], "App B");
    assert_eq!(owners["registryKeys:0"], "App A");
    let (twice, _) = merge_leftovers(&[("App A".into(), a.clone()), ("App A2".into(), a)]);
    assert_eq!(
        (twice.files.items.len(), twice.registry_keys.items.len(), twice.scheduled_tasks.items.len()),
        (1, 1, 1)
    );
}

#[test]
fn keeps_values_of_one_key_and_tasks_of_one_folder_apart() {
    let s = scan(
        vec![],
        vec![
            key(r"HKCU\Run", Some("A"), Some(Likely)),
            key(r"HKCU\Run", Some("B"), Some(Likely)),
            key(r"HKCU\Run", None, Some(Likely)),
        ],
        vec![task("One", r"\", Some(Likely)), task("Two", r"\", Some(Likely))],
    );
    let (merged, _) = merge_leftovers(&[("X".into(), s)]);
    assert_eq!(merged.registry_keys.items.len(), 3);
    assert_eq!(merged.scheduled_tasks.items.len(), 2);
}

#[test]
fn marks_a_group_failed_when_any_scan_failed_and_adds_up_held_back_and_truncated() {
    let a = scan(vec![file("a", Some(Certain))], vec![key("k", None, None)], vec![]);
    let mut b = scan(vec![], vec![], vec![]);
    b.registry_keys.ok = false;
    b.files.protected = Some(3);
    b.files.truncated = true;
    let (merged, _) = merge_leftovers(&[("A".into(), a), ("B".into(), b)]);
    assert!(!merged.registry_keys.ok);
    assert_eq!(merged.registry_keys.items.len(), 1);
    assert_eq!(merged.files.protected, Some(3));
    assert!(merged.files.truncated);
    let (empty, owners) = merge_leftovers(&[]);
    assert!(empty.files.ok && empty.files.items.is_empty() && owners.is_empty());
}

// ------------------------------------------------- selection -> removal

#[test]
fn maps_the_reviews_group_index_keys_back_to_real_paths() {
    let s = scan(
        vec![file(r"C:\Dead", None), file(r"C:\Kept", None), file("", None)],
        vec![key(r"HKCU:\SOFTWARE\Dead", None, None), key(r"HKCU\Run", Some("Dead"), None)],
        vec![task("Updater", r"\Vendor\", None), task("", r"\", None)],
    );
    let selected: BTreeSet<String> =
        ["files:0", "files:2", "registryKeys:0", "registryKeys:1", "scheduledTasks:0", "scheduledTasks:1"]
            .map(String::from)
            .into();
    let (files, keys, tasks) = selection_to_removal(&s, &selected);
    assert_eq!(files, [r"C:\Dead"], "an item with no path is dropped");
    assert_eq!(
        keys,
        [
            RegistryTarget::Key(r"HKCU:\SOFTWARE\Dead".into()),
            RegistryTarget::Value { path: r"HKCU\Run".into(), value_name: "Dead".into() }
        ]
    );
    assert_eq!(tasks, [TaskRef { name: "Updater".into(), path: r"\Vendor\".into() }], "a task with no name is dropped");
    let none = selection_to_removal(&s, &BTreeSet::new());
    assert!(none.0.is_empty() && none.1.is_empty() && none.2.is_empty());
}

// ------------------------------------------------------ what was removed

#[test]
fn counts_a_removal_from_its_manifest_falling_back_for_one_without_counts() {
    let with = counts_of_manifest(&json!({ "files": [1, 2], "registryKeys": [1], "folderCount": 1, "fileCount": 140,
        "registryKeyCount": 1, "registryValueCount": 0, "totalSizeBytes": 500, "scheduledTasks": { "removed": [1] } }));
    assert_eq!(
        with,
        SummaryCounts {
            folder_count: 1,
            file_count: 140,
            registry_key_count: 1,
            registry_value_count: 0,
            task_count: 1,
            bytes: 500
        }
    );
    let old = counts_of_manifest(
        &json!({ "files": [{}, {}], "registryKeys": ["HKCU\\A", { "path": "HKCU\\Run", "valueName": "X" }] }),
    );
    assert_eq!(
        old,
        SummaryCounts {
            folder_count: 0,
            file_count: 2,
            registry_key_count: 1,
            registry_value_count: 1,
            task_count: 0,
            bytes: 0
        }
    );
    assert_eq!(item_total(&with), 142);
}

#[test]
fn adds_up_what_was_found_removed_and_freed_for_the_history() {
    let found = json!({ "files": { "items": [1, 2, 3] }, "registryKeys": { "items": [1] }, "scheduledTasks": { "items": [1] } });
    let fields = removal_fields_value(
        &json!({ "destination": "quarantine", "batchDir": "Q:\\b", "totalSizeBytes": 500, "files": [1, 2], "registryKeys": [1],
                 "folderCount": 1, "fileCount": 140, "registryKeyCount": 1, "registryValueCount": 0,
                 "scheduledTasks": { "removed": [1], "failed": [] }, "restorePoint": { "created": false, "reason": "turned off" } }),
        &found,
    );
    assert_eq!(
        fields,
        json!({ "leftoversFound": 5, "leftoversRemoved": 4, "bytesFreed": 500, "tasksRemoved": 1, "failedCount": 0, "outcome": "removed",
                "filesFound": 3, "registryKeysFound": 1, "tasksFound": 1,
                "folderCount": 1, "fileCount": 140, "registryKeyCount": 1, "registryValueCount": 0,
                "destination": "quarantine", "quarantineBatch": "Q:\\b", "restorePoint": { "created": false, "reason": "turned off" } })
    );
    let partial = removal_fields_value(
        &json!({ "failedFiles": [1], "failedRegistryKeys": [1], "scheduledTasks": { "failed": [1] } }),
        &found,
    );
    assert_eq!((partial["failedCount"].clone(), partial["outcome"].clone()), (json!(3), json!("partial")));
    let thin = removal_fields_value(&json!({}), &json!({}));
    assert_eq!(
        (thin["leftoversFound"].clone(), thin["leftoversRemoved"].clone(), thin["outcome"].clone()),
        (json!(0), json!(0), json!("removed"))
    );
}

// ---------------------------------------------------------------- undo

#[test]
fn the_quarantine_batch_to_bring_back_is_only_one_that_holds_something() {
    let m = |extra: serde_json::Value| {
        let mut base = json!({ "destination": "quarantine", "batchDir": "C:\\q\\1-thing", "files": [{ "originalPath": "x" }], "registryKeys": [] });
        base.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        base
    };
    assert_eq!(batch_dir_of_manifest(&m(json!({}))).as_deref(), Some(std::path::Path::new("C:\\q\\1-thing")));
    assert!(batch_dir_of_manifest(&m(json!({ "files": [], "registryKeys": ["HKCU\\Software\\Thing"] }))).is_some());
    assert!(batch_dir_of_manifest(&m(json!({ "destination": "recycle" }))).is_none());
    assert!(batch_dir_of_manifest(&m(json!({ "destination": "permanent" }))).is_none());
    assert!(batch_dir_of_manifest(&m(json!({ "files": [], "registryKeys": [] }))).is_none());
    assert!(batch_dir_of_manifest(&m(json!({ "batchDir": null }))).is_none());
    assert!(batch_dir_of_manifest(&json!(null)).is_none());
}

#[test]
fn restores_each_batch_in_order_and_says_which_were_gone_or_failed() {
    assert!(is_gone_error("ENOENT: no such file or directory"));
    assert!(is_gone_error("No quarantine batch found at \"x\"."));
    assert!(is_gone_error("The system cannot find the path specified. (os error 3)"));
    assert!(!is_gone_error("EPERM: operation not permitted"));
    let seen = std::cell::RefCell::new(Vec::new());
    let restore = |d: &str| {
        seen.borrow_mut().push(d.to_owned());
        match d {
            "gone" => Err("ENOENT: no such file".to_owned()),
            "locked" => Err("EPERM: operation not permitted".to_owned()),
            _ => Ok(()),
        }
    };
    let out = restore_batches(&["gone".into(), "b".into(), "locked".into()], &restore);
    assert_eq!(*seen.borrow(), ["gone", "b", "locked"]);
    assert_eq!(out.restored, ["b"]);
    assert_eq!(out.gone, ["gone"]);
    assert_eq!(out.failed, [("locked".to_owned(), "EPERM: operation not permitted".to_owned())]);
    let nothing = restore_batches(&[], &|_| panic!("restored"));
    assert!(nothing.restored.is_empty() && nothing.gone.is_empty() && nothing.failed.is_empty());
}

// -------------------------------------------------------------- summary

#[test]
fn splits_a_size_into_figure_and_unit_and_waits_thirty_seconds() {
    assert_eq!(split_size("1.4 GB"), ("1.4".to_owned(), "GB".to_owned()));
    assert_eq!(split_size("12"), ("12".to_owned(), String::new()));
    assert_eq!(STALL, std::time::Duration::from_secs(30));
}
