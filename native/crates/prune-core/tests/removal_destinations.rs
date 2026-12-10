//! Leftovers to Quarantine, the Recycle Bin or for good: `leftoverRemoval.test.js`
//! (+ `.stats`, `.shred`), `routes/quarantine.destination.test.js`, and
//! `recycleBin.test.js`'s live cases.
#![cfg(windows)]

use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use prune_core::programs::model::Program;
use prune_core::programs::protection::Env;
use prune_core::removal::leftovers::{RemovalEnv, remove_leftovers_with};
use prune_core::removal::model::RemovalRequest;
use prune_core::removal::model::{Destination, RegistryTarget, TaskRef};
use prune_core::removal::quarantine::Store;
use prune_core::removal::recycle::{RecycleOutcome, send_to_recycle_bin};
use prune_core::removal::tasks::{TaskFailure, TaskRemoval};
use prune_core::settings::Settings;
use prune_core::stats::read_from;
use prune_core::uninstall::model::RestorePointResult;
use prune_core::uninstall::options::{UninstallOptions, from_settings};
use serde_json::json;

// --------------------------------------------------------------- setup

struct T {
    base: PathBuf,
    store: Store,
}
impl Drop for T {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}
fn setup(tag: &str) -> T {
    static N: AtomicU64 = AtomicU64::new(0);
    let base = std::env::temp_dir().join(format!(
        "PruneTest-dest-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("work")).unwrap();
    let store = Store { root: base.join("quarantine"), stats: base.join("stats.json") };
    T { base, store }
}
fn file(t: &T, rel: &str, bytes: usize) -> String {
    let p = t.base.join("work").join(rel);
    fs::create_dir_all(p.parent().unwrap()).unwrap();
    fs::write(&p, vec![7u8; bytes]).unwrap();
    p.display().to_string()
}
fn opts(dest: &str) -> UninstallOptions {
    let mut s = Settings::default();
    s.set_rest("leftoverDestination", json!(dest));
    from_settings(&s)
}
fn req(files: Vec<String>, dest: Destination) -> RemovalRequest {
    RemovalRequest {
        program_name: "Acme".into(),
        files,
        registry_keys: vec![],
        scheduled_tasks: vec![],
        destination: dest,
    }
}
fn ok_point(_: &str) -> RestorePointResult {
    RestorePointResult { created: true, reason: None }
}
fn no_recycle(_: &[String]) -> RecycleOutcome {
    panic!("asked the Recycle Bin")
}
fn no_tasks(_: &str, _: &[TaskRef]) -> TaskRemoval {
    panic!("asked to remove tasks")
}
fn fake_recycle(paths: &[String]) -> RecycleOutcome {
    for p in paths {
        let _ = fs::remove_dir_all(p).or_else(|_| fs::remove_file(p));
    }
    RecycleOutcome { recycled: paths.to_vec(), failed: vec![], error: None }
}
fn renv<'a>(
    t: &T,
    recycle: &'a dyn Fn(&[String]) -> RecycleOutcome,
    tasks: &'a dyn Fn(&str, &[TaskRef]) -> TaskRemoval,
) -> RemovalEnv<'a> {
    RemovalEnv {
        store: t.store.clone(),
        env: Env::from_env(),
        restore_point: &ok_point,
        recycle,
        remove_tasks: tasks,
        schedule: |_| Err(io::Error::other("not in tests")),
        now_ms: 1_000,
    }
}

// -------------------------------------------------------------- request

#[test]
fn goes_to_quarantine_when_no_destination_is_named_and_refuses_one_it_does_not_know() {
    let r: RemovalRequest = serde_json::from_value(json!({ "programName": "Acme", "files": [] })).unwrap();
    assert_eq!(r.destination, Destination::Quarantine);
    assert!(
        serde_json::from_value::<RemovalRequest>(json!({ "programName": "Acme", "destination": "PERMANENT" })).is_err()
    );
    let r: RemovalRequest = serde_json::from_value(json!({ "programName": "Acme",
        "scheduledTasks": [{ "name": "A", "path": "\\", "extra": 1 }, { "name": 5 }, null] }))
    .unwrap();
    assert_eq!(r.scheduled_tasks, vec![TaskRef { name: "A".into(), path: "\\".into() }], "name/path pairs only");
}

// ----------------------------------------------------------- protection

