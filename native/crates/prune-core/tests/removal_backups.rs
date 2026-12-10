//! The Backup Manager's engine (`backups.test.js`, `routes/backups.test.js`):
//! registry exports made before an uninstall and the definitions of
//! removed scheduled tasks, listed, restored and deleted. The import, the
//! elevated retry and the task restorer are handed in.
use std::cell::RefCell;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use prune_core::removal::backups::{Backups, RestoreFailure, TaskRestoreSummary, parse_backup_id};
use prune_core::uninstall::elevate::{ElevatedRequest, Elevation};
use serde_json::{Value, json};

struct B(PathBuf, Backups);
impl Drop for B {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn backups(tag: &str) -> B {
    static N: AtomicU64 = AtomicU64::new(0);
    let base = std::env::temp_dir().join(format!(
        "PruneTest-bk-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&base);
    let b = Backups { registry_root: base.join("registry-backups"), task_root: base.join("task-backups") };
    fs::create_dir_all(&b.registry_root).unwrap();
    fs::create_dir_all(&b.task_root).unwrap();
    B(base, b)
}
fn put(dir: &Path, name: &str, bytes: usize) {
    fs::create_dir_all(dir).unwrap();
    fs::write(dir.join(name), vec![0u8; bytes]).unwrap();
}
fn registry_backup(b: &B, folder: &str, program: Option<&str>, created: u64) -> PathBuf {
    let dir = b.1.registry_root.join(folder);
    put(&dir, "1-HKLM_SOFTWARE.reg", 10);
    put(&dir, "2-HKCU_Software.reg", 20);
    if let Some(p) = program {
        fs::write(
            dir.join("backup.json"),
            json!({ "kind": "registry", "programName": p, "createdAt": created, "files": [] }).to_string(),
        )
        .unwrap();
    }
    dir
}
fn task_backup(b: &B, folder: &str, program: &str, created: u64) -> PathBuf {
    let dir = b.1.task_root.join(folder);
    put(&dir, "task-0.xml", 5);
    fs::write(
        dir.join("backup.json"),
        json!({ "kind": "scheduled-task", "programName": program, "createdAt": created, "tasks": [{ "name": "Updater", "path": r"\Vendor\" }] }).to_string(),
    )
    .unwrap();
    dir
}

#[test]
fn lists_registry_and_task_backups_newest_first() {
    let b = backups("list");
    registry_backup(&b, "2000-Acme", Some("Acme"), 2000);
    task_backup(&b, "3000-Zed", "Zed", 3000);
    let list = b.1.list();
    assert_eq!(list.iter().map(|x| x.id.as_str()).collect::<Vec<_>>(), vec!["task:3000-Zed", "registry:2000-Acme"]);
    assert_eq!(
        (list[0].kind.as_str(), list[0].size_bytes, list[0].program_name.as_str()),
        ("scheduled-task", 5, "Zed")
    );
    assert_eq!(list[0].items, vec![r"\Vendor\Updater"]);
    assert_eq!((list[1].kind.as_str(), list[1].size_bytes, list[1].item_count), ("registry", 30, 2));
}

#[test]
fn reads_an_older_registry_backup_with_no_manifest_from_its_folder() {
    let b = backups("old");
    registry_backup(&b, "1500-Old_App", None, 0);
    let x = &b.1.list()[0];
    assert_eq!((x.program_name.as_str(), x.created_at), ("Old_App", 1500));
    assert_eq!(x.items, vec!["1-HKLM_SOFTWARE.reg", "2-HKCU_Software.reg"]);
}

#[test]
fn skips_folders_that_are_not_backups_and_survives_a_missing_root() {
    let b = backups("skip");
    fs::create_dir_all(b.1.registry_root.join("junk")).unwrap();
    fs::create_dir_all(b.1.registry_root.join("123-NoRegFiles")).unwrap();
    let tdir = b.1.task_root.join("9-NotATask");
    fs::create_dir_all(&tdir).unwrap();
    fs::write(tdir.join("backup.json"), r#"{"kind":"registry"}"#).unwrap();
    assert!(b.1.list().is_empty());
    let none = Backups { registry_root: b.0.join("missing1"), task_root: b.0.join("missing2") };
    assert!(none.list().is_empty());
}

#[test]
fn accepts_kind_folder_for_the_two_kinds_and_refuses_anything_that_could_leave() {
    assert_eq!(parse_backup_id("registry:1700-Acme").map(|p| p.kind), Some("registry"));
    assert_eq!(parse_backup_id("task:1700-Acme_Tool.v2").map(|p| p.kind), Some("scheduled-task"));
    for bad in [
        "registry:../x",
        r"registry:..\x",
        "other:1-x",
        "registry:1-x/../..",
        "registry:abc",
        "registry:",
        "task:1-a b",
        "",
    ] {
        assert!(parse_backup_id(bad).is_none(), "{bad}");
    }
}

fn no_elevation(_: &ElevatedRequest) -> Result<Value, Elevation> {
    panic!("asked for elevation");
}
fn no_tasks(_: &Path) -> TaskRestoreSummary {
    panic!("asked the task restorer");
}

#[test]
fn re_imports_each_reg_file_of_a_registry_backup_without_elevation_when_nothing_failed() {
    let b = backups("import");
    registry_backup(&b, "2000-Acme", Some("Acme"), 2000);
    let imported = RefCell::new(Vec::new());
    let run = |f: &Path| -> io::Result<()> {
        imported.borrow_mut().push(f.file_name().unwrap().to_string_lossy().into_owned());
        Ok(())
    };
    let r = b.1.restore("registry:2000-Acme", &run, &no_elevation, &no_tasks).unwrap();
    assert_eq!(*imported.borrow(), vec!["1-HKLM_SOFTWARE.reg", "2-HKCU_Software.reg"]);
    assert_eq!((r.restored, r.failed.len(), r.elevated), (2, 0, false));
}

#[test]
fn retries_only_the_files_that_failed_in_one_elevated_pass() {
    let b = backups("retry");
    registry_backup(&b, "2000-Acme", Some("Acme"), 2000);
    let run = |f: &Path| -> io::Result<()> {
        if f.to_string_lossy().contains("HKLM") { Err(io::Error::other("denied")) } else { Ok(()) }
    };
    let asked = RefCell::new(None);
    let elevate = |req: &ElevatedRequest| -> Result<Value, Elevation> {
        *asked.borrow_mut() = Some(req.clone());
        let ElevatedRequest::RestoreRegistry { files } = req else { panic!() };
        Ok(Value::Array(files.iter().map(|f| json!({ "file": f, "ok": true })).collect()))
    };
    let r = b.1.restore("registry:2000-Acme", &run, &elevate, &no_tasks).unwrap();
    let ElevatedRequest::RestoreRegistry { files } = asked.borrow().clone().unwrap() else { panic!() };
    assert_eq!(files.len(), 1);
    assert!(files[0].ends_with("1-HKLM_SOFTWARE.reg"));
    assert_eq!((r.restored, r.failed.len(), r.elevated), (2, 0, true));
}

#[test]
fn reports_a_declined_administrator_prompt_and_what_did_restore() {
    let b = backups("declined");
    registry_backup(&b, "2000-Acme", Some("Acme"), 2000);
    let run = |f: &Path| -> io::Result<()> {
        if f.to_string_lossy().contains("HKLM") { Err(io::Error::other("denied")) } else { Ok(()) }
    };
    let r = b.1.restore("registry:2000-Acme", &run, &|_| Err(Elevation::Cancelled), &no_tasks).unwrap();
    assert_eq!(r.restored, 1);
    assert_eq!(
        r.failed,
        vec![RestoreFailure {
            what: "1-HKLM_SOFTWARE.reg".into(),
            reason: "Restoring it needs administrator approval, which was declined.".into(),
            cancelled: true,
        }]
    );
}

#[test]
fn puts_scheduled_tasks_back_through_the_task_restorer() {
    let b = backups("tasks");
    let dir = task_backup(&b, "3000-Zed", "Zed", 3000);
    let asked = RefCell::new(PathBuf::new());
    let restore_tasks = |d: &Path| {
        *asked.borrow_mut() = d.to_path_buf();
        TaskRestoreSummary { restored: 1, failed: vec![], elevated: false }
    };
    let r = b.1.restore("task:3000-Zed", &|_| panic!(), &no_elevation, &restore_tasks).unwrap();
    assert_eq!(*asked.borrow(), dir);
    assert_eq!((r.kind.as_str(), r.restored), ("scheduled-task", 1));
}

#[test]
fn refuses_a_backup_that_does_not_exist_or_an_id_that_is_not_one() {
    let b = backups("refuse");
    for id in ["registry:1-Nope", "registry:../../x"] {
        assert_eq!(b.1.restore(id, &|_| Ok(()), &no_elevation, &no_tasks).unwrap_err(), "There is no such backup.");
    }
}

#[test]
fn removes_the_whole_backup_folder_and_never_a_path_outside_the_roots() {
    let b = backups("delete");
    let dir = registry_backup(&b, "2000-Acme", Some("Acme"), 2000);
    let r = b.1.delete("registry:2000-Acme");
    assert!(r.deleted && r.freed_bytes == 30);
    assert!(!dir.exists());
    let again = b.1.delete("registry:2000-Acme");
    assert!(!again.deleted && again.freed_bytes == 0);
    let outside = b.0.join("keep-me");
    fs::create_dir_all(&outside).unwrap();
    assert!(!b.1.delete("registry:../keep-me").deleted);
    assert!(outside.exists());
}
