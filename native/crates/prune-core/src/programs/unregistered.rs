//! Program folders in Program Files that nothing registered claims
//! (`services/unregisteredFolders.js`): copied in by hand, or left behind by
//! an uninstaller that removed its registry entry and not its folder.
//!
//! Shown as "Not registered" programs rather than as junk, on purpose: a
//! portable tool unzipped into Program Files looks exactly the same. A
//! first-level folder is skipped when any installed program lives in it,
//! when anything running, scheduled, starting at sign-in or registered as a
//! service or driver points into it, when it is Windows' or a shared
//! container, and when it holds no executable at all.

use std::collections::HashSet;
use std::path::Path;

use super::model::{Program, Source};

use super::protection::{
    Env, Footprint, anchor_root_from_command, build_footprints, footprint_refusal, norm, os_component_refusal,
    permanent_deletion_refusal,
};

const SKIP_NAMES: [&str; 23] = [
    "common files",
    "windowsapps",
    "modifiablewindowsapps",
    "uninstall information",
    "internet explorer",
    "microsoft",
    "dotnet",
    "package cache",
    "reference assemblies",
    "msbuild",
    "windows kits",
    "microsoft sdks",
    "iis",
    "iis express",
    "packagemanagement",
    "windowspowershell",
    "microsoft.net",
    "microsoft update health tools",
    "microsoft office",
    "microsoft visual studio",
    "microsoft analysis services",
    "microsoft sql server",
    // Driver Install Frameworks: what driver installers use to uninstall a driver later.
    "difx",
];

/// Words that name a whole class of software or only say the publisher is an
/// organization: not evidence that a folder belongs to a program
/// (`leftoverMatch.js`). "Team" from "Notepad++ Team" once matched Adobe's
/// "Team Projects Local Hub".
const STOP_WORDS: &[&str] = &[
    "microsoft",
    "windows",
    "corporation",
    "corp",
    "incorporated",
    "inc",
    "ltd",
    "limited",
    "llc",
    "gmbh",
    "company",
    "software",
    "update",
    "updates",
    "updater",
    "setup",
    "installer",
    "install",
    "uninstall",
    "runtime",
    "redistributable",
    "driver",
    "drivers",
    "edition",
    "version",
    "tool",
    "tools",
    "client",
    "service",
    "services",
    "helper",
    "component",
    "components",
    "package",
    "language",
    "pack",
    "library",
    "libraries",
    "framework",
    "engine",
    "player",
    "launcher",
    "desktop",
    "application",
    "applications",
    "program",
    "programs",
    "professional",
    "enterprise",
    "standard",
    "common",
    "shared",
    "system",
    "systems",
    "data",
    "files",
    "server",
    "plugin",
    "extension",
    "support",
    "free",
    "trial",
    "beta",
    "x64",
    "x86",
    "amd64",
    "arm64",
    "bit",
    "the",
    "and",
    "for",
    "with",
    "from",
    "team",
    "group",
    "labs",
    "studio",
    "studios",
    "games",
    "interactive",
    "entertainment",
    "technologies",
    "technology",
    "digital",
    "media",
    "solutions",
    "development",
    "developers",
    "project",
    "contributors",
    "authors",
    "community",
    "foundation",
    "international",
    "global",
    "online",
    "network",
    "official",
    // Words that name a KIND of program ("file" matched other software's
    // `File System` and 176 registry file-type classes, 2026-12-21).
    "file",
    "manager",
    "editor",
    "viewer",
    "reader",
    "converter",
    "cleaner",
    "downloader",
    "recorder",
    "monitor",
    "browser",
    "explorer",
    "utility",
    "utilities",
    "toolkit",
    "suite",
    "center",
    "centre",
    "control",
    "panel",
];

/// Whether a lower-case word says nothing about which program it names.
pub fn is_generic_word(word: &str) -> bool {
    STOP_WORDS.contains(&word)
}

/// The distinctive lower-case words of a product name and its publisher, in
/// order, without duplicates.
pub fn product_tokens(texts: &[&str]) -> Vec<String> {
    let mut tokens: Vec<String> = Vec::new();
    for text in texts {
        for word in text.to_lowercase().split(|c: char| !(c.is_ascii_alphanumeric() || c == '+' || c == '#')) {
            let keep = word.len() >= 4 && !word.starts_with(|c: char| c.is_ascii_digit()) && !is_generic_word(word);
            if keep && !tokens.iter().any(|t| t == word) {
                tokens.push(word.to_owned());
            }
        }
    }
    tokens
}

/// The roots programs install into, for this machine.
pub fn unregistered_roots(env: &Env) -> Vec<String> {
    let mut roots: Vec<String> = Vec::new();
    let candidates = [
        env.program_files.clone(),
        env.program_files_x86.clone(),
        env.local_app_data.as_ref().map(|l| format!(r"{l}\Programs")),
    ];
    for root in candidates.into_iter().flatten() {
        if !roots.iter().any(|r| norm(r) == norm(&root)) {
            roots.push(root);
        }
    }
    roots
}

