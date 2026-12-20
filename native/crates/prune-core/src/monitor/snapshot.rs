//! The system half of a before/after picture: Add/Remove entries, startup
//! values, services and scheduled tasks (3.x `installSnapshot.js`), and the
//! diff that says what an installer added.
//!
//! What a diff of a live machine includes is not only the installer's work, so
//! the diff keeps only what is new, and a startup value whose command changed
//! counts as new (the installer rewrote it).
use serde::{Deserialize, Serialize};

/// One Add/Remove entry.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct UninstallEntry {
    /// The key as `HKEY_LOCAL_MACHINE\...` (the trace's path).
    pub key: String,
    /// The key as `HKLM:\...` (PowerShell's spelling, kept in the trace).
    pub ps_key: String,
    pub name: String,
    pub publisher: String,
    pub version: String,
    pub install_location: String,
    pub uninstall_string: String,
    pub estimated_size: Option<u64>,
    pub system_component: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RunValue {
    pub key: String,
    pub value_name: String,
    pub data: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ServiceEntry {
    pub name: String,
    pub path_name: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct TaskEntry {
    pub name: String,
    pub path: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SystemState {
    pub uninstall: Vec<UninstallEntry>,
    pub run: Vec<RunValue>,
    pub services: Vec<ServiceEntry>,
    pub tasks: Vec<TaskEntry>,
}

const UNINSTALL_ROOTS: [(&str, &str, &str); 3] = [
    ("HKLM", "HKEY_LOCAL_MACHINE", r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
    ("HKLM", "HKEY_LOCAL_MACHINE", r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
    ("HKCU", "HKEY_CURRENT_USER", r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
];

const RUN_ROOTS: [(&str, &str); 5] = [
    ("HKCU", r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run"),
    ("HKCU", r"SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce"),
    ("HKLM", r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run"),
    ("HKLM", r"SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce"),
    ("HKLM", r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run"),
];

/// Add/Remove entries, startup values, services and scheduled tasks as they
/// are now. A part that cannot be read comes back empty, so a failed read of
/// services never loses the registry half.
#[cfg(windows)]
pub fn capture_state() -> SystemState {
    use crate::winreg::{Key, Root, Value};

    let root_of = |hive: &str| if hive == "HKLM" { Root::LocalMachine } else { Root::CurrentUser };
    let mut state = SystemState::default();

    for (hive, long, path) in UNINSTALL_ROOTS {
        let Some(root) = Key::open(root_of(hive), path) else { continue };
        for child in root.subkey_names() {
            let Some(key) = root.open_sub(&child) else { continue };
            let text = |name: &str| key.string(name).unwrap_or_default();
            let name = text("DisplayName");
            if name.is_empty() {
                continue;
            }
            let number = |name: &str| match key.value(name) {
                Some(Value::Dword(n)) => Some(u64::from(n)),
                Some(Value::Qword(n)) => Some(n),
                _ => None,
            };
            state.uninstall.push(UninstallEntry {
                key: format!(r"{long}\{path}\{child}"),
                ps_key: format!(r"{hive}:\{path}\{child}"),
                name,
                publisher: text("Publisher"),
                version: text("DisplayVersion"),
                install_location: text("InstallLocation"),
                uninstall_string: text("UninstallString"),
                estimated_size: number("EstimatedSize"),
                system_component: number("SystemComponent") == Some(1),
            });
        }
    }

    for (hive, path) in RUN_ROOTS {
        let Some(key) = Key::open(root_of(hive), path) else { continue };
        let long = if hive == "HKLM" { "HKEY_LOCAL_MACHINE" } else { "HKEY_CURRENT_USER" };
        for value_name in key.value_names() {
            let data = key.value(&value_name).map(|v| v.ps_text()).unwrap_or_default();
            state.run.push(RunValue { key: format!(r"{long}\{path}"), value_name, data });
        }
    }

    if let Some(services) = crate::leftovers::services::list_services() {
        state.services = services.into_iter().map(|s| ServiceEntry { name: s.name, path_name: s.path_name }).collect();
    }
    if let Some(tasks) = crate::leftovers::tasks::list_tasks() {
        state.tasks = tasks.into_iter().map(|t| TaskEntry { name: t.name, path: t.path }).collect();
    }
    state
}

#[cfg(not(windows))]
pub fn capture_state() -> SystemState {
    SystemState::default()
}

/// What is in `after` and not in `before`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StateDiff {
    pub uninstall: Vec<UninstallEntry>,
    pub run: Vec<RunValue>,
    pub services: Vec<ServiceEntry>,
    pub tasks: Vec<TaskEntry>,
}

pub fn diff_state(before: &SystemState, after: &SystemState) -> StateDiff {
    use std::collections::HashSet;
    let known_uninstall: HashSet<String> = before.uninstall.iter().map(|u| u.key.to_lowercase()).collect();
    let run_id =
        |r: &RunValue| format!("{}|{}|{}", r.key.to_lowercase(), r.value_name.to_lowercase(), r.data.to_lowercase());
    let known_run: HashSet<String> = before.run.iter().map(run_id).collect();
    let known_services: HashSet<String> = before.services.iter().map(|s| s.name.to_lowercase()).collect();
    let task_id = |t: &TaskEntry| format!("{}{}", t.path.to_lowercase(), t.name.to_lowercase());
    let known_tasks: HashSet<String> = before.tasks.iter().map(task_id).collect();
    StateDiff {
        uninstall: after
            .uninstall
            .iter()
            .filter(|u| !known_uninstall.contains(&u.key.to_lowercase()))
            .cloned()
            .collect(),
        run: after.run.iter().filter(|r| !known_run.contains(&run_id(r))).cloned().collect(),
        services: after.services.iter().filter(|s| !known_services.contains(&s.name.to_lowercase())).cloned().collect(),
        tasks: after.tasks.iter().filter(|t| !known_tasks.contains(&task_id(t))).cloned().collect(),
    }
}

/// The new Add/Remove entry the person installed, and what else appeared.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chosen {
    pub program: UninstallEntry,
    pub others: Vec<UninstallEntry>,
}

fn squash(text: &str) -> String {
    text.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect()
}

/// Which new Add/Remove entry is the program the person installed.
///
/// An installer sometimes adds several (a redistributable alongside the
/// program). The one whose name resembles the installer's file name wins;
/// failing that, the biggest. System components are not candidates. The
/// others are returned so the trace can say what else appeared. `None` when
/// the installer added no entry at all: a portable program.
pub fn choose_program(new_entries: &[UninstallEntry], installer: &str) -> Option<Chosen> {
    let candidates: Vec<&UninstallEntry> =
        new_entries.iter().filter(|e| !e.name.trim().is_empty() && !e.system_component).collect();
    match candidates.len() {
        0 => return None,
        1 => return Some(Chosen { program: candidates[0].clone(), others: vec![] }),
        _ => {}
    }
    let file = installer.rsplit(['\\', '/']).next().unwrap_or(installer);
    let stem = file
        .strip_suffix(".exe")
        .or_else(|| file.strip_suffix(".EXE"))
        .or_else(|| file.strip_suffix(".msi"))
        .or_else(|| file.strip_suffix(".MSI"))
        .unwrap_or(file);
    let file_name = squash(stem);
    let resembles = |e: &UninstallEntry| {
        let name = squash(&e.name);
        let head: String = file_name.chars().take(6).collect();
        name.len() >= 4 && file_name.len() >= 4 && (file_name.contains(&name) || name.contains(&head))
    };
    let by_name: Vec<&UninstallEntry> = candidates.iter().copied().filter(|e| resembles(e)).collect();
    let pool = if by_name.is_empty() { &candidates } else { &by_name };
    // The biggest, the first of equals (a stable sort, as 3.x's).
    let program = pool
        .iter()
        .copied()
        .max_by_key(|e| (e.estimated_size.unwrap_or(0), std::cmp::Reverse(index_of(&candidates, e))))?;
    let others = candidates.iter().filter(|e| !std::ptr::eq(**e, program)).map(|e| (*e).clone()).collect();
    Some(Chosen { program: program.clone(), others })
}

fn index_of(list: &[&UninstallEntry], e: &UninstallEntry) -> usize {
    list.iter().position(|x| std::ptr::eq(*x, e)).unwrap_or(0)
}