#[test]
fn refuses_windows_microsoft_components_and_drive_roots_even_to_quarantine() {
    let t = setup("refuse");
    let windows = std::env::var("SystemRoot").unwrap();
    let paths = vec![
        format!(r"{windows}\System32\drivers"),
        r"C:\ProgramData\Microsoft".into(),
        r"C:\".into(),
        format!(r"{}\SYSTEM32", windows.to_lowercase()),
    ];
    let out = remove_leftovers_with(
        &req(paths.clone(), Destination::Quarantine),
        &opts("quarantine"),
        &[],
        &renv(&t, &no_recycle, &no_tasks),
    );
    assert!(out.files.is_empty());
    assert_eq!(out.failed_files.iter().map(|f| f.path.clone()).collect::<Vec<_>>(), paths);
    assert!(out.failed_files.iter().all(|f| !f.reason.is_empty()));
    assert!(Path::new(&windows).join("System32").exists());
}

#[test]
fn removal_refuses_what_the_scan_would_refuse() {
    let t = setup("every");
    let other = t.base.join(r"work\OtherProgram");
    fs::create_dir_all(&other).unwrap();
    let installed = vec![Program {
        id: "other".into(),
        name: "Other".into(),
        install_location: Some(other.display().to_string()),
        ..Program::default()
    }];
    let pf = std::env::var("ProgramFiles").unwrap();
    let docs = format!(r"{}\Documents", std::env::var("USERPROFILE").unwrap());
    let short = short_name(&pf);
    let doomed = vec![std::env::var("SystemRoot").unwrap(), docs, other.display().to_string(), pf.clone(), short];
    for dest in [Destination::Quarantine, Destination::Recycle, Destination::Permanent] {
        let out = remove_leftovers_with(
            &req(doomed.clone(), dest),
            &opts("quarantine"),
            &installed,
            &renv(&t, &no_recycle, &no_tasks),
        );
        assert!(out.files.is_empty(), "{dest:?}");
        assert_eq!(out.failed_files.len(), doomed.len(), "{dest:?}: {:?}", out.failed_files);
    }
    assert!(other.exists() && Path::new(&pf).exists());
}