/// Lower-cased top folders that something running, scheduled, starting or
/// registered as a service or driver points into.
pub fn in_use_folders(commands: &[String], env: &Env) -> HashSet<String> {
    commands.iter().filter_map(|c| anchor_root_from_command(c, env)).map(|t| norm(&t)).collect()
}

/// The first-level folder `path` is in, under one of the programs roots.
fn top_folder_of(path: &str, env: &Env) -> Option<String> {
    let target = norm(path);
    for root in unregistered_roots(env).iter().map(|r| norm(r)) {
        // A folder under another root is not a mismatch, only not this root's.
        let Some(rest) = target.strip_prefix(&format!("{root}\\")) else { continue };
        let first = rest.split('\\').next().filter(|f| !f.is_empty())?;
        return Some(format!("{root}\\{first}"));
    }
    None
}

/// The top folders of every folder Windows Installer tracks. An MSI install
/// usually registers no folder in Add/Remove at all (its uninstall string is
/// just `MsiExec /X{GUID}`), so without these Python and every other
/// MSI-installed program would look unregistered.
pub fn msi_top_folders(folders: &[String], env: &Env) -> HashSet<String> {
    folders.iter().filter_map(|f| top_folder_of(f, env)).collect()
}

fn letters(text: &str) -> String {
    text.to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect()
}

/// The installed program this folder's name says it belongs to: a shared
/// leading run of four or more letters ("MuMuVMMVbox" beside "MuMuPlayer"),
/// or a distinctive word of the program's name or publisher in the folder's
/// name. Generous on purpose: missing an orphan costs a little disk, offering
/// a working program's helper for removal could cost the program.
fn related_program<'a>(folder_name: &str, programs: &'a [Program]) -> Option<&'a str> {
    let folder = letters(folder_name);
    let folder_words: HashSet<String> = product_tokens(&[folder_name]).into_iter().collect();
    for program in programs {
        let name = letters(&program.name);
        let shared = folder.chars().zip(name.chars()).take_while(|(a, b)| a == b).count();
        if shared >= 4 || product_tokens(&[&program.name, &program.publisher]).iter().any(|w| folder_words.contains(w))
        {
            return Some(&program.name);
        }
    }
    None
}

/// What the machine is using, and which programs are installed.
pub struct Context<'a> {
    pub footprints: &'a [Footprint],
    pub in_use: &'a HashSet<String>,
    pub msi_folders: &'a HashSet<String>,
    pub programs: &'a [Program],
    pub env: &'a Env,
}

/// Why this first-level folder is not offered, or `None` when it is.
pub fn unregistered_reason(dir: &str, ctx: &Context) -> Option<String> {
    let folder_name = dir.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or("");
    if SKIP_NAMES.contains(&folder_name.to_lowercase().as_str()) {
        return Some("That folder is shared by many programs or by Windows.".to_owned());
    }
    if let Some(refusal) = os_component_refusal(dir, ctx.env).or_else(|| permanent_deletion_refusal(dir, ctx.env)) {
        return Some(refusal.to_owned());
    }
    if let Some(refusal) = footprint_refusal(dir, ctx.footprints, false) {
        return Some(refusal);
    }
    if ctx.in_use.contains(&norm(dir)) {
        return Some("Something running, scheduled or registered as a service is in use from that folder.".to_owned());
    }
    if ctx.msi_folders.contains(&norm(dir)) {
        return Some("Windows Installer tracks that folder as part of an installed program.".to_owned());
    }
    related_program(folder_name, ctx.programs).map(|related| format!("That folder looks like part of {related}."))
}

/// Every unclaimed first-level folder that holds a program, as rows.
#[cfg(windows)]
pub fn scan_unregistered_folders(roots: &[String], ctx: &Context) -> Vec<Program> {
    use super::walk::{holds_executable, measure_directory, read_dir};
    let mut rows = Vec::new();
    for root in roots {
        let Some(entries) = read_dir(Path::new(root)) else { continue };
        for entry in entries.into_iter().filter(|e| e.is_dir) {
            let dir = format!(r"{}\{}", root.trim_end_matches('\\'), entry.name);
            if unregistered_reason(&dir, ctx).is_some() || !holds_executable(&dir, 4000) {
                continue;
            }
            rows.push(Program {
                // Prefixed like the Store and Chocolatey rows: never a registry key name.
                id: format!("unregistered:{dir}"),
                name: entry.name,
                size_bytes: Some(measure_directory(&dir, 200_000, std::time::Duration::from_secs(8))),
                install_location: Some(dir),
                source: Source::Unregistered,
                ..Program::default()
            });
        }
    }
    rows
}

#[cfg(not(windows))]
pub fn scan_unregistered_folders(_: &[String], _: &Context) -> Vec<Program> {
    let _ = Path::new("");
    Vec::new()
}

/// Everything the machine points at: command lines of services, drivers,
/// running processes, scheduled tasks and Run values, and the folders
/// Windows Installer tracks.
#[derive(Debug, Default)]
pub struct MachineUse {
    pub commands: Vec<String>,
    pub folders: Vec<String>,
}

