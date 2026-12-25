//! Removing scheduled tasks, with a backup (`scheduledTaskRemoval.js`).
//!
//! A task has no Recycle Bin, so its definition is exported to
//! `task-backups\<ms>-<program>\task-<n>.xml` (UTF-16LE, as 3.x wrote it)
//! and checked before the task is unregistered. A task the system protects
//! goes to one elevated pass for all of them, a single UAC prompt. Windows'
//! own tasks are refused outright. Every task is reported, removed or not.
use std::path::{Component, Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::backups::{RestoreFailure, TaskRestoreSummary};
use super::model::TaskRef;
use super::quarantine::safe_segment;
use crate::uninstall::elevate::{ElevatedRequest, Elevation};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Remove,
    Restore,
}

/// One task to work on, and the backup file it is exported to or
/// re-registered from.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskWork {
    pub name: String,
    pub path: String,
    pub file: String,
}

/// What happened to one task (the JSON 3.x's task script printed).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TaskOutcome {
    pub name: String,
    pub path: String,
    pub exported: bool,
    pub removed: bool,
    pub restored: bool,
    /// Refused for lack of rights: worth one elevated retry.
    pub denied: bool,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskFailure {
    pub name: String,
    pub path: String,
    pub reason: String,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cancelled: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskRemoval {
    pub removed: Vec<TaskRef>,
    pub failed: Vec<TaskFailure>,
    pub backup_dir: Option<String>,
    pub elevated: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskRestore {
    pub restored: Vec<TaskRef>,
    pub failed: Vec<TaskFailure>,
    pub elevated: bool,
}

pub type Runner<'a> = &'a dyn Fn(&[TaskWork], Mode) -> Result<Vec<TaskOutcome>, String>;
pub type ElevatedRunner<'a> = &'a dyn Fn(&[TaskWork], Mode) -> Result<Vec<TaskOutcome>, Elevation>;

/// Why this task must not be touched, or `None`.
pub fn task_refusal(task: &TaskRef) -> Option<&'static str> {
    let bad = |s: &str| s.chars().count() > 260 || s.chars().any(|c| (c as u32) < 0x20);
    // A name is one leaf. `GetTask` reads a path in it, so a name such as
    // `Microsoft\Windows\Defrag\ScheduledDefrag` under the path `\` used to
    // pass the check on the path alone and reach a Windows task.
    if task.name.is_empty() || bad(&task.name) || task.name.contains(['\\', '/']) || task.name == ".." {
        return Some("That is not a task name.");
    }
    if !task.path.starts_with('\\') || bad(&task.path) {
        return Some("That is not a task path.");
    }
    let lower = task.path.to_lowercase();
    if lower == r"\microsoft\windows" || lower.starts_with(r"\microsoft\windows\") {
        return Some("That task belongs to Windows.");
    }
    None
}

fn key(name: &str, path: &str) -> (String, String) {
    (name.to_owned(), path.to_owned())
}

fn failure(w: &TaskWork, reason: impl Into<String>) -> TaskFailure {
    TaskFailure { name: w.name.clone(), path: w.path.clone(), reason: reason.into(), cancelled: false }
}

fn declined(w: &TaskWork, e: &Elevation, doing: &str) -> TaskFailure {
    match e {
        Elevation::Cancelled => TaskFailure {
            reason: format!("{doing} it needs administrator approval, which was declined."),
            cancelled: true,
            ..failure(w, "")
        },
        Elevation::Failed(m) => failure(w, format!("{doing} it needs administrator approval: {m}")),
    }
}

/// Exports and unregisters each task into a new backup folder under
/// `root`. Reports rather than fails.
pub fn remove_scheduled_tasks_with(
    root: &Path,
    program_name: &str,
    tasks: &[TaskRef],
    now_ms: u64,
    run: Runner<'_>,
    run_elevated: ElevatedRunner<'_>,
) -> TaskRemoval {
    let mut out = TaskRemoval::default();
    let mut candidates = Vec::new();
    for task in tasks {
        match task_refusal(task) {
            Some(reason) => out.failed.push(TaskFailure {
                name: task.name.clone(),
                path: task.path.clone(),
                reason: reason.into(),
                cancelled: false,
            }),
            None => candidates.push(task.clone()),
        }
    }
    if candidates.is_empty() {
        return out;
    }
    let backup_dir = root.join(format!("{now_ms}-{}", safe_segment(program_name)));
    let _ = std::fs::create_dir_all(&backup_dir);
    let items: Vec<TaskWork> = candidates
        .iter()
        .enumerate()
        .map(|(i, t)| TaskWork {
            name: t.name.clone(),
            path: t.path.clone(),
            file: backup_dir.join(format!("task-{i}.xml")).display().to_string(),
        })
        .collect();

    let mut done = std::collections::HashSet::new();
    let settle = |results: Vec<TaskOutcome>,
                  last: bool,
                  out: &mut TaskRemoval,
                  done: &mut std::collections::HashSet<(String, String)>|
     -> Vec<TaskWork> {
        let mut denied = Vec::new();
        for r in results {
            let Some(item) = items.iter().find(|w| key(&w.name, &w.path) == key(&r.name, &r.path)) else { continue };
            if r.removed {
                out.removed.push(TaskRef { name: item.name.clone(), path: item.path.clone() });
                done.insert(key(&item.name, &item.path));
            } else if r.denied && !last {
                denied.push(item.clone());
            } else {
                out.failed.push(failure(item, r.error.unwrap_or_else(|| "It could not be removed.".into())));
                done.insert(key(&item.name, &item.path));
            }
        }
        denied
    };

    let denied = match run(&items, Mode::Remove) {
        Ok(results) => {
            let denied = settle(results, false, &mut out, &mut done);
            // A task the runner never mentioned is not silently dropped.
            for w in &items {
                if !done.contains(&key(&w.name, &w.path)) && !denied.contains(w) {
                    out.failed.push(failure(w, "It could not be removed."));
                }
            }
            denied
        }
        Err(e) => {
            out.failed.extend(items.iter().map(|w| failure(w, e.clone())));
            Vec::new()
        }
    };

    if !denied.is_empty() {
        out.elevated = true;
        match run_elevated(&denied, Mode::Remove) {
            Ok(results) => {
                settle(results, true, &mut out, &mut done);
                for w in &denied {
                    if !done.contains(&key(&w.name, &w.path)) {
                        out.failed.push(failure(w, "It could not be removed."));
                    }
                }
            }
            Err(e) => out.failed.extend(denied.iter().map(|w| declined(w, &e, "Removing"))),
        }
    }

    // The manifest lists only the tasks whose definition really is on disk.
    let saved: Vec<Value> = items
        .iter()
        .enumerate()
        .filter(|(_, w)| std::fs::metadata(&w.file).is_ok_and(|m| m.len() > 0))
        .map(|(i, w)| json!({ "name": w.name, "path": w.path, "file": format!("task-{i}.xml") }))
        .collect();
    if saved.is_empty() {
        let _ = std::fs::remove_dir_all(&backup_dir);
        return out;
    }
    let manifest =
        json!({ "kind": "scheduled-task", "programName": program_name, "createdAt": now_ms, "tasks": saved });
    if let Ok(text) = serde_json::to_string_pretty(&manifest) {
        let _ = std::fs::write(backup_dir.join("backup.json"), text);
    }
    out.backup_dir = Some(backup_dir.display().to_string());
    out
}

/// `..` and `.` resolved on the text alone: the file must lie inside the
/// backup folder however the manifest names it.
fn lexical(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in path.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// Re-registers the tasks saved in one backup folder.
pub fn restore_scheduled_task_with(
    dir: &Path,
    run: Runner<'_>,
    run_elevated: ElevatedRunner<'_>,
) -> Result<TaskRestore, String> {
    let manifest: Value = std::fs::read_to_string(dir.join("backup.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .ok_or("That backup has no readable list of scheduled tasks.")?;
    let tasks = manifest["tasks"]
        .as_array()
        .filter(|_| manifest["kind"] == "scheduled-task")
        .ok_or("That backup does not hold scheduled tasks.")?;

    let mut out = TaskRestore::default();
    let base = lexical(dir);
    let mut items = Vec::new();
    for t in tasks {
        let task = TaskRef {
            name: t["name"].as_str().unwrap_or_default().into(),
            path: t["path"].as_str().unwrap_or_default().into(),
        };
        let file = t["file"].as_str().map(|f| lexical(&dir.join(f)));
        match file {
            Some(f) if task_refusal(&task).is_none() && f.parent() == Some(base.as_path()) => {
                items.push(TaskWork { name: task.name, path: task.path, file: f.display().to_string() })
            }
            _ => out.failed.push(TaskFailure {
                name: task.name,
                path: task.path,
                reason: "The backup entry is not valid.".into(),
                cancelled: false,
            }),
        }
    }
    if items.is_empty() {
        return Ok(out);
    }
    let mut denied = Vec::new();
    match run(&items, Mode::Restore) {
        Ok(results) => {
            for r in results {
                let Some(item) = items.iter().find(|w| key(&w.name, &w.path) == key(&r.name, &r.path)) else {
                    continue;
                };
                if r.restored {
                    out.restored.push(TaskRef { name: item.name.clone(), path: item.path.clone() });
                } else if r.denied {
                    denied.push(item.clone());
                } else {
                    out.failed.push(failure(item, r.error.unwrap_or_else(|| "It could not be restored.".into())));
                }
            }
        }
        Err(e) => {
            out.failed.extend(items.iter().map(|w| failure(w, e.clone())));
            return Ok(out);
        }
    }
    if !denied.is_empty() {
        out.elevated = true;
        match run_elevated(&denied, Mode::Restore) {
            Ok(results) => {
                for r in results {
                    let Some(item) = denied.iter().find(|w| key(&w.name, &w.path) == key(&r.name, &r.path)) else {
                        continue;
                    };
                    if r.restored {
                        out.restored.push(TaskRef { name: item.name.clone(), path: item.path.clone() });
                    } else {
                        out.failed.push(failure(item, r.error.unwrap_or_else(|| "It could not be restored.".into())));
                    }
                }
            }
            Err(e) => out.failed.extend(denied.iter().map(|w| declined(w, &e, "Restoring"))),
        }
    }
    Ok(out)
}

fn in_process(items: &[TaskWork], mode: Mode) -> Result<Vec<TaskOutcome>, String> {
    Ok(run_items(items, mode))
}

/// The elevated copy of Prune doing the same work.
fn elevated(items: &[TaskWork], mode: Mode) -> Result<Vec<TaskOutcome>, Elevation> {
    let values: Vec<Value> = items.iter().filter_map(|w| serde_json::to_value(w).ok()).collect();
    let request = match mode {
        Mode::Remove => ElevatedRequest::RemoveTasks { items: values },
        Mode::Restore => ElevatedRequest::RestoreTasks { items: values },
    };
    let answer = crate::uninstall::elevate::run(&request)?;
    serde_json::from_value(answer).map_err(|e| Elevation::Failed(e.to_string()))
}

/// Into the app's task backup folder, with the real Task Scheduler.
pub fn remove_scheduled_tasks(program_name: &str, tasks: &[TaskRef]) -> TaskRemoval {
    let now =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    remove_scheduled_tasks_with(&crate::data_dirs::task_backup_root(), program_name, tasks, now, &in_process, &elevated)
}

/// What the Backup Manager's restore takes.
pub fn restore_scheduled_task(dir: &Path) -> TaskRestoreSummary {
    match restore_scheduled_task_with(dir, &in_process, &elevated) {
        Ok(r) => TaskRestoreSummary {
            restored: r.restored.len(),
            failed: r
                .failed
                .into_iter()
                .map(|f| RestoreFailure {
                    what: format!("{}{}", f.path, f.name),
                    reason: f.reason,
                    cancelled: f.cancelled,
                })
                .collect(),
            elevated: r.elevated,
        },
        Err(reason) => TaskRestoreSummary {
            restored: 0,
            failed: vec![RestoreFailure { what: dir.display().to_string(), reason, cancelled: false }],
            elevated: false,
        },
    }
}

/// The work itself, through Task Scheduler's COM interface (what 3.x's
/// `Export-ScheduledTask`, `Unregister-ScheduledTask` and
/// `Register-ScheduledTask -Xml` wrap). Answers one outcome per task.
#[cfg(windows)]
pub fn run_items(items: &[TaskWork], mode: Mode) -> Vec<TaskOutcome> {
    use windows::Win32::Foundation::E_ACCESSDENIED;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    };
    use windows::Win32::System::TaskScheduler::{ITaskService, TASK_CREATE_OR_UPDATE, TASK_LOGON_NONE, TaskScheduler};
    use windows::Win32::System::Variant::VARIANT;
    use windows::core::BSTR;

    fn folder_of(path: &str) -> String {
        let trimmed = path.trim_end_matches('\\');
        if trimmed.is_empty() { r"\".to_owned() } else { trimmed.to_owned() }
    }

    fn one(service: &ITaskService, w: &TaskWork, mode: Mode, out: &mut TaskOutcome) -> windows::core::Result<()> {
        // SAFETY: interfaces used within this call only.
        unsafe {
            match mode {
                Mode::Remove => {
                    let folder = service.GetFolder(&BSTR::from(folder_of(&w.path)))?;
                    let task = folder.GetTask(&BSTR::from(w.name.as_str()))?;
                    let xml = task.Xml()?;
                    let mut bytes = vec![0xFF, 0xFE];
                    bytes.extend(xml.to_string().encode_utf16().flat_map(u16::to_le_bytes));
                    std::fs::write(&w.file, &bytes)
                        .map_err(|e| windows::core::Error::new(windows::core::HRESULT(-1), e.to_string()))?;
                    if std::fs::metadata(&w.file).map(|m| m.len()).unwrap_or(0) < 20 {
                        return Err(windows::core::Error::new(
                            windows::core::HRESULT(-1),
                            "The task definition could not be saved.",
                        ));
                    }
                    out.exported = true;
                    folder.DeleteTask(&BSTR::from(w.name.as_str()), 0)?;
                    out.removed = true;
                }
                Mode::Restore => {
                    let bytes = std::fs::read(&w.file)
                        .map_err(|e| windows::core::Error::new(windows::core::HRESULT(-1), e.to_string()))?;
                    let body = bytes.strip_prefix(&[0xFF, 0xFE]).unwrap_or(&bytes);
                    let wide: Vec<u16> = body.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).collect();
                    let xml = String::from_utf16_lossy(&wide);
                    let root = service.GetFolder(&BSTR::from(r"\"))?;
                    let empty = VARIANT::default();
                    root.RegisterTask(
                        &BSTR::from(format!("{}{}", w.path, w.name)),
                        &BSTR::from(xml),
                        TASK_CREATE_OR_UPDATE.0,
                        &empty,
                        &empty,
                        TASK_LOGON_NONE,
                        &empty,
                    )?;
                    out.restored = true;
                }
            }
        }
        Ok(())
    }

    fn all(items: &[TaskWork], mode: Mode) -> Vec<TaskOutcome> {
        let base = |w: &TaskWork| TaskOutcome { name: w.name.clone(), path: w.path.clone(), ..TaskOutcome::default() };
        // SAFETY: the service lives for this function.
        let service = unsafe {
            CoCreateInstance::<_, ITaskService>(&TaskScheduler, None, CLSCTX_INPROC_SERVER).and_then(|s| {
                let e = VARIANT::default();
                s.Connect(&e, &e, &e, &e).map(|()| s)
            })
        };
        let service = match service {
            Ok(s) => s,
            Err(e) => return items.iter().map(|w| TaskOutcome { error: Some(e.message()), ..base(w) }).collect(),
        };
        items
            .iter()
            .map(|w| {
                let mut out = base(w);
                if let Err(e) = one(&service, w, mode, &mut out) {
                    out.denied = e.code() == E_ACCESSDENIED;
                    out.error = Some(e.message());
                }
                out
            })
            .collect()
    }

    // SAFETY: balanced below.
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let out = all(items, mode);
        if initialized {
            CoUninitialize();
        }
        out
    }
}

#[cfg(not(windows))]
pub fn run_items(items: &[TaskWork], _: Mode) -> Vec<TaskOutcome> {
    items
        .iter()
        .map(|w| TaskOutcome {
            name: w.name.clone(),
            path: w.path.clone(),
            error: Some("Windows only".into()),
            ..TaskOutcome::default()
        })
        .collect()
}
