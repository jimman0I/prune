//! What runs before a program's own uninstaller: `preUninstall.test.js`,
//! `restorePoint.test.js`, and the elevated helper's request format. No
//! test makes a real restore point, exports the real registry or raises
//! a UAC prompt: each of those is handed in.
use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use prune_core::removal::backups::{BackupResult, KEEP_BACKUPS, REGISTRY_BACKUP_KEYS, create_registry_backup_in};
use prune_core::settings::Settings;
use prune_core::uninstall::elevate::{ElevatedRequest, request_hash, serve};
use prune_core::uninstall::model::{PreStep, RestorePointResult, UninstallEvent};
use prune_core::uninstall::options::{UninstallOptions, from_settings};
use prune_core::uninstall::pre::run_pre_uninstall_with;
use prune_core::uninstall::restore_point::restore_point_outcome;
use serde_json::json;

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn dir(tag: &str) -> Dir {
    static N: AtomicU64 = AtomicU64::new(0);
    let p = std::env::temp_dir().join(format!(
        "PruneTest-pre-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    Dir(p)
}

fn fake_export(_key: &str, file: &Path) -> io::Result<()> {
    fs::write(file, vec![0u8; 7])
}

// ------------------------------------------------------- registry backup

#[test]
fn exports_the_machine_and_user_software_hives_into_one_folder_per_backup() {
    let d = dir("export");
    let seen = RefCell::new(Vec::new());
    let export = |key: &str, file: &Path| {
        seen.borrow_mut().push(key.to_owned());
        fake_export(key, file)
    };
    let r = create_registry_backup_in(&d.0, "Acme Tool", &export, 1700);
    assert!(r.ok, "{r:?}");
    assert_eq!(REGISTRY_BACKUP_KEYS, [r"HKLM\SOFTWARE", r"HKCU\Software"]);
    assert_eq!(*seen.borrow(), vec![r"HKLM\SOFTWARE".to_owned(), r"HKCU\Software".to_owned()]);
    let folder = d.0.join("1700-Acme_Tool");
    assert_eq!(r.dir.as_deref(), Some(folder.display().to_string().as_str()));
    assert!(folder.join(r"1-HKLM_SOFTWARE.reg").exists() && folder.join(r"2-HKCU_Software.reg").exists());
    assert_eq!(r.size_bytes, Some(14));
}

#[test]
fn writes_the_manifest_the_backup_manager_lists_and_restores_from() {
    let d = dir("manifest");
    create_registry_backup_in(&d.0, "Acme", &fake_export, 1700);
    let m: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(d.0.join(r"1700-Acme\backup.json")).unwrap()).unwrap();
    assert_eq!(
        m,
        json!({ "kind": "registry", "programName": "Acme", "createdAt": 1700, "files": ["1-HKLM_SOFTWARE.reg", "2-HKCU_Software.reg"] })
    );
}

#[test]
fn keeps_only_the_newest_few() {
    let d = dir("prune");
    for t in 1..=4 {
        fs::create_dir_all(d.0.join(format!("{t}-old{t}"))).unwrap();
    }
    let r = create_registry_backup_in(&d.0, "New", &fake_export, 5);
    assert_eq!(KEEP_BACKUPS, 3);
    let mut left: Vec<String> =
        fs::read_dir(&d.0).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
    left.sort();
    assert_eq!(left, vec!["3-old3", "4-old4", "5-New"]);
    assert_eq!(r.pruned, vec!["2-old2".to_owned(), "1-old1".to_owned()]);
}

#[test]
fn reports_a_failed_export_and_leaves_no_half_made_backup() {
    let d = dir("fail");
    let export = |key: &str, file: &Path| {
        if key.starts_with("HKCU") { Err(io::Error::other("access denied")) } else { fake_export(key, file) }
    };
    let r = create_registry_backup_in(&d.0, "Acme", &export, 1700);
    assert!(!r.ok);
    assert_eq!(r.error.as_deref(), Some("access denied"));
    assert!(!d.0.join("1700-Acme").exists());
}

#[test]
fn never_prunes_the_backup_it_just_made_or_anything_it_did_not_make() {
    let d = dir("never");
    for t in [10, 11, 12] {
        fs::create_dir_all(d.0.join(format!("{t}-x"))).unwrap();
    }
    fs::create_dir_all(d.0.join("not a backup")).unwrap();
    create_registry_backup_in(&d.0, "Older", &fake_export, 1);
    assert!(d.0.join("1-Older").exists());
    assert!(d.0.join("not a backup").exists());
}

// ------------------------------------------------------- the pre steps

fn opts(restore: bool, backup: bool) -> UninstallOptions {
    let mut s = Settings::default();
    s.set_rest("restorePointEveryUninstall", json!(restore));
    s.set_rest("registryBackupBeforeUninstall", json!(backup));
    from_settings(&s)
}
fn ok_point(_: &str) -> RestorePointResult {
    RestorePointResult { created: true, reason: None }
}
fn ok_backup(_: &str) -> BackupResult {
    BackupResult { ok: true, dir: Some(r"C:\b\1-Acme".into()), size_bytes: Some(1), pruned: vec![], error: None }
}

#[test]
fn does_nothing_at_all_with_both_settings_off() {
    let events = RefCell::new(Vec::new());
    let out = run_pre_uninstall_with(
        "Acme",
        &opts(false, false),
        &|e| events.borrow_mut().push(e),
        &|_| panic!("no restore point"),
        &|_| panic!("no backup"),
    );
    assert!(out.proceed && events.borrow().is_empty());
}

#[test]
fn the_backup_needs_an_explicit_true() {
    let mut s = Settings::default();
    s.set_rest("restorePointEveryUninstall", json!(false));
    s.set_rest("registryBackupBeforeUninstall", json!(1));
    let out = run_pre_uninstall_with("Acme", &from_settings(&s), &|_| {}, &|_| panic!(), &|_| panic!());
    assert!(out.proceed);
}

#[test]
fn makes_a_restore_point_named_for_the_program_and_reports_it() {
    let events = RefCell::new(Vec::new());
    let named = RefCell::new(String::new());
    let point = |d: &str| {
        *named.borrow_mut() = d.to_owned();
        ok_point(d)
    };
    let out =
        run_pre_uninstall_with("Acme", &opts(true, false), &|e| events.borrow_mut().push(e), &point, &|_| panic!());
    assert!(out.proceed);
    assert_eq!(*named.borrow(), "Prune: before uninstalling Acme");
    assert_eq!(
        *events.borrow(),
        vec![UninstallEvent::PreUninstall(PreStep::RestorePoint), UninstallEvent::RestorePoint(ok_point(""))]
    );
}

#[test]
fn goes_ahead_when_the_restore_point_fails_and_says_why() {
    let events = RefCell::new(Vec::new());
    let failed = |_: &str| RestorePointResult { created: false, reason: Some("throttled".into()) };
    let out =
        run_pre_uninstall_with("Acme", &opts(true, false), &|e| events.borrow_mut().push(e), &failed, &|_| panic!());
    assert!(out.proceed);
    assert_eq!(
        events.borrow()[1],
        UninstallEvent::RestorePoint(RestorePointResult { created: false, reason: Some("throttled".into()) })
    );
}

#[test]
fn backs_up_the_registry_and_reports_where() {
    let events = RefCell::new(Vec::new());
    let out =
        run_pre_uninstall_with("Acme", &opts(false, true), &|e| events.borrow_mut().push(e), &|_| panic!(), &ok_backup);
    assert!(out.proceed);
    assert_eq!(
        *events.borrow(),
        vec![UninstallEvent::PreUninstall(PreStep::RegistryBackup), UninstallEvent::RegistryBackup(ok_backup(""))]
    );
}

#[test]
fn stops_the_uninstall_when_the_registry_backup_cannot_be_made() {
    let failed = |_: &str| BackupResult { ok: false, error: Some("disk full".into()), ..ok_backup("") };
    let out = run_pre_uninstall_with("Acme", &opts(false, true), &|_| {}, &|_| panic!(), &failed);
    assert!(!out.proceed);
    assert_eq!(out.reason.as_deref(), Some("The registry backup failed, so the uninstall did not run: disk full"));
}

#[test]
fn makes_the_restore_point_before_the_registry_backup() {
    let events = RefCell::new(Vec::new());
    run_pre_uninstall_with("Acme", &opts(true, true), &|e| events.borrow_mut().push(e), &ok_point, &ok_backup);
    let steps: Vec<PreStep> = events
        .borrow()
        .iter()
        .filter_map(|e| if let UninstallEvent::PreUninstall(s) = e { Some(*s) } else { None })
        .collect();
    assert_eq!(steps, vec![PreStep::RestorePoint, PreStep::RegistryBackup]);
}

// ------------------------------------------------------- restore point

#[test]
fn restore_point_answers_are_mapped_and_never_fail() {
    assert_eq!(restore_point_outcome(Ok(0)), RestorePointResult { created: true, reason: None });
    let refused = restore_point_outcome(Ok(87));
    assert!(!refused.created && refused.reason.as_deref().is_some_and(|r| r.contains("87")));
    assert_eq!(
        restore_point_outcome(Err("Access is denied.".into())),
        RestorePointResult { created: false, reason: Some("Access is denied.".into()) }
    );
}

#[test]
fn a_restore_point_failure_always_comes_with_words() {
    // Found on the real PC: WMI's access-denied has no system message, so the
    // reason came back empty and the summary read "was created ()".
    use prune_core::uninstall::restore_point::describe_error;
    let none = restore_point_outcome(Err(String::new()));
    assert!(!none.created && none.reason.as_deref().is_some_and(|r| !r.trim().is_empty()));
    assert!(restore_point_outcome(Err("  ".into())).reason.is_some_and(|r| !r.trim().is_empty()));

    let denied = describe_error("", 0x8004_1003);
    assert!(denied.contains("administrator"), "{denied}");
    assert_eq!(describe_error("", 0x8004_100E), "Windows error 0x8004100E");
    assert_eq!(describe_error("The device is not ready.", 0x8007_0015), "The device is not ready. (0x80070015)");
}

#[test]
fn restore_point_result_serialises_like_3x() {
    assert_eq!(
        serde_json::to_value(RestorePointResult { created: true, reason: None }).unwrap(),
        json!({ "created": true })
    );
    assert_eq!(
        serde_json::to_value(RestorePointResult { created: false, reason: Some("x".into()) }).unwrap(),
        json!({ "created": false, "reason": "x" })
    );
}

// ------------------------------------------------------------- elevate

#[test]
fn elevated_request_round_trips_as_json() {
    for req in [
        ElevatedRequest::DisableFeature { name: "TelnetClient".into(), allow_without_restore_point: false },
        ElevatedRequest::UninstallUpdate { kb: "KB5000001".into(), allow_without_restore_point: true },
        ElevatedRequest::ChocolateyUninstall { id: "7zip".into() },
        ElevatedRequest::RemoveTasks { items: vec![json!({ "name": "T", "path": r"\", "file": r"C:\b\task-0.xml" })] },
        ElevatedRequest::RestoreTasks { items: vec![json!({ "name": "T", "path": r"\", "file": r"C:\b\task-0.xml" })] },
        ElevatedRequest::RestoreRegistry { files: vec![r"C:\b\1.reg".into()] },
    ] {
        let text = serde_json::to_string(&req).unwrap();
        assert_eq!(serde_json::from_str::<ElevatedRequest>(&text).unwrap(), req);
    }
}

/// The request as the launch names it: its file and the hash on the command line.
fn written(d: &Dir, text: &str) -> (std::path::PathBuf, std::path::PathBuf, String) {
    let (req, resp) = (d.0.join("req.json"), d.0.join("resp.json"));
    let _ = fs::remove_file(&resp);
    fs::write(&req, text).unwrap();
    (req, resp, request_hash(text.as_bytes()))
}

#[test]
fn serve_answers_a_request_file() {
    let d = dir("serve");
    let text = serde_json::to_string(&ElevatedRequest::RestoreRegistry { files: vec![] }).unwrap();
    let (req, resp, sha) = written(&d, &text);
    assert_eq!(serve(&req, &resp, &sha), 0);
    let answer: serde_json::Value = serde_json::from_str(&fs::read_to_string(&resp).unwrap()).unwrap();
    assert_eq!(answer, json!([]));
    // A request that is not one is answered with an error, never a crash.
    let (req, resp, sha) = written(&d, "nonsense");
    assert_ne!(serve(&req, &resp, &sha), 0);
    let answer: serde_json::Value = serde_json::from_str(&fs::read_to_string(&resp).unwrap()).unwrap();
    assert!(answer.get("error").is_some());
}

#[test]
fn sha256_matches_the_published_test_vectors() {
    assert_eq!(request_hash(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
    assert_eq!(request_hash(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
}

/// Anything running as the same user can rewrite the request file while the
/// Windows prompt is up. The launch's hash is what it cannot rewrite.
#[test]
fn serve_refuses_a_request_that_is_not_the_one_the_launch_named() {
    let d = dir("swap");
    let honest = serde_json::to_string(&ElevatedRequest::RestoreRegistry { files: vec![] }).unwrap();
    let (req, resp, sha) = written(&d, &honest);
    // Swapped after the hash was taken: it would import a .reg of its own.
    let evil = serde_json::to_string(&ElevatedRequest::RestoreRegistry { files: vec![r"C:\evil.reg".into()] }).unwrap();
    fs::write(&req, evil).unwrap();
    assert_eq!(serve(&req, &resp, &sha), 3);
    assert!(!resp.exists(), "a refused request writes nothing");
    // No hash, a blank one, and a wrong one are all refused.
    for bad in ["", "   ", "0000"] {
        assert_eq!(serve(&req, &resp, bad), 3, "{bad:?}");
    }
    assert!(!resp.exists());
}

#[test]
fn the_answer_never_overwrites_a_file_or_goes_through_a_link() {
    let d = dir("resp");
    let text = serde_json::to_string(&ElevatedRequest::RestoreRegistry { files: vec![] }).unwrap();
    let (req, resp, sha) = written(&d, &text);
    // A file already there (the answer's name pointed at something that matters).
    fs::write(&resp, b"do not touch").unwrap();
    assert_eq!(serve(&req, &resp, &sha), 2);
    assert_eq!(fs::read(&resp).unwrap(), b"do not touch");
    // The answer's folder swapped for a junction to somewhere else.
    let elsewhere = d.0.join("elsewhere");
    fs::create_dir_all(&elsewhere).unwrap();
    let link = d.0.join("link");
    let made = std::process::Command::new("cmd")
        .args(["/c", "mklink", "/J", &link.display().to_string(), &elsewhere.display().to_string()])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false);
    if made {
        let (req2, _, sha2) = written(&d, &text);
        assert_eq!(serve(&req2, &link.join("resp.json"), &sha2), 2);
        assert!(!elsewhere.join("resp.json").exists(), "nothing was written through the link");
        let _ = std::process::Command::new("cmd").args(["/c", "rmdir", &link.display().to_string()]).output();
    }
}

#[test]
fn chocolatey_runs_as_an_administrator_only_from_a_protected_folder() {
    use prune_core::uninstall::elevate::in_protected_folder;
    let temp = std::env::temp_dir().join("choco").join("bin").join("choco.exe");
    assert!(!in_protected_folder(&temp), "a user-writable folder is refused");
    let program_data = std::env::var("ProgramData").unwrap_or_else(|_| r"C:\ProgramData".into());
    assert!(in_protected_folder(&std::path::Path::new(&program_data).join(r"chocolatey\bin\choco.exe")));
    assert!(!in_protected_folder(std::path::Path::new(&program_data)), "the folder itself is not enough");
}

// ------------------------------------- only a new point counts as a new point

#[test]
fn a_point_counts_as_made_only_when_the_newest_one_is_new() {
    use prune_core::uninstall::restore_point::{ONE_A_DAY, confirm};
    use std::time::Duration;
    let made = RestorePointResult { created: true, reason: None };
    let age = |minutes: u64| Ok(Some(Duration::from_secs(minutes * 60)));

    assert!(confirm(made.clone(), age(1)).created);
    // Windows answered "fine" and made nothing: the newest one is hours old.
    let skipped = confirm(made.clone(), age(5 * 60));
    assert_eq!((skipped.created, skipped.reason.as_deref()), (false, Some(ONE_A_DAY)));
    // No point at all, or none for a day: System Restore is not keeping any.
    for newest in [Ok(None), age(25 * 60)] {
        let none = confirm(made.clone(), newest);
        assert!(!none.created && none.reason.unwrap().contains("System Protection"));
    }
    // The points could not be read: what the call said stands.
    assert_eq!(confirm(made.clone(), Err("no".into())), made);
    // A refusal keeps its own reason, unless one was made moments ago.
    let refused = RestorePointResult { created: false, reason: Some("why".into()) };
    assert_eq!(confirm(refused.clone(), age(5 * 60)), refused);
    assert!(confirm(refused, age(2)).created);
}

#[test]
fn protection_being_off_has_a_reason_of_its_own() {
    use prune_core::uninstall::restore_point::{PROTECTION_OFF, confirm, restore_point_outcome};
    // ERROR_SERVICE_DISABLED, or a success that left no point at all.
    let disabled = restore_point_outcome(Ok(1058));
    assert_eq!(disabled.reason.as_deref(), Some(PROTECTION_OFF));
    let empty = confirm(RestorePointResult { created: true, reason: None }, Ok(None));
    assert_eq!(empty.reason.as_deref(), Some(PROTECTION_OFF));
    assert_ne!(restore_point_outcome(Ok(5)).reason.as_deref(), Some(PROTECTION_OFF));
}
