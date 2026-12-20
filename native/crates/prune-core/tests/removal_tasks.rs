//! Scheduled task removal with a backup (`scheduledTaskRemoval.test.js`).
//! The logic runs on handed-in runners; one live test removes and restores
//! a real task this test makes under `\PruneTest-<hex>\`, and removes it.
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use prune_core::removal::model::TaskRef;
use prune_core::removal::tasks::{
    Mode, TaskOutcome, TaskWork, remove_scheduled_tasks_with, restore_scheduled_task_with, run_items, task_refusal,
};
use prune_core::uninstall::elevate::Elevation;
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
        "PruneTest-tasks-{tag}-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    Dir(p)
}
fn t(name: &str, path: &str) -> TaskRef {
    TaskRef { name: name.into(), path: path.into() }
}
fn outcome(w: &TaskWork) -> TaskOutcome {
    TaskOutcome { name: w.name.clone(), path: w.path.clone(), ..TaskOutcome::default() }
}
/// Exports and removes every task, as a working Task Scheduler would.
fn all_removed(items: &[TaskWork], _: Mode) -> Result<Vec<TaskOutcome>, String> {
    Ok(items
        .iter()
        .map(|w| {
            fs::write(&w.file, vec![1u8; 100]).unwrap();
            TaskOutcome { exported: true, removed: true, ..outcome(w) }
        })
        .collect())
}
fn no_elevation(_: &[TaskWork], _: Mode) -> Result<Vec<TaskOutcome>, Elevation> {
    panic!("asked for elevation")
}

// --------------------------------------------------------------- refusal

