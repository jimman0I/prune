//! Reading every startup entry (`startupItems.js`, `startupDetails.js`).
use std::collections::{HashMap, HashSet};
use std::path::Path;

use super::approved::{self, KINDS};
use super::model::{Item, Raw, Source, normalize};
use super::places::RunKey;
use crate::leftovers::{services::ServiceRecord, tasks::TaskRecord};
use crate::programs::collate::{Mode, compare};
use crate::programs::running::{ProcessInfo, list_processes};
use crate::programs::versions::read_version_fields;

/// The services Prune set to manual itself.
pub fn switched_off_services(file: &Path) -> Vec<String> {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    let names: Vec<serde_json::Value> = serde_json::from_str(&text).unwrap_or_default();
    names.iter().filter_map(|n| n.as_str()).filter(|n| !n.is_empty()).map(str::to_owned).collect()
}

/// Notes that `name` was switched off here, or back on.
pub fn note_service(file: &Path, name: &str, off: bool) -> std::io::Result<()> {
    let mut names = switched_off_services(file);
    names.retain(|n| !n.eq_ignore_ascii_case(name));
    if off {
        names.push(name.to_owned());
    }
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(file, serde_json::to_string(&names)?)
}

/// The Run keys' values.
#[cfg(windows)]
pub fn registry_entries(keys: &[RunKey]) -> Vec<Raw> {
    let mut out = Vec::new();
    for key in keys {
        let Some(open) = super::change::open_key(key.path) else { continue };
        for name in open.value_names() {
            let command = open.value(&name).map(|v| v.ps_text()).unwrap_or_default();
            out.push(Raw {
                name,
                command,
                machine: key.machine(),
                location: key.location,
                registry_key: Some(key.path),
                ..Raw::default()
            });
        }
    }
    out
}

/// The files in a Startup folder. Windows files its decision under the file's
/// whole name, `FxSound.lnk`; the list shows `FxSound`.
pub fn folder_entries(folder: &Path, machine: bool) -> Vec<Raw> {
    let Ok(files) = std::fs::read_dir(folder) else { return Vec::new() };
    let entry = |f: std::fs::DirEntry| {
        let file = f.file_name().to_string_lossy().into_owned();
        // `Get-ChildItem` leaves hidden files out, `desktop.ini` first of all.
        if !f.file_type().ok()?.is_file() || hidden(&f) || file.eq_ignore_ascii_case("desktop.ini") {
            return None;
        }
        let name = f.path().file_stem()?.to_string_lossy().into_owned();
        Some(Raw {
            name,
            approved_name: Some(file),
            command: f.path().display().to_string(),
            machine,
            location: "Startup folder",
            source: Source::Folder,
            ..Raw::default()
        })
    };
    files.flatten().filter_map(entry).collect()
}

#[cfg(windows)]
fn hidden(entry: &std::fs::DirEntry) -> bool {
    use std::os::windows::fs::MetadataExt;
    entry.metadata().is_ok_and(|m| m.file_attributes() & 2 != 0)
}

#[cfg(not(windows))]
fn hidden(_: &std::fs::DirEntry) -> bool {
    false
}

