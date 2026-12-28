//! The install monitor's pictures of the machine: `installSnapshot.test.js`
//! and `installTraces.test.js`. File walks use temp folders; nothing reads the
//! real machine.
#![cfg(windows)]

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use prune_core::monitor::files::{Limits, Root, capture_files, diff_files, monitor_file_roots};
use prune_core::monitor::snapshot::{
    RunValue, ServiceEntry, SystemState, TaskEntry, UninstallEntry, choose_program, diff_state,
};
use prune_core::monitor::traces::{Store, Trace, TraceFile, TraceProgram, new_trace_id};
use prune_core::programs::protection::Env;

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn dir(tag: &str) -> Dir {
    static N: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "PruneTest-mon-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    Dir(p)
}
fn put(base: &Path, parts: &[&str], bytes: &[u8]) -> PathBuf {
    let mut p = base.to_path_buf();
    p.extend(parts);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, bytes).unwrap();
    p
}
fn roots(base: &Path) -> Vec<Root> {
    vec![Root { path: base.join("root"), depth: 4, shortcuts: false }]
}
fn paths(diff: &prune_core::monitor::files::FileDiff) -> Vec<String> {
    diff.added.iter().map(|a| a.path.clone()).collect()
}

// ---------------------------------------------------------- the file listing

#[test]
fn a_new_folder_is_collapsed_to_its_top_most_new_directory() {
    let d = dir("new");
    put(&d.0, &["root", "Existing", "old.txt"], b"x");
    let before = capture_files(&roots(&d.0), &Limits::default());
    put(&d.0, &["root", "NewVendor", "App", "app.exe"], b"12345");
    put(&d.0, &["root", "NewVendor", "App", "lib", "a.dll"], b"123");
    let diff = diff_files(&before, &roots(&d.0), &Limits::default());
    assert_eq!(paths(&diff), [d.0.join("root").join("NewVendor").display().to_string()]);
    assert!(diff.added[0].is_directory);
    assert_eq!(diff.added[0].size_bytes, Some(8));
}

#[test]
fn a_new_file_inside_an_existing_folder_is_kept_as_a_file() {
    let d = dir("file");
    put(&d.0, &["root", "Existing", "old.txt"], b"x");
    let before = capture_files(&roots(&d.0), &Limits::default());
    let added = put(&d.0, &["root", "Existing", "fresh.cfg"], b"y");
    let diff = diff_files(&before, &roots(&d.0), &Limits::default());
    assert_eq!(paths(&diff), [added.display().to_string()]);
    assert!(!diff.added[0].is_directory);
}

#[test]
fn a_changed_file_is_counted_and_not_listed() {
    let d = dir("changed");
    let file = put(&d.0, &["root", "Existing", "old.txt"], b"x");
    let before = capture_files(&roots(&d.0), &Limits::default());
    fs::write(&file, "much longer content than before").unwrap();
    let diff = diff_files(&before, &roots(&d.0), &Limits::default());
    assert!(diff.added.is_empty());
    assert_eq!(diff.modified, 1);
}

#[test]
fn nothing_changed_reports_nothing() {
    let d = dir("same");
    put(&d.0, &["root", "A", "a.txt"], b"a");
    let before = capture_files(&roots(&d.0), &Limits::default());
    let diff = diff_files(&before, &roots(&d.0), &Limits::default());
    assert!(diff.added.is_empty());
    assert_eq!(diff.modified, 0);
    assert!(!diff.truncated);
}

#[test]
fn folders_that_churn_on_their_own_are_left_out() {
    let d = dir("churn");
    let before = capture_files(&roots(&d.0), &Limits::default());
    put(&d.0, &["root", "Temp", "x.tmp"], b"1");
    put(&d.0, &["root", "Microsoft", "Windows", "x.dat"], b"1");
    put(&d.0, &["root", "Packages", "p.dat"], b"1");
    put(&d.0, &["root", "CrashDumps", "d.dmp"], b"1");
    put(&d.0, &["root", "RealProgram", "p.exe"], b"1");
    let diff = diff_files(&before, &roots(&d.0), &Limits::default());
    assert_eq!(paths(&diff), [d.0.join("root").join("RealProgram").display().to_string()]);
}

