//! Scheduled tasks a program left (`leftoverScan.scanScheduledTasks`).
//!
//! A task is anchored when one of its actions runs from the program's own
//! folder, named when its name or folder matches the program's name. Every
//! task Windows ships is found here too and dropped by the scan, which
//! counts it as held back.
use super::model::{Group, TaskItem};
use super::pattern::Pattern;

/// One task as `Get-ScheduledTask` reported it: `TaskName`, `TaskPath`
/// (`\` or `\Folder\`), and each action's `Execute Arguments`, trimmed and
/// joined with ` | `.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskRecord {
    pub name: String,
    pub path: String,
    pub actions: String,
    /// The first action that runs a program: what the Startup list shows.
    pub command: String,
    pub disabled: bool,
}

/// The program's folders as the scripts compared them: lower case, one
/// trailing separator.
pub(crate) fn anchor_forms(dirs: &[String]) -> Vec<String> {
    dirs.iter().map(|d| format!(r"{}\", d.to_lowercase().trim_end_matches(['\\', '/']))).collect()
}

pub fn scan_scheduled_tasks(name: &str, anchor_dirs: &[String], all: &[TaskRecord]) -> Group<TaskItem> {
    let pattern = Pattern::for_program(name, None);
    if pattern.is_none() && anchor_dirs.is_empty() {
        return Group::empty();
    }
    let anchors = anchor_forms(anchor_dirs);
    let anchored = |actions: &str| {
        !actions.is_empty() && {
            let lower = format!(r"{}\", actions.to_lowercase().trim_end_matches('\\'));
            anchors.iter().any(|a| lower.contains(a.as_str()))
        }
    };
    let named = |t: &TaskRecord| pattern.as_ref().is_some_and(|p| p.is_match(&t.name) || p.is_match(&t.path));
    let items = all
        .iter()
        .filter_map(|t| {
            let anchor = anchored(&t.actions);
            (anchor || named(t)).then(|| TaskItem {
                name: t.name.clone(),
                path: t.path.clone(),
                actions: t.actions.clone(),
                confidence: None,
                anchored: anchor,
            })
        })
        .collect();
    Group::of(items)
}

/// Every task, hidden ones included, through Task Scheduler's COM interface
/// (what `Get-ScheduledTask` wraps). A task or folder that cannot be read
/// is skipped; `None` when the service itself is out of reach, which the
/// scan reports as a check that could not run.
#[cfg(windows)]
pub fn list_tasks() -> Option<Vec<TaskRecord>> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    };
    use windows::Win32::System::TaskScheduler::{
        IExecAction, ITaskFolder, ITaskService, TASK_ENUM_HIDDEN, TASK_STATE_DISABLED, TaskScheduler,
    };
    use windows::Win32::System::Variant::VARIANT;
    use windows::core::{BSTR, Interface};

    fn walk(folder: &ITaskFolder, out: &mut Vec<TaskRecord>) {
        // SAFETY: every interface used here lives for this call.
        unsafe {
            let mut folder_path = folder.Path().map(|p| p.to_string()).unwrap_or_else(|_| "\\".to_owned());
            if !folder_path.ends_with('\\') {
                folder_path.push('\\');
            }
            if let Ok(tasks) = folder.GetTasks(TASK_ENUM_HIDDEN.0) {
                for i in 1..=tasks.Count().unwrap_or(0) {
                    let Ok(task) = tasks.get_Item(&VARIANT::from(i)) else { continue };
                    let name = task.Name().map(|n| n.to_string()).unwrap_or_default();
                    let (mut parts, mut command) = (Vec::<String>::new(), String::new());
                    if let Ok(actions) = task.Definition().and_then(|d| d.Actions()) {
                        let mut count = 0;
                        if actions.Count(&mut count).is_ok() {
                            for j in 1..=count {
                                let Ok(action) = actions.get_Item(j) else { continue };
                                let text = match action.cast::<IExecAction>() {
                                    Ok(exec) => {
                                        let (mut path, mut args) = (BSTR::new(), BSTR::new());
                                        let _ = exec.Path(&mut path);
                                        let _ = exec.Arguments(&mut args);
                                        let line = format!("{path} {args}").trim().to_owned();
                                        if command.is_empty() && !path.is_empty() {
                                            command.clone_from(&line);
                                        }
                                        line
                                    }
                                    // A COM handler or e-mail action has no Execute.
                                    Err(_) => String::new(),
                                };
                                parts.push(text);
                            }
                        }
                    }
                    out.push(TaskRecord {
                        name,
                        path: folder_path.clone(),
                        actions: parts.join(" | "),
                        command,
                        disabled: task.State().is_ok_and(|s| s == TASK_STATE_DISABLED),
                    });
                }
            }
            if let Ok(subs) = folder.GetFolders(0) {
                for i in 1..=subs.Count().unwrap_or(0) {
                    if let Ok(sub) = subs.get_Item(&VARIANT::from(i)) {
                        walk(&sub, out);
                    }
                }
            }
        }
    }

    fn read() -> Option<Vec<TaskRecord>> {
        let mut out = Vec::new();
        // SAFETY: the interfaces live for this function and nothing outlives them.
        unsafe {
            let service = CoCreateInstance::<_, ITaskService>(&TaskScheduler, None, CLSCTX_INPROC_SERVER).ok()?;
            let empty = VARIANT::default();
            service.Connect(&empty, &empty, &empty, &empty).ok()?;
            let root = service.GetFolder(&BSTR::from("\\")).ok()?;
            walk(&root, &mut out);
        }
        Some(out)
    }

    // SAFETY: COM is initialized before any interface exists and, when this
    // call did the initializing, uninitialized after `read` has dropped them.
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let out = read();
        if initialized {
            CoUninitialize();
        }
        out
    }
}

#[cfg(not(windows))]
pub fn list_tasks() -> Option<Vec<TaskRecord>> {
    None
}
