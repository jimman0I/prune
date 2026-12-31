//! Changing what runs at sign-in (`startupToggle.js`, `startupActions.js`).
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::approved;
use super::model::{Item, Source};
use super::places::startup_folder;
use super::processes::{Problem, ServiceWork, TaskWork, end, service, task};
use super::shortcut::{self, Shortcut};
use crate::clean::expand::expand_path;
use crate::programs::paths::{is_absolute_path, parse_uninstaller_path};
use crate::uninstall::elevate::{ElevatedRequest, Elevation, run as elevated};
use crate::winreg::{Key, Root, Value};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    #[default]
    Run,
    RunOnce,
    Folder,
}

/// One change, as it also travels to an elevated Prune.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
pub enum Change {
    /// Windows' on/off record for a Run value or a Startup shortcut.
    Approve {
        machine: bool,
        kind: String,
        name: String,
        enabled: bool,
    },
    Task {
        key: String,
        enabled: bool,
    },
    /// A Store app's own startup task, `<package family>\<task>`.
    App {
        key: String,
        enabled: bool,
    },
    Service {
        name: String,
        enabled: bool,
    },
    ServiceProcess {
        name: String,
        run: bool,
    },
    Add {
        name: String,
        command: String,
        machine: bool,
        kind: Kind,
    },
}

fn root_of(path: &str) -> Option<(Root, &str)> {
    match path.split_once(r":\")? {
        ("HKCU", rest) => Some((Root::CurrentUser, rest)),
        ("HKLM", rest) => Some((Root::LocalMachine, rest)),
        _ => None,
    }
}