#[test]
fn prunes_own_folder_is_never_part_of_a_programs_record() {
    let d = dir("own");
    put(&d.0, &["root", "Prune", "settings.json"], b"{}");
    let before = capture_files(&roots(&d.0), &Limits::default());
    // Prune writes here itself while the installer runs.
    put(&d.0, &["root", "Prune", "folder-sizes.json"], b"{}");
    put(&d.0, &["root", "Prune", "quarantine", "x.bin"], b"x");
    let acme = put(&d.0, &["root", "Acme", "Prune", "tool.exe"], b"x");
    let after = diff_files(&before, &roots(&d.0), &Limits::default());
    assert_eq!(paths(&after), [acme.parent().unwrap().parent().unwrap().display().to_string()]);
}

#[test]
fn a_new_folder_buried_deeper_than_a_program_would_put_one_is_not_reported() {
    let d = dir("deep");
    put(&d.0, &["root", "Existing", "Deep", "Deeper", "Deepest", "x.txt"], b"1");
    let deep = vec![Root { path: d.0.join("root"), depth: 6, shortcuts: false }];
    let before = capture_files(&deep, &Limits::default());
    put(&d.0, &["root", "Existing", "Deep", "Deeper", "Deepest", "NewCache", "c.bin"], b"1");
    let diff = diff_files(&before, &deep, &Limits::default());
    assert!(diff.added.is_empty());
}

#[test]
fn a_walk_that_ran_out_of_budget_says_so() {
    let d = dir("budget");
    for i in 0..6 {
        put(&d.0, &["root", &format!("d{i}"), "f.txt"], b"1");
    }
    let before = capture_files(&roots(&d.0), &Limits { max_entries: 3, ..Limits::default() });
    assert!(before.truncated);
    // A diff against a truncated picture is partial too.
    let diff = diff_files(&before, &roots(&d.0), &Limits::default());
    assert!(diff.truncated);
}

#[test]
fn the_number_of_additions_kept_is_capped() {
    let d = dir("cap");
    let before = capture_files(&roots(&d.0), &Limits::default());
    for i in 0..12 {
        put(&d.0, &["root", &format!("n{i}"), "f.txt"], b"1");
    }
    let diff = diff_files(&before, &roots(&d.0), &Limits { max_added: 5, ..Limits::default() });
    assert_eq!(diff.added.len(), 5);
    assert!(diff.added_truncated);
}

#[test]
fn a_root_that_does_not_exist_is_skipped() {
    let d = dir("noroot");
    let missing = vec![Root { path: d.0.join("nope"), depth: 3, shortcuts: false }];
    assert!(capture_files(&missing, &Limits::default()).map.is_empty());
}

#[test]
fn the_roots_cover_the_places_an_installer_writes_to() {
    let env = Env {
        program_files: Some(r"C:\Program Files".into()),
        program_files_x86: Some(r"C:\Program Files (x86)".into()),
        program_data: Some(r"C:\ProgramData".into()),
        local_app_data: Some(r"C:\Users\me\AppData\Local".into()),
        app_data: Some(r"C:\Users\me\AppData\Roaming".into()),
        ..Env::default()
    };
    let roots = monitor_file_roots(&env);
    let has = |p: &str| roots.iter().any(|r| r.path == Path::new(p));
    for p in [
        r"C:\Program Files",
        r"C:\Program Files (x86)",
        r"C:\ProgramData",
        r"C:\Users\me\AppData\Local",
        r"C:\Users\me\AppData\Roaming",
        r"C:\Users\me\AppData\Roaming\Microsoft\Windows\Start Menu",
        r"C:\ProgramData\Microsoft\Windows\Start Menu",
    ] {
        assert!(has(p), "{p}");
    }
    assert_eq!(roots.iter().filter(|r| r.shortcuts).count(), 2);
    // Two variables naming one folder are one root.
    let same = Env { program_files: Some(r"C:\PF".into()), program_files_x86: Some(r"c:\pf".into()), ..Env::default() };
    assert_eq!(monitor_file_roots(&same).len(), 1);
}

// ------------------------------------------------------------ the system state

