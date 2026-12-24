//! Which installed programs are running right now (`services/runningPrograms.js`).
//!
//! Prune warns before uninstalling something that is open, and the warning
//! earns its place: an uninstaller for a running program either fails or
//! half-succeeds and leaves files the next launch recreates. Matched by path
//! rather than by name: a process called "Update.exe" says nothing about which
//! program it belongs to, but the folder it runs from says everything.

use std::collections::HashMap;

use super::launchers::{SteamApp, parse_steam_app_id};
use super::model::{Program, Source};
use super::paths::{norm_path, size_source_for};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessInfo {
    /// The image name without `.exe`, as `Get-Process` shows it.
    pub name: String,
    pub path: String,
    pub id: u32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Running {
    pub count: usize,
    /// Distinct: a browser is thirty processes and "brave x30" is noise.
    pub names: Vec<String>,
}

/// Every process whose image path can be read. A process the account may not
/// open (most system services) has no path and is left out, as in 3.x.
pub fn list_process_paths() -> Vec<ProcessInfo> {
    let mut all = list_processes();
    all.retain(|p| !p.path.is_empty());
    all
}

/// Every process, with an empty path where it cannot be read.
#[cfg(windows)]
pub fn list_processes() -> Vec<ProcessInfo> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    use windows::core::PWSTR;

    let mut found = Vec::new();
    // SAFETY: the snapshot and process handles are closed below; every buffer
    // is sized for the call it is handed to.
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return found };
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more {
            let end = entry.szExeFile.iter().position(|c| *c == 0).unwrap_or(entry.szExeFile.len());
            let name = process_name(&String::from_utf16_lossy(&entry.szExeFile[..end]));
            let mut path = String::new();
            if let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, entry.th32ProcessID) {
                let mut buf = vec![0u16; 32768];
                let mut len = buf.len() as u32;
                if QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut len).is_ok()
                    && len > 0
                {
                    path = String::from_utf16_lossy(&buf[..len as usize]);
                }
                let _ = CloseHandle(process);
            }
            found.push(ProcessInfo { name, path, id: entry.th32ProcessID });
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    found
}

/// A process's name as .NET's `Process.ProcessName` gives it (what 3.x
/// reads): the image name without a trailing ".exe" in any case.
pub fn process_name(image: &str) -> String {
    let cut = image.len().checked_sub(4).filter(|&at| image.is_char_boundary(at));
    match cut {
        Some(at) if image[at..].eq_ignore_ascii_case(".exe") => image[..at].to_owned(),
        _ => image.to_owned(),
    }
}

#[cfg(not(windows))]
pub fn list_processes() -> Vec<ProcessInfo> {
    Vec::new()
}

/// Whether any process runs from at or under `folder` (3.x
/// `isRunningUnder`): `None` when nobody can say. A live machine always has
/// processes, so finding none at all means the query did not work.
pub fn is_running_under(folder: &str) -> Option<bool> {
    let target = norm_path(folder);
    if target.is_empty() {
        return None;
    }
    let processes = list_process_paths();
    if processes.is_empty() {
        return None;
    }
    Some(processes.iter().any(|p| super::paths::is_inside(&p.path, &target)))
}

/// Maps running processes onto the programs that own them. The LONGEST
/// matching folder wins: Warframe runs from `Steam\steamapps\common\Warframe`,
/// which is inside Steam's own folder too, and shortest-match would report
/// every Steam game as "Steam is running".
pub fn match_running_programs(processes: &[ProcessInfo], owners: &[(String, String)]) -> HashMap<String, Running> {
    let mut folders: Vec<(&str, String)> =
        owners.iter().map(|(id, f)| (id.as_str(), norm_path(f))).filter(|(_, f)| !f.is_empty()).collect();
    // Longest first, so the first match is the most specific one.
    folders.sort_by_key(|(_, f)| std::cmp::Reverse(f.len()));
    let mut running: HashMap<String, Running> = HashMap::new();
    for process in processes {
        let path = norm_path(&process.path);
        // The trailing separator matters: "C:\App2" is not inside "C:\App".
        let Some((id, _)) = folders.iter().find(|(_, folder)| path.starts_with(&format!("{folder}\\"))) else {
            continue;
        };
        let entry = running.entry((*id).to_owned()).or_default();
        entry.count += 1;
        let name = process.name.trim();
        if !name.is_empty() && !entry.names.iter().any(|n| n == name) {
            entry.names.push(name.to_owned());
        }
    }
    running
}

/// Every folder that identifies a program: InstallLocation where there is one
/// (Store apps too, which record their WindowsApps folder), Steam's manifest
/// path for Steam games, then the uninstaller's folder, but only where exactly
/// ONE program falls back to it (Steam's own entry has no InstallLocation and
/// is the program most likely to be running while someone tries to remove it).
pub fn owner_folders(programs: &[Program], steam: &HashMap<String, SteamApp>) -> Vec<(String, String)> {
    let registry = || programs.iter().filter(|p| p.source == Source::Registry);
    let mut fallback_users: HashMap<String, usize> = HashMap::new();
    for program in registry().filter(|p| !has_location(p)) {
        if program.uninstall_string.as_deref().and_then(parse_steam_app_id).is_some() {
            continue;
        }
        if let Some(folder) = size_source_for(program) {
            *fallback_users.entry(norm_path(&folder)).or_default() += 1;
        }
    }
    let mut owners = Vec::new();
    for program in registry() {
        if let Some(location) = program.install_location.as_ref().filter(|l| !l.is_empty()) {
            owners.push((program.id.clone(), location.clone()));
        } else if let Some(path) = program
            .uninstall_string
            .as_deref()
            .and_then(parse_steam_app_id)
            .and_then(|id| steam.get(&id))
            .and_then(|a| a.path.clone())
        {
            owners.push((program.id.clone(), path));
        } else if let Some(folder) = size_source_for(program).filter(|f| fallback_users.get(&norm_path(f)) == Some(&1))
        {
            owners.push((program.id.clone(), folder));
        }
    }
    for app in programs.iter().filter(|p| p.source == Source::Store) {
        if let Some(location) = app.install_location.as_ref().filter(|l| !l.is_empty()) {
            owners.push((app.id.clone(), location.clone()));
        }
    }
    owners
}

/// What is running right now, as `{ programId: Running }`. Never cached: the
/// one answer on this screen that is only true at the moment it is asked.
pub fn running_programs(programs: &[Program], steam: &HashMap<String, SteamApp>) -> HashMap<String, Running> {
    match_running_programs(&list_process_paths(), &owner_folders(programs, steam))
}

/// 3.x tests `program.installLocation` for truthiness: an empty string is none.
fn has_location(program: &Program) -> bool {
    program.install_location.as_deref().is_some_and(|l| !l.is_empty())
}
