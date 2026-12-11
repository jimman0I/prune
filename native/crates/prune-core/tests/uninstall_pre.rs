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
use prune_core::uninstall::elevate::{ElevatedRequest, serve};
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
    s.set_rest("restorePointBeforeUninstall", json!(restore));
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
fn treats_anything_but_an_explicit_true_as_off() {
    let mut s = Settings::default();
    s.set_rest("restorePointBeforeUninstall", json!("true"));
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
    let refused = restore_point_outcome(Ok(1058));
    assert!(!refused.created && refused.reason.as_deref().is_some_and(|r| r.contains("1058")));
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

#[test]
fn serve_answers_a_request_file() {
    let d = dir("serve");
    let (req, resp) = (d.0.join("req.json"), d.0.join("resp.json"));
    fs::write(&req, serde_json::to_string(&ElevatedRequest::RestoreRegistry { files: vec![] }).unwrap()).unwrap();
    assert_eq!(serve(&req, &resp), 0);
    let answer: serde_json::Value = serde_json::from_str(&fs::read_to_string(&resp).unwrap()).unwrap();
    assert_eq!(answer, json!([]));
    // A request that is not one is answered with an error, never a crash.
    fs::write(&req, "nonsense").unwrap();
    assert_ne!(serve(&req, &resp), 0);
    let answer: serde_json::Value = serde_json::from_str(&fs::read_to_string(&resp).unwrap()).unwrap();
    assert!(answer.get("error").is_some());
}
