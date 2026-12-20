//! Install traces as a file: `installTraceFile.test.js`. Everything an
//! imported file says is somebody else's text, so most of this is what is
//! refused.
#![cfg(windows)]

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use prune_core::monitor::tracefile::{
    FORMAT, MAX_BYTES, MAX_TRACES_PER_FILE, VERSION, build_trace_file, import_trace_file, is_local_path,
    parse_trace_file, relink_trace, sanitize_trace, trace_fingerprint,
};
use prune_core::monitor::traces::{Store, Trace, new_trace_id};
use prune_core::programs::model::Program;
use serde_json::{Value, json};

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn dir(tag: &str) -> Dir {
    static N: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "PruneTest-tf-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    Dir(p)
}

const KEY: &str = r"HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Acme";
const PS_KEY: &str = r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Acme";

/// A trace exactly as the monitor writes one.
fn trace() -> Value {
    json!({
        "id": new_trace_id(), "version": 1, "createdAt": 1700000000000u64, "durationMs": 42000,
        "installer": r"C:\dl\acme-setup.exe",
        "program": { "name": "Acme", "publisher": "Acme Inc", "version": "1.0",
            "installLocation": r"C:\Program Files\Acme",
            "uninstallString": r#""C:\Program Files\Acme\uninstall.exe""#, "key": KEY, "registryKey": PS_KEY },
        "alsoInstalled": ["Acme Runtime"],
        "files": [
            { "path": r"C:\Program Files\Acme", "isDirectory": true, "sizeBytes": 1024 },
            { "path": r"C:\Users\Pat\AppData\Roaming\Acme\settings.ini", "isDirectory": false, "sizeBytes": 12 }
        ],
        "modifiedFileCount": 3,
        "registry": [
            { "path": KEY },
            { "path": r"HKEY_CURRENT_USER\SOFTWARE\Microsoft\Windows\CurrentVersion\Run", "valueName": "Acme" }
        ],
        "services": [{ "name": "AcmeSvc", "pathName": r"C:\Program Files\Acme\svc.exe" }],
        "tasks": [{ "name": "Acme Update", "path": "\\" }],
        "partial": false
    })
}
fn with(mut t: Value, patch: Value) -> Value {
    for (k, v) in patch.as_object().unwrap() {
        t[k] = v.clone();
    }
    t
}
fn without_id(mut t: Value) -> Value {
    t.as_object_mut().unwrap().remove("id");
    t
}
fn as_value(t: &Trace) -> Value {
    let mut v = serde_json::to_value(t).unwrap();
    v.as_object_mut().unwrap().remove("id");
    v
}
fn file_of(traces: &[Value]) -> String {
    json!({ "format": FORMAT, "version": VERSION, "exportedAt": "2026-10-24T00:00:00.000Z", "pruneVersion": "3.1.0", "traces": traces }).to_string()
}
fn code_of(text: &str) -> &'static str {
    match parse_trace_file(text) {
        Ok(_) => "",
        Err(e) => e.code,
    }
}
fn program(name: &str, publisher: &str, key: &str) -> Program {
    Program { name: name.into(), publisher: publisher.into(), registry_key: Some(key.into()), ..Program::default() }
}
fn acme_here() -> Vec<Program> {
    vec![program("Acme", "Acme Inc", PS_KEY)]
}
fn save(store: &Store, t: &Value) -> Trace {
    let mut t: Trace = serde_json::from_value(t.clone()).unwrap();
    store.save(&t).unwrap();
    t.imported_at = None;
    t
}

// ------------------------------------------------------- the file as a whole

#[test]
fn reads_a_file_this_prune_wrote_a_leading_bom_and_all() {
    assert_eq!(parse_trace_file(&file_of(&[trace()])).unwrap().len(), 1);
    assert!(parse_trace_file(&format!("\u{feff}{}", file_of(&[]))).unwrap().is_empty());
}