pub(super) fn open_key(path: &str) -> Option<Key> {
    let (root, rest) = root_of(path)?;
    Key::open(root, rest)
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Writes the on/off record `name` in `key` (`HKCU:\…\StartupApproved\Run`)
/// and reads back what Windows now has.
pub fn approve(key: &str, name: &str, enabled: bool, now_ms: u64) -> Result<bool, Problem> {
    let (root, path) = root_of(key).ok_or("That is not a registry key.")?;
    let key = Key::create(root, path)?;
    let bytes_of = |key: &Key| match key.value(name) {
        Some(Value::Binary(b)) => Some(b),
        _ => None,
    };
    key.set_binary(name, &approved::bytes(enabled, bytes_of(&key).as_deref(), now_ms))?;
    let after = bytes_of(&key).ok_or("The change was written but could not be read back.")?;
    Ok(approved::is_enabled(Some(&after)))
}

/// Windows' states of a Store app's startup task: 0 off, 1 off because the person
/// said so (the app cannot undo it), 2 on, 3 and 4 off and on by policy.
pub fn app_is_on(state: u32) -> bool {
    matches!(state, 2 | 4)
}

/// Switches the task `key` under `root` as Windows' Startup Apps page does, and
/// reads back what Windows now has.
pub fn switch_app(root: &str, key: &str, enabled: bool, now_secs: u64) -> Result<bool, Problem> {
    let path = format!(r"{root}\{key}");
    let state = |key: &Key| match key.value("State") {
        Some(Value::Dword(state)) => Some(state),
        _ => None,
    };
    // Only one that is there: writing would make up a task Windows does not know.
    let was = open_key(&path).as_ref().and_then(state).ok_or(STALE)?;
    if was > 2 {
        return Err("This app\u{2019}s startup is set by a policy on this PC.".into());
    }
    let (root, path) = root_of(&path).ok_or("That is not a registry key.")?;
    let key = Key::create(root, path)?;
    key.set_dword("State", if enabled { 2 } else { 1 })?;
    if enabled {
        key.set_dword("UserEnabledStartupOnce", 1)?;
    } else {
        key.set_qword("LastDisabledTime", now_secs)?;
    }
    Ok(app_is_on(state(&key).ok_or("The change was written but could not be read back.")?))
}

/// Adds a value under `key`. One that is already there is never overwritten.
pub fn add_value(key: &str, name: &str, command: &str) -> Result<(), Problem> {
    let (root, path) = root_of(key).ok_or("That is not a registry key.")?;
    let key = Key::create(root, path)?;
    if key.value_names().iter().any(|n| n.eq_ignore_ascii_case(name)) {
        return Err(TAKEN.into());
    }
    Ok(key.set_string(name, command)?)
}

/// Adds a shortcut to `folder`.
pub fn add_shortcut(folder: &Path, name: &str, command: &str) -> Result<(), Problem> {
    let file = folder.join(format!("{name}.lnk"));
    if file.exists() {
        return Err(TAKEN.into());
    }
    std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
    let target = program_of(command).ok_or("Give the program to start.")?;
    let parent = Path::new(&target).parent().map(|p| p.display().to_string()).unwrap_or_default();
    let link = Shortcut { arguments: arguments_of(command), folder: parent, target, ..Shortcut::default() };
    Ok(shortcut::write(&file, &link)?)
}

const TAKEN: &str = "An entry with that name is already there. Choose another name.";

impl Change {
    /// Does it, in this process. True where the entry is on afterwards.
    pub fn apply(&self) -> Result<bool, Problem> {
        let hive = |machine: bool| if machine { "HKLM" } else { "HKCU" };
        match self {
            Change::Approve { machine, kind, name, enabled } => {
                if !approved::KINDS.contains(&kind.as_str()) {
                    return Err("Windows keeps no such on/off record.".into());
                }
                approve(&format!(r"{}:\{}\{kind}", hive(*machine), approved::ROOT), name, *enabled, now_ms())
            }
            Change::Task { key, enabled } => task(key, TaskWork::Enable(*enabled)),
            Change::App { key, enabled } => {
                switch_app(&format!(r"HKCU:\{}", super::places::APPX_ROOT), key, *enabled, now_ms() / 1000)
            }
            Change::Service { name, enabled } => service(name, ServiceWork::Automatic(*enabled)),
            Change::ServiceProcess { name, run } => {
                service(name, if *run { ServiceWork::Start } else { ServiceWork::Stop })
            }
            Change::Add { name, command, machine, kind } => {
                // Asked again here: this may be the copy with administrator rights.
                if let Some(why) = refusal(name, command) {
                    return Err(why.into());
                }
                let (name, command) = (name.trim(), command.trim());
                match kind {
                    Kind::Folder => {
                        let folder = startup_folder(*machine).ok_or("Windows named no Startup folder.")?;
                        add_shortcut(&folder, name, command)?;
                    }
                    _ => {
                        let leaf = if *kind == Kind::RunOnce { "RunOnce" } else { "Run" };
                        let key = format!(r"{}:\SOFTWARE\Microsoft\Windows\CurrentVersion\{leaf}", hive(*machine));
                        add_value(&key, name, command)?;
                    }
                }
                Ok(true)
            }
        }
    }

    fn needs_admin(&self) -> bool {
        match self {
            Change::Approve { machine, .. } | Change::Add { machine, .. } => *machine,
            Change::Service { .. } | Change::ServiceProcess { .. } => true,
            Change::Task { .. } | Change::App { .. } => false,
        }
    }

    /// Does it, asking Windows for administrator rights only where it takes them.
    pub fn carry_out(&self) -> Result<bool, Elevation> {
        let ask = || {
            let answer = elevated(&ElevatedRequest::Startup { change: self.clone() })?;
            answer.as_bool().ok_or_else(|| Elevation::Failed("The change was made but could not be read back.".into()))
        };
        if self.needs_admin() {
            return ask();
        }
        match self.apply() {
            Err(p) if p.denied && !crate::uninstall::elevate::is_elevated() => ask(),
            other => other.map_err(|p| Elevation::Failed(p.words)),
        }
    }
}

// ----------------------------------------------------------------- on and off

/// Switches an entry, read again by its id first.
pub fn switch(id: &str, enabled: bool) -> Result<(), Elevation> {
    let item = super::read::find(id).ok_or_else(|| Elevation::Failed(STALE.into()))?;
    if let Some(note) = item.note {
        return Err(Elevation::Failed(note.into()));
    }
    let change = switching(&item, enabled).ok_or_else(|| Elevation::Failed(STALE.into()))?;
    let now = change.carry_out()?;
    if now != enabled {
        let word = if now { "enabled" } else { "disabled" };
        return Err(Elevation::Failed(format!("Windows still has this entry {word} after the change.")));
    }
    if let Change::Service { name, .. } = &change {
        // Only so it can be switched back from here: the change itself stands.
        let _ = super::read::note_service(&crate::data_dirs::startup_services_off_file(), name, !enabled);
    }
    Ok(())
}

const STALE: &str = "That entry is no longer in the startup locations.";

pub fn switching(item: &Item, enabled: bool) -> Option<Change> {
    match item.source {
        Source::Task => Some(Change::Task { key: item.key.clone()?, enabled }),
        Source::Appx => Some(Change::App { key: item.key.clone()?, enabled }),
        Source::Service => Some(Change::Service { name: item.key.clone()?, enabled }),
        _ => Some(Change::Approve {
            machine: item.machine,
            kind: approved::kind_for(item)?.to_owned(),
            name: item.approved_name.clone(),
            enabled,
        }),
    }
}

// ------------------------------------------------------- running and looking

/// What follows the program in a command line.
pub fn arguments_of(command: &str) -> String {
    let command = command.trim();
    if let Some(rest) = command.strip_prefix('"') {
        return rest.split_once('"').map(|(_, after)| after.trim().to_owned()).unwrap_or_default();
    }
    let program = parse_uninstaller_path(command).executable.unwrap_or_default();
    command.get(program.len()..).filter(|_| !program.is_empty()).unwrap_or("").trim().to_owned()
}

fn program_of(command: &str) -> Option<String> {
    parse_uninstaller_path(command).executable.map(|e| expand_path(&e))
}

fn failed(problem: Problem) -> Elevation {
    Elevation::Failed(problem.words)
}

/// Runs what an entry runs, now, or ends it.
pub fn process(id: &str, run: bool) -> Result<(), Elevation> {
    let item = super::read::find(id).ok_or_else(|| Elevation::Failed(STALE.into()))?;
    let nothing = || Elevation::Failed("There is nothing to run or end for this entry.".into());
    match (item.source, &item.key) {
        (Source::Task, Some(key)) => {
            task(key, if run { TaskWork::Run } else { TaskWork::Stop }).map(drop).map_err(failed)
        }
        (Source::Service, Some(name)) => Change::ServiceProcess { name: name.clone(), run }.carry_out().map(drop),
        (Source::Registry | Source::Folder, _) => {
            let program = item.executable.as_deref().filter(|_| !item.broken()).ok_or_else(nothing)?;
            if !run {
                return end(program).map(drop).map_err(failed);
            }
            let arguments = if item.is_shortcut { String::new() } else { arguments_of(&item.command) };
            let folder = Path::new(program).parent().map(|p| p.display().to_string()).filter(|f| !f.is_empty());
            crate::system::open(program, &arguments, folder.as_deref()).map_err(Elevation::Failed)
        }
        _ => Err(nothing()),
    }
}

/// `HKCU:\Software\X` as the Registry Editor's address bar has it.
pub fn regedit_path(key: &str) -> Option<String> {
    let (hive, rest) = key.split_once(r":\")?;
    let hive = match hive.to_uppercase().as_str() {
        "HKCU" => "HKEY_CURRENT_USER",
        "HKLM" => "HKEY_LOCAL_MACHINE",
        _ => return None,
    };
    (!rest.is_empty()).then(|| format!(r"Computer\{hive}\{rest}"))
}

/// Opens where the entry itself is kept: the Registry Editor at its key, its
/// shortcut in Explorer, or the Windows tool that owns it.
pub fn open_location(item: &Item) -> Result<(), String> {
    let console = |name: &str| {
        let file = crate::system::system_program(name).ok_or("Windows' own folder was not found")?;
        crate::system::open(&file.display().to_string(), "", None)
    };
    match item.source {
        Source::Task => console("taskschd.msc"),
        Source::Service => console("services.msc"),
        Source::Appx => crate::system::open("ms-settings:startupapps", "", None),
        Source::Folder => {
            crate::programs::hunter::reveal_in_explorer(item.executable.as_deref().unwrap_or(&item.command))
        }
        Source::Registry => {
            let key = item.registry_key.as_deref().and_then(regedit_path);
            let key = key.ok_or("Windows gives this entry no location to open.")?;
            // The Registry Editor opens where it was last closed.
            Key::create(Root::CurrentUser, r"Software\Microsoft\Windows\CurrentVersion\Applets\Regedit")?
                .set_string("LastKey", &key)?;
            let editor = crate::system::windows_directory().ok_or("Windows' own folder was not found")?;
            crate::system::open(&editor.join("regedit.exe").display().to_string(), "", None)
        }
    }
}

/// Shows the program itself in Explorer: what a shortcut points at, not the shortcut.
pub fn open_folder(item: &Item) -> Result<(), String> {
    let mut target = item.executable.clone();
    if item.is_shortcut {
        let points = target.as_deref().and_then(shortcut::read).map(|s| s.target).filter(|t| !t.is_empty());
        target = points.or(target);
    }
    crate::programs::hunter::reveal_in_explorer(target.as_deref().ok_or("This entry does not name a program on disk.")?)
}

// ---------------------------------------------------------------------- adding

/// Why a new entry cannot be added, in 3.x's words.
pub fn refusal(name: &str, command: &str) -> Option<String> {
    let name = name.trim();
    if name.is_empty() {
        return Some("Give the entry a name.".into());
    }
    if name.contains(['\\', '/', ':', '*', '?', '"', '<', '>', '|']) || name.chars().any(char::is_control) {
        return Some(r#"A name cannot contain \ / : * ? " < > or |."#.into());
    }
    let Some(program) = parse_uninstaller_path(command.trim()).executable else {
        return Some("Give the program to start.".into());
    };
    let expanded = expand_path(&program);
    let there = is_absolute_path(&expanded) && Path::new(&expanded).exists();
    (!there).then(|| format!("No file was found at {program}."))
}

pub fn add(name: &str, command: &str, machine: bool, kind: Kind) -> Result<(), Elevation> {
    if let Some(why) = refusal(name, command) {
        return Err(Elevation::Failed(why));
    }
    let (name, command) = (name.trim().to_owned(), command.trim().to_owned());
    Change::Add { name, command, machine, kind }.carry_out().map(drop)
}