fn short_name(path: &str) -> String {
    use windows::Win32::Storage::FileSystem::GetShortPathNameW;
    use windows::core::HSTRING;
    let mut buf = vec![0u16; 1024];
    let n = unsafe { GetShortPathNameW(&HSTRING::from(path), Some(&mut buf)) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

#[test]
fn still_removes_an_ordinary_leftover_alongside_a_refused_one() {
    let t = setup("alongside");
    let ok = file(&t, r"Acme\settings.ini", 10);
    let out = remove_leftovers_with(
        &req(vec![r"C:\Windows".into(), ok.clone()], Destination::Permanent),
        &opts("permanent"),
        &[],
        &renv(&t, &no_recycle, &no_tasks),
    );
    assert_eq!(out.files.len(), 1);
    assert_eq!(out.failed_files.len(), 1);
    assert!(!Path::new(&ok).exists());
}

// ---------------------------------------------------------------- tasks

#[test]
fn tasks_are_removed_whichever_destination_and_untouched_when_none_were_chosen() {
    let t = setup("tasks");
    let asked = RefCell::new(Vec::new());
    let tasks = |program: &str, list: &[TaskRef]| {
        asked.borrow_mut().push((program.to_owned(), list.to_vec()));
        TaskRemoval { removed: list.to_vec(), ..TaskRemoval::default() }
    };
    for dest in [Destination::Quarantine, Destination::Recycle, Destination::Permanent] {
        let mut r = req(vec![], dest);
        r.scheduled_tasks = vec![TaskRef { name: "AcmeUpdater".into(), path: r"\".into() }];
        let out = remove_leftovers_with(&r, &opts("quarantine"), &[], &renv(&t, &no_recycle, &tasks));
        assert_eq!(out.scheduled_tasks.unwrap().removed.len(), 1);
    }
    assert_eq!(asked.borrow().len(), 3);
    let out = remove_leftovers_with(
        &req(vec![], Destination::Quarantine),
        &opts("quarantine"),
        &[],
        &renv(&t, &no_recycle, &no_tasks),
    );
    assert!(out.scheduled_tasks.is_none());
}

#[test]
fn a_task_failure_is_reported_without_undoing_the_files() {
    let t = setup("taskfail");
    let f = file(&t, "a.txt", 5);
    let tasks = |_: &str, list: &[TaskRef]| TaskRemoval {
        failed: list
            .iter()
            .map(|x| TaskFailure {
                name: x.name.clone(),
                path: x.path.clone(),
                reason: "denied".into(),
                cancelled: false,
            })
            .collect(),
        ..TaskRemoval::default()
    };
    let mut r = req(vec![f.clone()], Destination::Quarantine);
    r.scheduled_tasks = vec![TaskRef { name: "X".into(), path: r"\".into() }];
    let out = remove_leftovers_with(&r, &opts("quarantine"), &[], &renv(&t, &no_recycle, &tasks));
    assert_eq!(out.files.len(), 1);
    assert_eq!(out.scheduled_tasks.unwrap().failed[0].reason, "denied");
    assert!(!Path::new(&f).exists());
}

// ------------------------------------------------------------ quarantine

#[test]
fn quarantine_is_exactly_the_quarantine_call_and_counts_nothing_freed() {
    let t = setup("q");
    let f = file(&t, r"Acme\a.bin", 50);
    // The request decides, never the settings.
    let out = remove_leftovers_with(
        &req(vec![f.clone()], Destination::Quarantine),
        &opts("permanent"),
        &[],
        &renv(&t, &no_recycle, &no_tasks),
    );
    assert_eq!(out.destination, Destination::Quarantine);
    let batch = PathBuf::from(out.batch_dir.clone().unwrap());
    assert!(batch.join("manifest.json").exists());
    assert_eq!(out.total_size_bytes, 50);
    assert_eq!(t.store.list_batches().len(), 1);
    assert_eq!(read_from(&t.store.stats).freed_bytes, 0);
}

static SCHEDULED: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

#[test]
fn passes_delete_locked_files_on_restart_through() {
    use std::os::windows::fs::OpenOptionsExt;
    let t = setup("locked");
    let f = file(&t, "locked.txt", 5);
    let _held = fs::OpenOptions::new().read(true).share_mode(0).open(&f).unwrap();
    let mut s = Settings::default();
    s.set_rest("deleteLockedFilesOnRestart", json!(true));
    let mut e = renv(&t, &no_recycle, &no_tasks);
    e.schedule = |p| {
        SCHEDULED.lock().unwrap().push(p.to_owned());
        Ok(())
    };
    let out = remove_leftovers_with(&req(vec![f.clone()], Destination::Quarantine), &from_settings(&s), &[], &e);
    assert_eq!(out.scheduled_for_reboot, vec![f.clone()]);
    assert!(SCHEDULED.lock().unwrap().contains(&f));
}

#[test]
fn locked_file_is_reported_not_counted() {
    use std::os::windows::fs::OpenOptionsExt;
    let t = setup("locked2");
    let f = file(&t, "locked.txt", 5);
    let g = file(&t, "free.txt", 7);
    let _held = fs::OpenOptions::new().read(true).share_mode(0).open(&f).unwrap();
    for dest in [Destination::Quarantine, Destination::Permanent] {
        let out = remove_leftovers_with(
            &req(vec![f.clone(), g.clone()], dest),
            &opts("quarantine"),
            &[],
            &renv(&t, &no_recycle, &no_tasks),
        );
        assert!(out.failed_files.iter().any(|x| x.path == f), "{dest:?}");
        assert!(out.files.iter().all(|x| x.original_path != f), "{dest:?}");
        assert!(out.counts.file_count <= 1, "{dest:?}");
        let _ = fs::write(&g, [7u8; 7]);
    }
}

// --------------------------------------------------------------- recycle

#[test]
fn recycles_the_files_and_counts_only_what_actually_went() {
    let t = setup("rb");
    let a = file(&t, "a.bin", 10);
    let b = file(&t, "b.bin", 20);
    let half = |paths: &[String]| RecycleOutcome {
        recycled: vec![paths[0].clone()],
        failed: vec![paths[1].clone()],
        error: Some("in use".into()),
    };
    let out = remove_leftovers_with(
        &req(vec![a.clone(), b.clone()], Destination::Recycle),
        &opts("recycle"),
        &[],
        &renv(&t, &half, &no_tasks),
    );
    assert_eq!(out.files.iter().map(|f| f.original_path.clone()).collect::<Vec<_>>(), vec![a]);
    assert_eq!(out.total_size_bytes, 10);
    assert_eq!(out.failed_files[0].path, b);
    assert_eq!(out.failed_files[0].reason, "could not be recycled: in use");
    assert_eq!(read_from(&t.store.stats).freed_bytes, 0, "the Recycle Bin frees nothing yet");
}

#[test]
fn reports_a_path_the_recycle_bin_neither_took_nor_refused() {
    let t = setup("rb-silent");
    let a = file(&t, "a.bin", 10);
    let silent = |_: &[String]| RecycleOutcome::default();
    let out = remove_leftovers_with(
        &req(vec![a.clone()], Destination::Recycle),
        &opts("recycle"),
        &[],
        &renv(&t, &silent, &no_tasks),
    );
    assert!(out.files.is_empty());
    assert_eq!(out.failed_files[0].reason, "It was not moved to the Recycle Bin, and Windows did not say why.");
}

#[test]
fn skips_files_that_are_already_gone_and_never_overwrites_for_the_recycle_bin() {
    let t = setup("rb-gone");
    let a = file(&t, "a.bin", 10);
    let gone = t.base.join(r"work\gone.bin").display().to_string();
    let check = |paths: &[String]| {
        assert_eq!(paths, std::slice::from_ref(&a));
        assert_eq!(fs::read(&paths[0]).unwrap(), vec![7u8; 10], "kept as it was, not overwritten");
        fake_recycle(paths)
    };
    let mut o = opts("recycle");
    o.overwrite_passes = 3;
    let out =
        remove_leftovers_with(&req(vec![a.clone(), gone], Destination::Recycle), &o, &[], &renv(&t, &check, &no_tasks));
    assert_eq!(out.files.len(), 1);
    assert!(out.failed_files.is_empty());
}

struct Key(String);
impl Drop for Key {
    fn drop(&mut self) {
        let _ = prune_core::removal::regexe::delete_key(&format!(r"HKCU\{}", self.0));
    }
}
fn key(tag: &str) -> Key {
    let k = Key(format!(
        r"Software\PruneTest-dest-{tag}-{:x}",
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    let reg = prune_core::system::system_program("reg.exe").unwrap();
    assert!(
        std::process::Command::new(reg)
            .args(["add", &format!(r"HKCU\{}", k.0), "/f"])
            .output()
            .unwrap()
            .status
            .success()
    );
    k
}

#[test]
fn recycle_and_permanent_still_export_each_registry_key_before_deleting_it() {
    for dest in [Destination::Recycle, Destination::Permanent] {
        let t = setup("rbkey");
        let k = key("rbkey");
        let mut r = req(vec![], dest);
        r.registry_keys = vec![RegistryTarget::Key(format!(r"HKCU:\{}", k.0))];
        let out = remove_leftovers_with(&r, &opts("quarantine"), &[], &renv(&t, &fake_recycle, &no_tasks));
        assert_eq!(out.registry_keys.len(), 1, "{dest:?}");
        let batch = PathBuf::from(out.batch_dir.unwrap());
        assert!(batch.join("registry-0.reg").exists(), "{dest:?}");
    }
}

#[test]
fn makes_no_quarantine_batch_at_all_when_there_are_no_registry_keys() {
    let t = setup("nobatch");
    let a = file(&t, "a.bin", 1);
    let out = remove_leftovers_with(
        &req(vec![a], Destination::Recycle),
        &opts("recycle"),
        &[],
        &renv(&t, &fake_recycle, &no_tasks),
    );
    assert!(out.batch_dir.is_none());
    assert!(t.store.list_batches().is_empty());
}

// ------------------------------------------------------------- permanent

#[test]
fn permanent_deletes_a_leftover_folder_and_everything_in_it_and_counts_it() {
    let t = setup("perm");
    file(&t, r"Acme\a.bin", 30);
    file(&t, r"Acme\deep\b.bin", 12);
    let folder = t.base.join(r"work\Acme").display().to_string();
    let out = remove_leftovers_with(
        &req(vec![folder.clone()], Destination::Permanent),
        &opts("permanent"),
        &[],
        &renv(&t, &no_recycle, &no_tasks),
    );
    assert!(!Path::new(&folder).exists());
    assert_eq!(out.total_size_bytes, 42);
    assert_eq!((out.counts.folder_count, out.counts.file_count), (1, 2));
    assert_eq!(read_from(&t.store.stats).freed_bytes, 42);
}

#[test]
fn permanent_counts_only_what_was_removed_and_skips_what_is_gone() {
    let t = setup("perm-stats");
    let a = file(&t, "a.bin", 9);
    let gone = t.base.join(r"work\gone").display().to_string();
    let out = remove_leftovers_with(
        &req(vec![a, gone, r"C:\Windows".into()], Destination::Permanent),
        &opts("permanent"),
        &[],
        &renv(&t, &no_recycle, &no_tasks),
    );
    assert_eq!(out.total_size_bytes, 9);
    assert_eq!(read_from(&t.store.stats).freed_bytes, 9);
    assert_eq!(out.failed_files.len(), 1, "only the refused one: {:?}", out.failed_files);
}

#[test]
fn permanent_overwrites_first_when_told_to_and_still_reports_the_file_as_removed() {
    let t = setup("shred");
    let a = file(&t, r"Acme\a.bin", 64);
    let mut o = opts("permanent");
    o.overwrite_passes = 1;
    let out = remove_leftovers_with(
        &req(vec![a.clone()], Destination::Permanent),
        &o,
        &[],
        &renv(&t, &no_recycle, &no_tasks),
    );
    assert_eq!(out.files.len(), 1);
    assert!(!Path::new(&a).exists());
}

// --------------------------------------------------- the restore point

#[test]
fn makes_the_restore_point_first_whatever_the_destination_unless_turned_off() {
    let t = setup("rp");
    let named = RefCell::new(String::new());
    let point = |d: &str| {
        *named.borrow_mut() = d.to_owned();
        ok_point(d)
    };
    let mut e = renv(&t, &fake_recycle, &no_tasks);
    e.restore_point = &point;
    let out = remove_leftovers_with(&req(vec![], Destination::Recycle), &opts("recycle"), &[], &e);
    assert_eq!(*named.borrow(), "Prune: forced removal of Acme");
    assert!(out.restore_point.created);
    let mut s = Settings::default();
    s.set_rest("createRestorePoint", json!(false));
    let off = |_: &str| -> RestorePointResult { panic!("turned off") };
    let mut e = renv(&t, &no_recycle, &no_tasks);
    e.restore_point = &off;
    let out = remove_leftovers_with(&req(vec![], Destination::Quarantine), &from_settings(&s), &[], &e);
    assert_eq!(out.restore_point, RestorePointResult { created: false, reason: Some("turned off in Settings".into()) });
}

#[test]
fn applies_the_quarantine_limits_after_the_removal_and_reports_them() {
    let t = setup("limits");
    let a = file(&t, "a.bin", 5);
    let mut s = Settings::default();
    s.set_rest("quarantineRetentionDays", json!(1));
    let out = remove_leftovers_with(
        &req(vec![a], Destination::Quarantine),
        &from_settings(&s),
        &[],
        &renv(&t, &no_recycle, &no_tasks),
    );
    assert!(out.limits.ok);
    assert_eq!(out.limits.retention_days, Some(1.0));
}

// ----------------------------------------------- the real Recycle Bin

#[test]
fn reports_a_file_that_is_not_there_rather_than_failing() {
    let t = setup("rb-none");
    let r = send_to_recycle_bin(&[t.base.join("nope.txt").display().to_string()]);
    assert!(r.recycled.is_empty());
    assert_eq!(r.failed.len(), 1);
    assert!(send_to_recycle_bin(&[]).recycled.is_empty());
}

/// Puts two small files in this PC's Recycle Bin: run by hand
/// (`--ignored`), as 3.x's own live check was.
#[test]
#[ignore]
fn really_moves_a_file_and_a_folder_to_the_recycle_bin() {
    let t = setup("rb-live");
    let f = file(&t, "PruneTest recycled file.txt", 3);
    file(&t, r"PruneTest recycled folder\inside.txt", 3);
    let folder = t.base.join(r"work\PruneTest recycled folder").display().to_string();
    let r = send_to_recycle_bin(&[f.clone(), folder.clone()]);
    assert_eq!(r.recycled, vec![f.clone(), folder.clone()], "{r:?}");
    assert!(!Path::new(&f).exists() && !Path::new(&folder).exists());
}