/// Tasks someone installed: everything outside Windows' own folder that runs a program.
pub fn task_entries(tasks: Vec<TaskRecord>) -> Vec<Raw> {
    let theirs = |t: &TaskRecord| !t.path.to_lowercase().starts_with(r"\microsoft\") && !t.command.is_empty();
    let entry = |t: TaskRecord| Raw {
        key: Some(format!("{}{}", t.path, t.name)),
        name: t.name,
        command: t.command,
        machine: true,
        location: "Scheduled task",
        source: Source::Task,
        enabled: Some(!t.disabled),
        ..Raw::default()
    };
    tasks.into_iter().filter(theirs).map(entry).collect()
}

/// Services that start by themselves and are not Windows' own, and the ones
/// switched off here, which would otherwise leave the list for good.
pub fn service_entries(services: Vec<ServiceRecord>, switched_off: &[String], system32: &str) -> Vec<Raw> {
    let system = format!(r"{}\", system32.to_lowercase().trim_end_matches('\\'));
    let ours = |s: &ServiceRecord| {
        (s.automatic || switched_off.iter().any(|n| n.eq_ignore_ascii_case(&s.name)))
            && !s.path_name.is_empty()
            && !s.path_name.trim_start_matches('"').to_lowercase().starts_with(&system)
    };
    let entry = |s: ServiceRecord| Raw {
        name: s.display_name,
        key: Some(s.name),
        command: s.path_name,
        machine: true,
        location: "Service",
        source: Source::Service,
        enabled: Some(s.automatic),
        ..Raw::default()
    };
    services.into_iter().filter(ours).map(entry).collect()
}

#[cfg(windows)]
fn appx_entries() -> Vec<Raw> {
    use crate::winreg::{Key, Root, Value};
    let mut out = Vec::new();
    let Some(root) = Key::open(Root::CurrentUser, super::places::APPX_ROOT) else { return out };
    for package in root.subkey_names() {
        let Some(key) = root.open_sub(&package) else { continue };
        for task in key.subkey_names() {
            let Some(Value::Dword(state)) = key.open_sub(&task).and_then(|k| k.value("State")) else { continue };
            out.push(Raw {
                name: package.split('_').next().unwrap_or("").to_owned(),
                key: Some(format!(r"{package}\{task}")),
                location: "Windows app",
                source: Source::Appx,
                // 0 and 1 are the two ways of being off.
                enabled: Some(state == 2),
                ..Raw::default()
            });
        }
    }
    out
}

/// Windows' own on/off records: `(machine, kind, name in lower case)` to bytes.
pub type Decisions = HashMap<(bool, &'static str, String), Vec<u8>>;

#[cfg(windows)]
pub fn decisions(root: &str) -> Decisions {
    use crate::winreg::{Key, Root, Value};
    let mut out = Decisions::new();
    for (hive, machine) in [(Root::CurrentUser, false), (Root::LocalMachine, true)] {
        for kind in KINDS {
            let Some(key) = Key::open(hive, &format!(r"{root}\{kind}")) else { continue };
            for name in key.value_names() {
                if let Some(Value::Binary(bytes)) = key.value(&name) {
                    out.insert((machine, kind, name.to_lowercase()), bytes);
                }
            }
        }
    }
    out
}

/// The entries with what Windows decided about each.
pub fn settle(raw: Vec<Raw>, decisions: &Decisions) -> Vec<Item> {
    raw.into_iter()
        .filter_map(|r| {
            let says = r.enabled;
            let mut item = normalize(r)?;
            if says.is_none()
                && let Some(kind) = approved::kind_for(&item)
            {
                let key = (item.machine, kind, item.approved_name.to_lowercase());
                item.enabled = approved::is_enabled(decisions.get(&key).map(Vec::as_slice));
            }
            Some(item)
        })
        .collect()
}

fn clean(text: &str) -> Option<String> {
    let text: String = text.chars().map(|c| if c < ' ' { ' ' } else { c }).collect();
    Some(text.trim().to_owned()).filter(|t| !t.is_empty())
}

/// What each program says it is, and whether it is running: by its path, or by
/// its name where Windows will not tell a process's path.
pub fn describe(items: &mut [Item], processes: &[ProcessInfo]) {
    let paths: HashSet<String> = processes.iter().map(|p| p.path.to_lowercase()).collect();
    let names: HashSet<String> = processes.iter().map(|p| format!("{}.exe", p.name.to_lowercase())).collect();
    let mut known: HashMap<String, (Option<String>, Option<String>)> = HashMap::new();
    for item in items {
        let Some(exe) = &item.executable else { continue };
        let (description, publisher) = known
            .entry(exe.to_lowercase())
            .or_insert_with(|| {
                // A bare name would be looked for along the search path, and
                // answer for whatever is found there.
                let fields = item
                    .exists
                    .filter(|there| *there)
                    .and_then(|_| read_version_fields(exe, ["FileDescription", "CompanyName"]));
                fields.map_or((None, None), |[d, p]| (clean(&d), clean(&p)))
            })
            .clone();
        let lower = exe.to_lowercase();
        let leaf = lower.rsplit(['\\', '/']).next().unwrap_or("");
        (item.description, item.publisher) = (description, publisher);
        item.running = paths.contains(&lower) || names.contains(leaf);
    }
}

/// Broken first, then by name.
pub fn sort(items: &mut [Item]) {
    items.sort_by(|a, b| b.broken().cmp(&a.broken()).then_with(|| compare(&a.name, &b.name, Mode::Default)));
}

#[cfg(windows)]
fn entries() -> Vec<Item> {
    use super::places::{RUN_KEYS, startup_folder};
    let system32 = crate::system::system_directory().map(|d| d.display().to_string()).unwrap_or_default();
    // Tasks and services each take a while and do not depend on each other.
    let (tasks, services, mut raw) = std::thread::scope(|scope| {
        let tasks = scope.spawn(|| crate::leftovers::tasks::list_tasks().unwrap_or_default());
        let services = scope.spawn(|| crate::leftovers::services::list_services().unwrap_or_default());
        let mut raw = registry_entries(&RUN_KEYS);
        for machine in [false, true] {
            raw.extend(startup_folder(machine).map(|f| folder_entries(&f, machine)).unwrap_or_default());
        }
        (tasks.join().unwrap_or_default(), services.join().unwrap_or_default(), raw)
    });
    raw.extend(task_entries(tasks));
    let off = switched_off_services(&crate::data_dirs::startup_services_off_file());
    raw.extend(service_entries(services, &off, &system32));
    raw.extend(appx_entries());
    settle(raw, &decisions(approved::ROOT))
}

#[cfg(not(windows))]
fn entries() -> Vec<Item> {
    Vec::new()
}

/// Everything that runs at sign-in, as the screen lists it.
pub fn list() -> Vec<Item> {
    let mut items = entries();
    describe(&mut items, &list_processes());
    sort(&mut items);
    items
}

/// One entry read again from where it lives: what is changed is what is there
/// now, never what the screen was drawn from.
pub fn find(id: &str) -> Option<Item> {
    entries().into_iter().find(|i| i.id == id)
}