fn before() -> SystemState {
    SystemState {
        uninstall: vec![UninstallEntry { key: r"HKLM\U\Old".into(), name: "Old Program".into(), ..Default::default() }],
        run: vec![RunValue { key: r"HKCU\Run".into(), value_name: "OldRun".into(), data: "old.exe".into() }],
        services: vec![ServiceEntry { name: "OldSvc".into(), path_name: "old.exe".into() }],
        tasks: vec![TaskEntry { name: "OldTask".into(), path: r"\".into() }],
    }
}

#[test]
fn only_what_is_new_and_a_changed_startup_command_counts_as_new() {
    let b = before();
    let mut after = b.clone();
    after.uninstall.push(UninstallEntry {
        key: r"HKLM\U\New".into(),
        name: "New Program".into(),
        ..Default::default()
    });
    after.run = vec![
        RunValue { key: r"HKCU\Run".into(), value_name: "OldRun".into(), data: "old2.exe".into() },
        RunValue { key: r"HKCU\Run".into(), value_name: "NewRun".into(), data: "new.exe".into() },
    ];
    after.services.push(ServiceEntry { name: "NewSvc".into(), path_name: "new.exe".into() });
    after.tasks.push(TaskEntry { name: "NewTask".into(), path: r"\V\".into() });
    let d = diff_state(&b, &after);
    assert_eq!(d.uninstall.iter().map(|u| u.key.as_str()).collect::<Vec<_>>(), [r"HKLM\U\New"]);
    let mut run: Vec<&str> = d.run.iter().map(|r| r.value_name.as_str()).collect();
    run.sort();
    assert_eq!(run, ["NewRun", "OldRun"]);
    assert_eq!(d.services.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), ["NewSvc"]);
    assert_eq!(d.tasks.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), ["NewTask"]);
}

#[test]
fn keys_compare_case_insensitively_and_identical_states_differ_by_nothing() {
    let b = before();
    let mut after = b.clone();
    after.uninstall[0].key = r"hklm\u\old".into();
    assert!(diff_state(&b, &after).uninstall.is_empty());
    let same = diff_state(&b, &b);
    assert!(same.uninstall.is_empty() && same.run.is_empty() && same.services.is_empty() && same.tasks.is_empty());
    let empty = diff_state(&SystemState::default(), &SystemState::default());
    assert!(empty.uninstall.is_empty());
}

fn entry(key: &str, name: &str, size: Option<u64>) -> UninstallEntry {
    UninstallEntry { key: key.into(), name: name.into(), estimated_size: size, ..Default::default() }
}

#[test]
fn no_new_entry_means_a_portable_program() {
    assert_eq!(choose_program(&[], r"C:\setup.exe"), None);
    assert_eq!(choose_program(&[entry("K", "", None)], r"C:\a.exe"), None, "no display name is no candidate");
}

#[test]
fn the_one_entry_there_is_is_the_program() {
    let chosen = choose_program(&[entry(r"HKLM\U\A", "Acme", None)], r"C:\dl\acme-setup.exe").unwrap();
    assert_eq!(chosen.program.name, "Acme");
    assert!(chosen.others.is_empty());
}

#[test]
fn the_entry_that_looks_like_the_installer_wins_when_several_appeared() {
    let chosen = choose_program(
        &[
            entry("K1", "Microsoft Visual C++ 2015 Redistributable", None),
            entry("K2", "Acme Studio", Some(10)),
            entry("K3", "Some Runtime", Some(999_999)),
        ],
        r"C:\dl\AcmeStudio_setup.exe",
    )
    .unwrap();
    assert_eq!(chosen.program.name, "Acme Studio");
    let mut others: Vec<String> = chosen.others.iter().map(|o| o.name.clone()).collect();
    others.sort();
    assert_eq!(others, ["Microsoft Visual C++ 2015 Redistributable", "Some Runtime"]);
}

#[test]
fn otherwise_the_biggest_wins_and_system_components_are_ignored() {
    let hidden = UninstallEntry { system_component: true, ..entry("K1", "Hidden", Some(9_999_999)) };
    let chosen = choose_program(
        &[hidden, entry("K2", "Small", Some(5)), entry("K3", "Large", Some(500))],
        r"C:\dl\installer.exe",
    )
    .unwrap();
    assert_eq!(chosen.program.name, "Large");
}

// ------------------------------------------------------------- the trace store

fn trace(id: &str, at: u64, name: &str) -> Trace {
    Trace {
        id: id.into(),
        version: 1,
        created_at: at,
        installer: r"C:\dl\setup.exe".into(),
        program: Some(TraceProgram { name: name.into(), key: r"HKEY_LOCAL_MACHINE\U\A".into(), ..Default::default() }),
        files: vec![TraceFile { path: r"C:\Program Files\A".into(), is_directory: true, size_bytes: Some(5) }],
        ..Trace::default()
    }
}

#[test]
fn ids_are_random_hex_and_only_that_shape_is_accepted() {
    let id = new_trace_id();
    assert_eq!(id.len(), 16);
    assert!(prune_core::leftovers::traces::is_trace_id(&id));
    assert_ne!(id, new_trace_id());
}

#[test]
fn saves_a_trace_as_a_json_file_and_reads_it_back() {
    let d = dir("store");
    let store = Store { root: d.0.join("install-traces") };
    let t = trace("aaaaaaaaaaaaaaaa", 5, "Acme");
    store.save(&t).unwrap();
    assert!(d.0.join("install-traces").join("aaaaaaaaaaaaaaaa.json").exists());
    assert_eq!(store.get("aaaaaaaaaaaaaaaa"), Some(t));
    let names: Vec<String> =
        fs::read_dir(&store.root).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    assert!(!names.iter().any(|n| n.ends_with(".tmp")), "{names:?}");
}

#[test]
fn lists_a_summary_of_each_newest_first_and_skips_what_it_cannot_parse() {
    let d = dir("list");
    let store = Store { root: d.0.join("t") };
    store.save(&trace("aaaaaaaaaaaaaaaa", 1, "Old")).unwrap();
    store.save(&trace("bbbbbbbbbbbbbbbb", 9, "New")).unwrap();
    fs::write(store.root.join("cccccccccccccccc.json"), "not json").unwrap();
    fs::write(store.root.join("notes.txt"), "x").unwrap();
    let list = store.list();
    let names: Vec<_> = list.iter().map(|s| s.program_name.clone().unwrap()).collect();
    assert_eq!(names, ["New", "Old"]);
    assert_eq!(list[0].file_count, 1);
    assert!(Store { root: d.0.join("never") }.list().is_empty(), "before anything was traced");
}

#[test]
fn deletes_a_trace_and_says_whether_there_was_one() {
    let d = dir("del");
    let store = Store { root: d.0.join("t") };
    store.save(&trace("aaaaaaaaaaaaaaaa", 1, "A")).unwrap();
    assert!(store.delete("aaaaaaaaaaaaaaaa"));
    assert!(!store.delete("aaaaaaaaaaaaaaaa"));
}

#[test]
fn never_touches_a_path_built_from_an_id_that_is_not_an_id() {
    let d = dir("evil");
    let store = Store { root: d.0.join("t") };
    let outside = d.0.join("secret.json");
    fs::write(&outside, "{}").unwrap();
    for bad in [r"..\secret", "../secret", "ZZZZZZZZZZZZZZZZ", "abc", "", r"C:\x"] {
        assert!(store.get(bad).is_none(), "{bad}");
        assert!(!store.delete(bad), "{bad}");
        assert!(store.path_of(bad).is_none(), "{bad}");
    }
    assert!(store.save(&trace(r"..\..\evil", 1, "X")).is_err());
    assert!(outside.exists());
}

// ------------------------------------------------------- the real machine (read only)

#[test]
fn the_real_system_state_reads_entries_services_and_tasks() {
    let s = prune_core::monitor::snapshot::capture_state();
    assert!(s.uninstall.len() > 10, "{} Add/Remove entries", s.uninstall.len());
    assert!(s.uninstall.iter().all(|u| !u.name.is_empty() && u.key.starts_with("HKEY_") && u.ps_key.contains(":\\")));
    assert!(s.services.len() > 50, "{} services", s.services.len());
    assert!(s.tasks.len() > 20, "{} tasks", s.tasks.len());
    // The same machine twice differs by nothing that matters here.
    let again = prune_core::monitor::snapshot::capture_state();
    assert!(diff_state(&s, &again).uninstall.is_empty());
}

/// How long the real file walk takes on this PC: `cargo test -- --ignored --nocapture`.
#[test]
#[ignore]
fn the_real_file_walk_fits_its_budget() {
    let roots = monitor_file_roots(&Env::from_env());
    let started = std::time::Instant::now();
    let before = capture_files(&roots, &Limits::default());
    println!("walked {} entries in {:?}, truncated: {}", before.visited, started.elapsed(), before.truncated);
    let started = std::time::Instant::now();
    let diff = diff_files(&before, &roots, &Limits::default());
    println!(
        "diffed in {:?}: {} new, {} changed, truncated: {}",
        started.elapsed(),
        diff.added.len(),
        diff.modified,
        diff.truncated
    );
    assert!(!before.truncated, "the budget ran out on this PC");
}