/// `\??\C:\x\drv.sys` and `\SystemRoot\...` are how a driver's ImagePath is
/// written; WMI's `PathName` (what 3.x reads) hands back a drive path.
pub fn image_path_command(raw: &str) -> String {
    raw.strip_prefix(r"\??\").unwrap_or(raw).to_owned()
}

#[cfg(windows)]
pub fn read_machine_use() -> Option<MachineUse> {
    use crate::winreg::{Key, Root};
    let mut found = MachineUse::default();

    // Services and drivers: both keep their ImagePath under Services.
    let services = Key::open(Root::LocalMachine, r"SYSTEM\CurrentControlSet\Services");
    if let Some(services) = &services {
        for name in services.subkey_names() {
            if let Some(path) = services.open_sub(&name).and_then(|k| k.string("ImagePath")) {
                found.commands.push(image_path_command(&path));
            }
        }
    }
    let processes = super::running::list_process_paths();
    found.commands.extend(processes.iter().map(|p| p.path.clone()));
    // 3.x lets a Task Scheduler that cannot be read pass silently; a task's
    // program would then look unused, so here it makes the whole read fail.
    found.commands.extend(scheduled_task_commands()?);
    for path in
        [r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run", r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run"]
    {
        found.commands.extend(run_values(Root::LocalMachine, path));
    }
    found.commands.extend(run_values(Root::CurrentUser, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run"));
    if let Some(folders) = Key::open(Root::LocalMachine, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Installer\Folders")
    {
        found.folders = folders.value_names();
    }
    // A live machine always has services and processes: none at all means
    // the read did not work, and guessing would offer a driver's folder.
    (services.is_some() && !processes.is_empty()).then_some(found)
}

#[cfg(windows)]
fn run_values(root: crate::winreg::Root, path: &str) -> Vec<String> {
    use crate::winreg::{Key, Value};
    let Some(key) = Key::open(root, path) else { return Vec::new() };
    // Expanded like 3.x does for every Run value, REG_SZ ones included.
    key.value_names()
        .into_iter()
        .filter_map(|n| match key.value(&n)? {
            Value::Str(s) => Some(crate::winreg::expand_env(&s)),
            _ => None,
        })
        .collect()
}

/// The `Execute` of every action of every scheduled task, through Task
/// Scheduler's COM interface (what `Get-ScheduledTask` wraps). Hidden tasks
/// included; one task that cannot be read is skipped, the service itself
/// being out of reach is `None`.
#[cfg(windows)]
fn scheduled_task_commands() -> Option<Vec<String>> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    };
    use windows::Win32::System::TaskScheduler::{
        IExecAction, ITaskFolder, ITaskService, TASK_ENUM_HIDDEN, TaskScheduler,
    };
    use windows::Win32::System::Variant::VARIANT;
    use windows::core::{BSTR, Interface};

    fn walk(folder: &ITaskFolder, out: &mut Vec<String>) {
        if let Ok(tasks) = unsafe { folder.GetTasks(TASK_ENUM_HIDDEN.0) } {
            let count = unsafe { tasks.Count() }.unwrap_or(0);
            for i in 1..=count {
                let Ok(task) = (unsafe { tasks.get_Item(&VARIANT::from(i)) }) else { continue };
                let Ok(actions) = (unsafe { task.Definition().and_then(|d| d.Actions()) }) else { continue };
                let mut action_count = 0;
                if unsafe { actions.Count(&mut action_count) }.is_err() {
                    continue;
                }
                for j in 1..=action_count {
                    if let Ok(exec) = unsafe { actions.get_Item(j) }.and_then(|a| a.cast::<IExecAction>()) {
                        let mut path = BSTR::new();
                        if unsafe { exec.Path(&mut path) }.is_ok() {
                            out.push(crate::winreg::expand_env(&path.to_string()));
                        }
                    }
                }
            }
        }
        if let Ok(subs) = unsafe { folder.GetFolders(0) } {
            for i in 1..=unsafe { subs.Count() }.unwrap_or(0) {
                if let Ok(sub) = unsafe { subs.get_Item(&VARIANT::from(i)) } {
                    walk(&sub, out);
                }
            }
        }
    }

    fn read() -> Option<Vec<String>> {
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
    // call did the initializing, uninitialized after `read` has dropped them all.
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
pub fn read_machine_use() -> Option<MachineUse> {
    None
}

/// The "Not registered" rows. Empty rather than guessing when what is in
/// use could not be read: without that, a driver's folder would be offered
/// for removal.
pub fn list_unregistered_programs(installed: &[Program]) -> Vec<Program> {
    let env = Env::from_env();
    let Some(machine) = read_machine_use() else { return Vec::new() };
    let footprints = build_footprints(installed, &env);
    let in_use = in_use_folders(&machine.commands, &env);
    let msi_folders = msi_top_folders(&machine.folders, &env);
    let ctx =
        Context { footprints: &footprints, in_use: &in_use, msi_folders: &msi_folders, programs: installed, env: &env };
    scan_unregistered_folders(&unregistered_roots(&env), &ctx)
}