#[test]
fn refuses_the_tasks_windows_ships_and_schedules_itself() {
    assert_eq!(task_refusal(&t("Defrag", r"\Microsoft\Windows\Defrag\")), Some("That task belongs to Windows."));
    assert_eq!(task_refusal(&t("X", r"\microsoft\windows")), Some("That task belongs to Windows."));
}

#[test]
fn allows_a_microsoft_product_task_outside_the_windows_folder_and_an_ordinary_one() {
    assert_eq!(task_refusal(&t("Office Automatic Updates", r"\Microsoft\Office\")), None);
    assert_eq!(task_refusal(&t("AcmeUpdater", r"\")), None);
}

#[test]
fn refuses_anything_that_is_not_a_task_name_and_a_task_path() {
    assert_eq!(task_refusal(&t("", r"\")), Some("That is not a task name."));
    assert_eq!(task_refusal(&t("a\u{1}b", r"\")), Some("That is not a task name."));
    assert_eq!(task_refusal(&t(&"x".repeat(261), r"\")), Some("That is not a task name."));
    assert_eq!(task_refusal(&t("A", "Vendor")), Some("That is not a task path."));
    assert_eq!(task_refusal(&t("A", &format!(r"\{}", "x".repeat(260)))), Some("That is not a task path."));
}

// --------------------------------------------------------------- removal

#[test]
fn saves_each_definition_to_a_backup_inside_its_folder_and_lists_it() {
    let d = dir("save");
    let seen = RefCell::new(Vec::new());
    let run = |items: &[TaskWork], m: Mode| {
        seen.borrow_mut().extend(items.iter().map(|w| w.file.clone()));
        all_removed(items, m)
    };
    let r =
        remove_scheduled_tasks_with(&d.0, "Acme Tool", &[t("A", r"\Acme\"), t("B", r"\")], 1700, &run, &no_elevation);
    let backup = d.0.join("1700-Acme_Tool");
    assert_eq!(r.backup_dir.as_deref(), Some(backup.display().to_string().as_str()));
    assert_eq!(
        *seen.borrow(),
        vec![backup.join("task-0.xml").display().to_string(), backup.join("task-1.xml").display().to_string()]
    );
    assert_eq!(r.removed, vec![t("A", r"\Acme\"), t("B", r"\")]);
    let m: serde_json::Value = serde_json::from_str(&fs::read_to_string(backup.join("backup.json")).unwrap()).unwrap();
    assert_eq!(
        m,
        json!({ "kind": "scheduled-task", "programName": "Acme Tool", "createdAt": 1700,
                "tasks": [{ "name": "A", "path": r"\Acme\", "file": "task-0.xml" }, { "name": "B", "path": r"\", "file": "task-1.xml" }] })
    );
}

#[test]
fn never_passes_a_windows_task_to_the_runner() {
    let d = dir("never");
    let run = |items: &[TaskWork], m: Mode| {
        assert!(items.iter().all(|w| !w.path.to_lowercase().starts_with(r"\microsoft\windows")));
        all_removed(items, m)
    };
    let r = remove_scheduled_tasks_with(
        &d.0,
        "Acme",
        &[t("Defrag", r"\Microsoft\Windows\Defrag\"), t("A", r"\")],
        1,
        &run,
        &no_elevation,
    );
    assert_eq!(r.failed[0].reason, "That task belongs to Windows.");
    assert_eq!(r.removed.len(), 1);
}

fn deny(names: &'static [&'static str]) -> impl Fn(&[TaskWork], Mode) -> Result<Vec<TaskOutcome>, String> {
    move |items: &[TaskWork], _| {
        Ok(items
            .iter()
            .map(|w| {
                if names.contains(&w.name.as_str()) {
                    TaskOutcome { denied: true, error: Some("Access is denied.".into()), ..outcome(w) }
                } else {
                    fs::write(&w.file, vec![1u8; 100]).unwrap();
                    TaskOutcome { exported: true, removed: true, ..outcome(w) }
                }
            })
            .collect())
    }
}

#[test]
fn retries_only_the_tasks_that_were_denied_once_elevated() {
    let d = dir("retry");
    let asked = RefCell::new(Vec::new());
    let elevated = |items: &[TaskWork], m: Mode| -> Result<Vec<TaskOutcome>, Elevation> {
        asked.borrow_mut().extend(items.iter().map(|w| w.name.clone()));
        all_removed(items, m).map_err(Elevation::Failed)
    };
    let r = remove_scheduled_tasks_with(&d.0, "Acme", &[t("A", r"\"), t("B", r"\")], 1, &deny(&["B"]), &elevated);
    assert_eq!(*asked.borrow(), vec!["B"]);
    assert!(r.elevated && r.failed.is_empty());
    assert_eq!(r.removed.len(), 2);
}

#[test]
fn reports_a_declined_uac_prompt_as_such_and_leaves_the_task_alone() {
    let d = dir("declined");
    let r =
        remove_scheduled_tasks_with(&d.0, "Acme", &[t("B", r"\")], 1, &deny(&["B"]), &|_, _| Err(Elevation::Cancelled));
    assert!(r.removed.is_empty());
    assert_eq!(r.failed[0].reason, "Removing it needs administrator approval, which was declined.");
    assert!(r.failed[0].cancelled);
}

#[test]
fn denied_task_goes_to_elevated_pass_then_failed() {
    let d = dir("denied-twice");
    let still_denied = |items: &[TaskWork], m: Mode| deny(&["B"])(items, m).map_err(Elevation::Failed);
    let r = remove_scheduled_tasks_with(&d.0, "Acme", &[t("B", r"\")], 1, &deny(&["B"]), &still_denied);
    assert!(r.elevated);
    assert_eq!(r.failed[0].reason, "Access is denied.");
}

#[test]
fn does_not_ask_for_elevation_when_nothing_was_denied() {
    let d = dir("noelev");
    let r = remove_scheduled_tasks_with(&d.0, "Acme", &[t("A", r"\")], 1, &all_removed, &no_elevation);
    assert!(!r.elevated);
}

#[test]
fn reports_a_task_that_could_not_be_removed_with_the_reason_and_keeps_its_backup() {
    let d = dir("kept");
    let run = |items: &[TaskWork], _: Mode| -> Result<Vec<TaskOutcome>, String> {
        Ok(items
            .iter()
            .map(|w| {
                fs::write(&w.file, vec![1u8; 100]).unwrap();
                TaskOutcome { exported: true, error: Some("The task is running.".into()), ..outcome(w) }
            })
            .collect())
    };
    let r = remove_scheduled_tasks_with(&d.0, "Acme", &[t("A", r"\")], 1, &run, &no_elevation);
    assert_eq!(r.failed[0].reason, "The task is running.");
    assert!(r.backup_dir.is_some());
    assert!(d.0.join(r"1-Acme\backup.json").exists());
}

#[test]
fn writes_no_backup_folder_at_all_when_nothing_could_be_exported() {
    let d = dir("nothing");
    let run = |items: &[TaskWork], _: Mode| -> Result<Vec<TaskOutcome>, String> {
        Ok(items.iter().map(|w| TaskOutcome { error: Some("gone".into()), ..outcome(w) }).collect())
    };
    let r = remove_scheduled_tasks_with(&d.0, "Acme", &[t("A", r"\")], 1, &run, &no_elevation);
    assert!(r.backup_dir.is_none());
    assert!(!d.0.join("1-Acme").exists());
}

#[test]
fn survives_the_runner_failing_outright() {
    let d = dir("boom");
    let r = remove_scheduled_tasks_with(
        &d.0,
        "Acme",
        &[t("A", r"\"), t("B", r"\")],
        1,
        &|_, _| Err("boom".into()),
        &no_elevation,
    );
    assert_eq!(r.failed.iter().map(|f| f.reason.as_str()).collect::<Vec<_>>(), vec!["boom", "boom"]);
}

#[test]
fn a_task_the_runner_never_mentioned_is_not_silently_dropped() {
    let d = dir("silent");
    let r = remove_scheduled_tasks_with(&d.0, "Acme", &[t("A", r"\")], 1, &|_, _| Ok(vec![]), &no_elevation);
    assert_eq!(r.failed[0].reason, "It could not be removed.");
}

#[test]
fn does_nothing_for_an_empty_list() {
    let d = dir("empty");
    let r = remove_scheduled_tasks_with(&d.0, "Acme", &[], 1, &|_, _| panic!(), &no_elevation);
    assert!(r.removed.is_empty() && r.failed.is_empty() && r.backup_dir.is_none());
    assert_eq!(fs::read_dir(&d.0).unwrap().count(), 0);
}

// --------------------------------------------------------------- restore

fn backup(d: &Path, tasks: serde_json::Value) {
    fs::write(
        d.join("backup.json"),
        json!({ "kind": "scheduled-task", "programName": "Acme", "createdAt": 1, "tasks": tasks }).to_string(),
    )
    .unwrap();
    fs::write(d.join("task-0.xml"), [1u8; 40]).unwrap();
}

#[test]
fn re_registers_a_saved_definition_by_its_backup_folder() {
    let d = dir("restore");
    backup(&d.0, json!([{ "name": "A", "path": r"\Acme\", "file": "task-0.xml" }]));
    let seen = RefCell::new(Vec::new());
    let run = |items: &[TaskWork], m: Mode| -> Result<Vec<TaskOutcome>, String> {
        assert_eq!(m, Mode::Restore);
        seen.borrow_mut().extend(items.iter().map(|w| w.file.clone()));
        Ok(items.iter().map(|w| TaskOutcome { restored: true, ..outcome(w) }).collect())
    };
    let r = restore_scheduled_task_with(&d.0, &run, &no_elevation).unwrap();
    assert_eq!(r.restored, vec![t("A", r"\Acme\")]);
    assert_eq!(*seen.borrow(), vec![d.0.join("task-0.xml").display().to_string()]);
}

#[test]
fn retries_elevated_when_registering_was_denied() {
    let d = dir("restore-elev");
    backup(&d.0, json!([{ "name": "A", "path": r"\", "file": "task-0.xml" }]));
    let run = |items: &[TaskWork], _: Mode| -> Result<Vec<TaskOutcome>, String> {
        Ok(items.iter().map(|w| TaskOutcome { denied: true, ..outcome(w) }).collect())
    };
    let elevated = |items: &[TaskWork], _: Mode| -> Result<Vec<TaskOutcome>, Elevation> {
        Ok(items.iter().map(|w| TaskOutcome { restored: true, ..outcome(w) }).collect())
    };
    let r = restore_scheduled_task_with(&d.0, &run, &elevated).unwrap();
    assert!(r.elevated && r.restored.len() == 1);
}

#[test]
fn refuses_a_backup_folder_that_is_not_a_task_backup() {
    let d = dir("notask");
    assert_eq!(
        restore_scheduled_task_with(&d.0, &|_, _| panic!(), &no_elevation).unwrap_err(),
        "That backup has no readable list of scheduled tasks."
    );
    fs::write(d.0.join("backup.json"), r#"{"kind":"registry","files":[]}"#).unwrap();
    assert_eq!(
        restore_scheduled_task_with(&d.0, &|_, _| panic!(), &no_elevation).unwrap_err(),
        "That backup does not hold scheduled tasks."
    );
}

#[test]
fn will_not_read_a_file_outside_its_own_folder_however_the_manifest_names_it() {
    let d = dir("escape");
    backup(
        &d.0,
        json!([{ "name": "A", "path": r"\", "file": r"..\..\evil.xml" }, { "name": "B", "path": r"\", "file": r"C:\Windows\win.ini" }]),
    );
    let r = restore_scheduled_task_with(&d.0, &|_, _| panic!("nothing valid to run"), &no_elevation).unwrap();
    assert_eq!(
        r.failed.iter().map(|f| f.reason.as_str()).collect::<Vec<_>>(),
        vec!["The backup entry is not valid.", "The backup entry is not valid."]
    );
}

// ------------------------------------------------------------------ live

#[cfg(windows)]
struct LiveTask {
    folder: String,
}

#[cfg(windows)]
impl Drop for LiveTask {
    fn drop(&mut self) {
        use windows::Win32::System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx,
        };
        use windows::Win32::System::TaskScheduler::{ITaskService, TaskScheduler};
        use windows::Win32::System::Variant::VARIANT;
        use windows::core::BSTR;
        // SAFETY: test cleanup; deletes only this test's own folder and task.
        unsafe {
            let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
            if let Ok(service) = CoCreateInstance::<_, ITaskService>(&TaskScheduler, None, CLSCTX_INPROC_SERVER) {
                let e = VARIANT::default();
                if service.Connect(&e, &e, &e, &e).is_ok() {
                    if let Ok(f) = service.GetFolder(&BSTR::from(format!(r"\{}", self.folder))) {
                        let _ = f.DeleteTask(&BSTR::from("Bob's sync"), 0);
                    }
                    if let Ok(root) = service.GetFolder(&BSTR::from(r"\")) {
                        let _ = root.DeleteFolder(&BSTR::from(self.folder.as_str()), 0);
                    }
                }
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn exports_to_the_file_checks_it_removes_the_task_and_restores_it() {
    let folder = format!(
        "PruneTest-{:x}",
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    );
    let _cleanup = LiveTask { folder: folder.clone() };
    let schtasks = prune_core::system::system_program("schtasks.exe").unwrap();
    let tn = format!(r"\{folder}\Bob's sync");
    let made = std::process::Command::new(&schtasks)
        .args(["/create", "/tn", &tn, "/tr", "cmd.exe /c exit", "/sc", "once", "/st", "23:59", "/f"])
        .output()
        .unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    let exists =
        || std::process::Command::new(&schtasks).args(["/query", "/tn", &tn]).output().unwrap().status.success();
    assert!(exists());

    let d = dir("live");
    let path = format!(r"\{folder}\");
    let r = remove_scheduled_tasks_with(
        &d.0,
        "Live",
        &[t("Bob's sync", &path)],
        5,
        &|i, m| Ok(run_items(i, m)),
        &no_elevation,
    );
    assert_eq!(r.removed, vec![t("Bob's sync", &path)], "{:?}", r.failed);
    assert!(!exists());
    let backup_dir = PathBuf::from(r.backup_dir.unwrap());
    let xml = fs::read(backup_dir.join("task-0.xml")).unwrap();
    assert_eq!(&xml[..2], &[0xFF, 0xFE], "UTF-16LE with a BOM, as 3.x wrote it");
    assert!(xml.len() >= 20);

    let back = restore_scheduled_task_with(&backup_dir, &|i, m| Ok(run_items(i, m)), &no_elevation).unwrap();
    assert_eq!(back.restored.len(), 1, "{:?}", back.failed);
    assert!(exists());
}

/// `GetTask` takes a path in its name, so the path alone is not the whole
/// address: a Windows task named by its full path under the root folder got
/// through the check (found by the Phase 2b review).
#[test]
fn a_name_is_one_leaf_never_a_path_into_windows_tasks() {
    for name in [
        r"Microsoft\Windows\UpdateOrchestrator\Schedule Scan",
        r"..\Microsoft\Windows\Defrag\ScheduledDefrag",
        "a/b",
        "..",
    ] {
        assert_eq!(task_refusal(&t(name, r"\")), Some("That is not a task name."), "{name}");
    }
    assert_eq!(task_refusal(&t("AcmeUpdater", r"\")), None);
}