#[test]
fn refuses_malformed_json_and_empty_files() {
    assert_eq!(code_of(r#"{"format": "prune-install-traces", "#), "notJson");
    assert_eq!(code_of("not json at all"), "notJson");
    assert_eq!(code_of(""), "notTraceFile");
    assert_eq!(code_of("   "), "notTraceFile");
}

#[test]
fn refuses_a_file_without_the_header_or_with_another_formats() {
    let head = |patch: Value| {
        let mut h = json!({ "format": FORMAT, "version": 1, "traces": [] });
        for (k, v) in patch.as_object().unwrap() {
            h[k] = v.clone();
        }
        h.to_string()
    };
    assert_eq!(code_of(&json!([trace()]).to_string()), "notTraceFile");
    assert_eq!(code_of(&json!({ "traces": [trace()] }).to_string()), "notTraceFile");
    for patch in [
        json!({"format": "something-else"}),
        json!({"version": "1"}),
        json!({"version": 0}),
        json!({"version": 1.5}),
        json!({"traces": {"not": "a list"}}),
    ] {
        assert_eq!(code_of(&head(patch.clone())), "notTraceFile", "{patch}");
    }
    assert_eq!(code_of("null"), "notTraceFile");
}

#[test]
fn says_so_when_a_newer_prune_wrote_the_file() {
    assert_eq!(code_of(&json!({"format": FORMAT, "version": VERSION + 1, "traces": []}).to_string()), "newerVersion");
}

#[test]
fn refuses_an_oversized_file_before_parsing_it_and_one_with_too_many_traces() {
    let padding = " ".repeat(MAX_BYTES);
    assert_eq!(code_of(&format!("{}{padding}", file_of(&[]))), "tooLarge");
    let many: Vec<Value> = (0..=MAX_TRACES_PER_FILE).map(|_| json!(0)).collect();
    assert_eq!(code_of(&file_of(&many)), "tooMany");
}

// ---------------------------------------------------------------- one trace

#[test]
fn keeps_exactly_what_the_monitor_writes_without_the_id() {
    let t = trace();
    assert_eq!(as_value(&sanitize_trace(&t).unwrap()), without_id(t));
}

#[test]
fn strips_fields_nobody_writes_at_every_level() {
    let t = trace();
    let mut dirty = t.clone();
    dirty["importedAt"] = json!(1);
    dirty["extra"] = json!("x");
    dirty["program"]["extra"] = json!("x");
    dirty["files"][0]["run"] = json!("calc.exe");
    dirty["registry"][0]["data"] = json!("x");
    dirty["services"][0]["startType"] = json!("auto");
    dirty["tasks"][0]["action"] = json!("x");
    let clean = sanitize_trace(&dirty).unwrap();
    assert_eq!(clean.imported_at, None);
    assert_eq!(as_value(&clean), without_id(t));
}

#[test]
fn accepts_a_portable_install_and_a_directory_whose_size_is_unknown() {
    let t = with(
        trace(),
        json!({ "program": null, "files": [{ "path": r"D:\Tools\Thing", "isDirectory": true, "sizeBytes": null }] }),
    );
    let clean = sanitize_trace(&t).unwrap();
    assert!(clean.program.is_none());
    assert_eq!(clean.files[0].size_bytes, None);
}

#[test]
fn rejects_a_trace_with_a_field_of_the_wrong_type_or_a_missing_one() {
    let mut bad: Vec<Value> = vec![
        Value::Null,
        json!("x"),
        json!([]),
        with(trace(), json!({ "version": 2 })),
        with(trace(), json!({ "version": "1" })),
        with(trace(), json!({ "createdAt": "yesterday" })),
        with(trace(), json!({ "createdAt": -1 })),
        with(trace(), json!({ "installer": 5 })),
        with(trace(), json!({ "partial": "no" })),
        with(trace(), json!({ "files": r"C:\x" })),
        with(trace(), json!({ "files": [{ "path": r"C:\x" }] })),
        with(trace(), json!({ "registry": [{}] })),
        with(trace(), json!({ "services": [{ "pathName": "x" }] })),
        with(trace(), json!({ "tasks": [{ "name": "T", "path": "no-leading-backslash" }] })),
        with(trace(), json!({ "alsoInstalled": [5] })),
        with(trace(), json!({ "program": { "name": "Acme" } })),
        with(trace(), json!({ "program": "Acme" })),
    ];
    let mut no_duration = trace();
    no_duration.as_object_mut().unwrap().remove("durationMs");
    bad.push(no_duration);
    for raw in bad {
        assert!(sanitize_trace(&raw).is_none(), "{}", raw.to_string().chars().take(80).collect::<String>());
    }
}

#[test]
fn every_path_is_a_local_absolute_path_that_does_not_climb() {
    let long = format!(r"C:\{}", "a".repeat(5000));
    for path in [
        r"..\..\Windows",
        r"C:\Program Files\..\Windows",
        r"C:\a\.\b",
        r"relative\path",
        r"\\server\share\x",
        r"\\?\C:\x",
        r"C:\",
        "C:",
        r"C:\a\\b",
        "C:/Windows",
        "C:\\a\u{0}b",
        r"C:\a:stream",
        "C:\\a\nb",
        long.as_str(),
    ] {
        assert!(!is_local_path(path), "{path:?}");
        let t = with(trace(), json!({ "files": [{ "path": path, "isDirectory": true, "sizeBytes": 1 }] }));
        assert!(sanitize_trace(&t).is_none(), "{path:?}");
    }
    for path in [r"C:\Program Files\Acme", r"d:\Games\Thing\", r"C:\Users\Pat\AppData\Local\Acme Co. (x86)\a.b"] {
        assert!(is_local_path(path), "{path}");
    }
}

#[test]
fn registry_paths_are_the_two_hives_an_installer_writes_to() {
    for path in [
        r"HKEY_CLASSES_ROOT\x",
        r"HKLM\SOFTWARE\x",
        r"Registry::HKEY_LOCAL_MACHINE\x",
        r"HKEY_LOCAL_MACHINE\",
        "HKEY_LOCAL_MACHINE",
    ] {
        assert!(sanitize_trace(&with(trace(), json!({ "registry": [{ "path": path }] }))).is_none(), "{path}");
    }
    let mut t = trace();
    t["program"]["key"] = json!(r"HKEY_USERS\x");
    assert!(sanitize_trace(&t).is_none());
    let mut t = trace();
    t["program"]["registryKey"] = json!(r"C:\x");
    assert!(sanitize_trace(&t).is_none());
}

#[test]
fn every_string_and_every_list_is_bounded() {
    let big = "x".repeat(5000);
    let mut t = trace();
    t["program"]["name"] = json!(big);
    assert!(sanitize_trace(&t).is_none());
    let mut t = trace();
    t["program"]["name"] = json!("");
    assert!(sanitize_trace(&t).is_none());
    assert!(sanitize_trace(&with(trace(), json!({ "alsoInstalled": [big.clone()] }))).is_none());
    assert!(sanitize_trace(&with(trace(), json!({ "installer": "x".repeat(10_000) }))).is_none());
    assert!(
        sanitize_trace(&with(trace(), json!({ "services": [{ "name": "S", "pathName": "x".repeat(10_000) }] })))
            .is_none()
    );
    let many: Vec<Value> = (0..5001).map(|_| json!({ "path": r"C:\a", "isDirectory": true, "sizeBytes": 1 })).collect();
    assert!(sanitize_trace(&with(trace(), json!({ "files": many }))).is_none());
}

// ----------------------------------------------------------------- relinking

fn clean(t: Value) -> Trace {
    sanitize_trace(&t).unwrap()
}

#[test]
fn a_trace_whose_key_is_installed_here_is_left_as_it_is() {
    let t = clean(trace());
    let here =
        [program("Renamed", "", r"HKEY_LOCAL_MACHINE\software\microsoft\windows\currentversion\uninstall\ACME\")];
    let (out, installed) = relink_trace(t.clone(), &here);
    assert_eq!((out, installed), (t, Some(true)));
}

#[test]
fn a_trace_moves_to_this_pcs_key_when_the_program_is_filed_under_another() {
    let t = clean(trace());
    let here = r"HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{ABC}";
    let (linked, installed) = relink_trace(t.clone(), &[program(" acme ", "Acme Inc", here)]);
    assert_eq!(installed, Some(true));
    let p = linked.program.as_ref().unwrap();
    assert_eq!(p.registry_key.as_deref(), Some(here));
    assert_eq!(p.key, r"HKEY_CURRENT_USER\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{ABC}");
    // The entry that named the old key now names the new one; the Run value is untouched.
    assert_eq!(linked.registry[0].path, p.key);
    assert_eq!(linked.registry[1], t.registry[1]);
}

#[test]
fn the_publisher_only_settles_an_ambiguous_name_and_nothing_is_guessed() {
    let t = clean(trace());
    let two = [program("Acme", "Other", r"HKLM:\SOFTWARE\U\A1"), program("Acme", "Acme Inc", r"HKLM:\SOFTWARE\U\A2")];
    let (linked, _) = relink_trace(t.clone(), &two);
    assert_eq!(linked.program.unwrap().registry_key.as_deref(), Some(r"HKLM:\SOFTWARE\U\A2"));
    let twins = [two[1].clone(), program("Acme", "Acme Inc", r"HKLM:\SOFTWARE\U\A3")];
    assert_eq!(relink_trace(t.clone(), &twins), (t, Some(false)));
}

#[test]
fn a_program_not_installed_here_is_said_so_and_a_portable_trace_has_none() {
    let t = clean(trace());
    assert_eq!(relink_trace(t.clone(), &[program("Other", "", r"HKLM:\SOFTWARE\U\Other")]), (t.clone(), Some(false)));
    assert_eq!(relink_trace(t.clone(), &[]), (t, Some(false)));
    let portable = clean(with(trace(), json!({ "program": null })));
    assert_eq!(relink_trace(portable.clone(), &acme_here()), (portable, None));
}

// -------------------------------------------------------------- fingerprints

#[test]
fn the_same_install_has_one_fingerprint_whatever_its_id_time_order_case_or_key() {
    let t = trace();
    let mut same = with(trace(), json!({ "createdAt": 1, "durationMs": 1, "installer": r"E:\elsewhere.exe" }));
    same["files"] = json!([
        { "path": r"C:\USERS\PAT\APPDATA\ROAMING\ACME\SETTINGS.INI", "isDirectory": false, "sizeBytes": 12 },
        { "path": r"C:\PROGRAM FILES\ACME", "isDirectory": true, "sizeBytes": 1024 }
    ]);
    same["program"]["key"] = json!(r"HKEY_CURRENT_USER\X\{ABC}");
    same["program"]["registryKey"] = json!(r"HKCU:\X\{ABC}");
    same["registry"] = json!([{ "path": r"HKEY_CURRENT_USER\X\{ABC}" }, t["registry"][1].clone()]);
    assert_eq!(trace_fingerprint(&clean(same)), trace_fingerprint(&clean(t)));
}

#[test]
fn different_programs_or_recordings_have_different_fingerprints() {
    let base = trace_fingerprint(&clean(trace()));
    let mut v2 = trace();
    v2["program"]["version"] = json!("2.0");
    assert_ne!(trace_fingerprint(&clean(v2)), base);
    assert_ne!(trace_fingerprint(&clean(with(trace(), json!({ "files": [] })))), base);
    assert_ne!(trace_fingerprint(&clean(with(trace(), json!({ "tasks": [] })))), base);
}

// ------------------------------------------------------------ export, import

#[test]
fn exports_every_trace_or_one_with_the_header() {
    let d = dir("exp");
    let store = Store { root: d.0.join("s") };
    let a = save(&store, &with(trace(), json!({ "createdAt": 1 })));
    let mut bt = with(trace(), json!({ "createdAt": 2 }));
    bt["program"]["name"] = json!("Beta");
    let b = save(&store, &bt);
    let all = build_trace_file(&store, None, 1_792_800_000_000, "4.0.0").unwrap();
    assert_eq!(all["format"], "prune-install-traces");
    assert_eq!(all["version"], 1);
    assert_eq!(all["pruneVersion"], "4.0.0");
    assert!(all["exportedAt"].as_str().unwrap().ends_with("Z"));
    assert_eq!(all["traces"], json!([as_value(&b), as_value(&a)]));
    let one = build_trace_file(&store, Some(&a.id), 0, "4.0.0").unwrap();
    assert_eq!(one["traces"], json!([as_value(&a)]));
    assert!(build_trace_file(&store, Some(&new_trace_id()), 0, "4.0.0").is_none());
    assert!(build_trace_file(&store, Some(r"..\x"), 0, "4.0.0").is_none());
}

#[test]
fn the_export_date_is_javascripts_iso_string() {
    use prune_core::monitor::tracefile::iso8601;
    assert_eq!(iso8601(0), "1970-01-01T00:00:00.000Z");
    assert_eq!(iso8601(1_729_728_000_000), "2024-10-24T00:00:00.000Z");
    assert_eq!(iso8601(951_827_696_789), "2000-02-29T12:34:56.789Z");
}

#[test]
fn what_is_exported_imports_back_into_an_empty_store_as_the_same_traces() {
    let d = dir("rt");
    let from = Store { root: d.0.join("from") };
    let a = save(&from, &trace());
    let portable = with(
        trace(),
        json!({ "program": null, "files": [{ "path": r"D:\Portable", "isDirectory": true, "sizeBytes": 9 }], "registry": [], "services": [], "tasks": [], "alsoInstalled": [] }),
    );
    let b = save(&from, &portable);
    let text = build_trace_file(&from, None, 0, "4.0.0").unwrap().to_string();

    let fresh = Store { root: d.0.join("fresh") };
    let summary = import_trace_file(&text, &fresh, Some(&acme_here()), 5).unwrap();
    assert_eq!((summary.imported, summary.skipped, summary.rejected, summary.not_installed), (2, 0, 0, Some(0)));
    let listed = fresh.list();
    assert_eq!(listed.len(), 2);
    for item in listed {
        assert!(prune_core::leftovers::traces::is_trace_id(&item.id));
        assert!(item.id != a.id && item.id != b.id);
        assert_eq!(item.imported_at, Some(5));
        let stored = fresh.get(&item.id).unwrap();
        let original = if stored.program.is_some() { &a } else { &b };
        let mut s = as_value(&stored);
        s.as_object_mut().unwrap().remove("importedAt");
        assert_eq!(s, as_value(original));
    }
}

#[test]
fn duplicates_of_what_is_here_and_of_what_came_earlier_in_the_file_are_skipped_and_counted() {
    let d = dir("dup");
    let store = Store { root: d.0.join("s") };
    let a = save(&store, &trace());
    let mut twin = serde_json::to_value(&a).unwrap();
    twin["id"] = json!("ffffffffffffffff");
    twin["createdAt"] = json!(99);
    let mut other = trace();
    other["program"]["name"] = json!("Other");
    other["program"]["key"] = json!(r"HKEY_LOCAL_MACHINE\SOFTWARE\U\Other");
    other["program"]["registryKey"] = json!(r"HKLM:\SOFTWARE\U\Other");
    let again = with(other.clone(), json!({ "createdAt": 3 }));
    let s = import_trace_file(&file_of(&[twin.clone(), other.clone(), again]), &store, Some(&acme_here()), 5).unwrap();
    assert_eq!((s.imported, s.skipped, s.rejected, s.not_installed), (1, 2, 0, Some(1)));
    assert_eq!(store.list().len(), 2);
    // Importing the same file again changes nothing.
    let s = import_trace_file(&file_of(&[twin, other]), &store, Some(&acme_here()), 5).unwrap();
    assert_eq!((s.imported, s.skipped, s.rejected, s.not_installed), (0, 2, 0, Some(0)));
    assert_eq!(store.list().len(), 2);
}

#[test]
fn counts_the_traces_that_do_not_pass_and_imports_the_rest() {
    let d = dir("rej");
    let store = Store { root: d.0.join("s") };
    let escape =
        with(trace(), json!({ "files": [{ "path": r"..\..\boot.ini", "isDirectory": false, "sizeBytes": 1 }] }));
    let s = import_trace_file(
        &file_of(&[trace(), json!({ "version": 1 }), json!("x"), Value::Null, escape]),
        &store,
        Some(&acme_here()),
        5,
    )
    .unwrap();
    assert_eq!((s.imported, s.skipped, s.rejected, s.not_installed), (1, 0, 4, Some(0)));
}

#[test]
fn never_uses_the_id_in_the_file_so_a_path_like_id_names_nothing() {
    let d = dir("id");
    let store = Store { root: d.0.join("store") };
    let ids = [r"..\..\victim", "../victim", r"C:\Windows\win", "victim", "aaaaaaaaaaaaaaaa"];
    let traces: Vec<Value> = ids
        .iter()
        .enumerate()
        .map(|(i, id)| {
            let mut t = trace();
            t["id"] = json!(id);
            t["program"]["name"] = json!(format!("P{i}"));
            t
        })
        .collect();
    let s = import_trace_file(&file_of(&traces), &store, Some(&acme_here()), 5).unwrap();
    assert_eq!(s.imported, ids.len());
    assert!(!d.0.join("victim.json").exists());
    let names: Vec<String> =
        fs::read_dir(&store.root).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    assert_eq!(names.len(), ids.len());
    for n in &names {
        assert!(n.len() == 21 && n.ends_with(".json") && n[..16].bytes().all(|b| b.is_ascii_hexdigit()), "{n}");
    }
    assert!(!names.contains(&"aaaaaaaaaaaaaaaa.json".to_owned()));
}

#[test]
fn imported_traces_are_relinked_to_this_pcs_programs_and_the_missing_ones_counted() {
    let d = dir("link");
    let store = Store { root: d.0.join("s") };
    let elsewhere = r"HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\AcmeUser";
    let mut gone = trace();
    gone["program"]["name"] = json!("Gone");
    let programs = [program("Acme", "Acme Inc", elsewhere)];
    let s = import_trace_file(&file_of(&[trace(), gone]), &store, Some(&programs), 5).unwrap();
    assert_eq!((s.imported, s.not_installed), (2, Some(1)));
    let listed = store.list();
    assert_eq!(
        listed.iter().find(|t| t.program_name.as_deref() == Some("Acme")).unwrap().registry_key.as_deref(),
        Some(elsewhere)
    );
    // Kept, with the key it was recorded under.
    assert_eq!(
        listed.iter().find(|t| t.program_name.as_deref() == Some("Gone")).unwrap().registry_key.as_deref(),
        Some(PS_KEY)
    );
}

#[test]
fn still_imports_when_the_program_list_cannot_be_read_without_claiming_what_is_installed() {
    let d = dir("nolist");
    let store = Store { root: d.0.join("s") };
    let s = import_trace_file(&file_of(&[trace()]), &store, None, 5).unwrap();
    assert_eq!((s.imported, s.skipped, s.rejected, s.not_installed), (1, 0, 0, None));
}

#[test]
fn a_file_that_is_not_one_saves_nothing_and_says_why() {
    let d = dir("bad");
    let store = Store { root: d.0.join("s") };
    assert_eq!(import_trace_file("{nope", &store, Some(&acme_here()), 5).unwrap_err().code, "notJson");
    let wrong = json!({ "format": "x", "version": 1, "traces": [trace()] }).to_string();
    assert_eq!(import_trace_file(&wrong, &store, Some(&acme_here()), 5).unwrap_err().code, "notTraceFile");
    assert!(store.list().is_empty());
}

#[test]
fn files_in_the_store_that_are_not_traces_do_not_get_in_the_way_of_finding_duplicates() {
    let d = dir("junk");
    let store = Store { root: d.0.join("s") };
    fs::create_dir_all(&store.root).unwrap();
    fs::write(store.root.join("bad.json"), "{not json").unwrap();
    fs::write(store.root.join("0123456789abcdef.json"), "{not json").unwrap();
    let s = import_trace_file(&file_of(&[trace()]), &store, Some(&acme_here()), 5).unwrap();
    assert_eq!(s.imported, 1);
}
