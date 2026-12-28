//! The folders a program itself says are its own (`leftoverAnchors.js`).
//!
//! A name match is a guess; the install location the program registered is
//! a statement, which is why Safe reports nothing else and the other modes
//! rate it certain. Three values point at the folder: `InstallLocation`, the
//! folder `DisplayIcon` is in, and the folder of `UninstallString` (most
//! installers register no location, but every one registers an
//! uninstaller). The values are untrusted: only a full path, never anywhere
//! a removal would be refused.
use super::model::Anchors;
use crate::programs::protection::{Env, anchor_folders_from_command, os_component_refusal, permanent_deletion_refusal};
use crate::programs::unregistered::is_generic_word;

fn is_unc(path: &str) -> bool {
    let b = path.as_bytes();
    b.len() >= 3 && matches!(b[0], b'\\' | b'/') && matches!(b[1], b'\\' | b'/') && !matches!(b[2], b'\\' | b'/')
}

fn has_drive(path: &str) -> bool {
    let b = path.as_bytes();
    b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && matches!(b[2], b'\\' | b'/')
}

fn clean_directory(value: &str, env: &Env) -> Option<String> {
    let trimmed = value.trim().trim_matches('"').trim_end_matches(['\\', '/']);
    if !(has_drive(trimmed) || is_unc(trimmed)) {
        return None;
    }
    if permanent_deletion_refusal(trimmed, env).is_some() || os_component_refusal(trimmed, env).is_some() {
        return None;
    }
    Some(trimmed.to_owned())
}

/// A folder inside a program's own, by its name: `bin`, `Installer`, `1.2.3`.
fn is_inner_folder(name: &str) -> bool {
    const INNER: [&str; 23] = [
        "app",
        "application",
        "bin",
        "bin32",
        "bin64",
        "client",
        "current",
        "data",
        "files",
        "install",
        "installer",
        "lib",
        "program",
        "resources",
        "setup",
        "tools",
        "uninst",
        "uninstall",
        "uninstaller",
        "versions",
        "win32",
        "x64",
        "x86",
    ];
    let name = name.to_lowercase();
    let plain = name.trim_start_matches('_');
    let version = plain.trim_start_matches("app-").trim_start_matches('v');
    INNER.contains(&plain)
        || plain.starts_with("version-")
        || (version.starts_with(|c: char| c.is_ascii_digit())
            && version.chars().all(|c| c.is_ascii_digit() || c == '.'))
}

/// The names of the folders the program was in that also name the program: the
/// `VLC` of `VideoLAN\VLC` is a word of "VLC media player", and what it calls
/// its settings folder. Short ones count, which a search by the words of the
/// name leaves out, because here the program uses the word by itself.
pub fn own_folder_names(name: &str, dirs: &[String]) -> Vec<String> {
    let name = name.to_lowercase();
    let mut found: Vec<String> = Vec::new();
    for dir in dirs {
        let leaf = dir.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or("").to_lowercase();
        let names_it = leaf.len() >= 2
            && leaf.contains(|c: char| c.is_alphabetic())
            && name.split(|c: char| !c.is_alphanumeric()).any(|word| word == leaf)
            && !is_inner_folder(&leaf)
            && !is_generic_word(&leaf);
        if names_it && !found.contains(&leaf) {
            found.push(leaf);
        }
    }
    found
}

/// Whether a folder holds nothing besides `child`. One that cannot be read
/// may hold anything.
fn holds_only(folder: &str, child: &str) -> bool {
    match std::fs::read_dir(folder) {
        Ok(entries) => entries.into_iter().all(|e| e.is_ok_and(|e| e.file_name().eq_ignore_ascii_case(child))),
        Err(e) => e.kind() == std::io::ErrorKind::NotFound,
    }
}

/// The uninstall hands off to another program: a URL scheme
/// (`steam://uninstall/1`) or an argument naming one app inside a host
/// (`--uninstall-app-id=`).
pub fn delegates(uninstall: &str) -> bool {
    let lower = uninstall.to_ascii_lowercase();
    let scheme = lower.match_indices("://").any(|(i, _)| {
        let name: String = lower[..i]
            .chars()
            .rev()
            .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
            .collect();
        name.chars().last().is_some_and(|c| c.is_ascii_alphabetic())
    });
    scheme || lower.contains("--uninstall-app=") || lower.contains("--uninstall-app-id=")
}

/// The program's own folder, from the one its file is in up to the first one
/// under Program Files. That first one is often the maker's (`Canon\IJPLM`,
/// `AMD\RyzenMaster\bin`) and holds things no installed program answers for,
/// so it is only taken when nothing else is in it.
fn own_folder(command: &str, env: &Env) -> Option<String> {
    let (top, mut dir) = anchor_folders_from_command(command, env)?;
    while dir.len() > top.len() {
        let Some((parent, name)) = dir.trim_end_matches(['\\', '/']).rsplit_once(['\\', '/']) else { break };
        if !is_inner_folder(name) && !holds_only(parent, name) {
            break;
        }
        dir = parent.trim_end_matches(['\\', '/']).to_owned();
    }
    Some(if dir.len() <= top.len() { top } else { dir })
}

/// The authoritative folders for one program, in 3.x's order and without
/// repeats. `existing` keeps only those still on disk: a folder that is gone
/// is not a leftover.
pub fn anchor_directories(anchors: &Anchors, existing: bool, env: &Env) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let candidates = [
        anchors.install_location.clone(),
        anchors.display_icon.as_deref().and_then(|c| own_folder(c, env)),
        anchors.uninstall_string.as_deref().filter(|c| !delegates(c)).and_then(|c| own_folder(c, env)),
    ];
    for value in candidates.into_iter().flatten() {
        let Some(dir) = clean_directory(&value, env) else { continue };
        if found.iter().any(|k| k.to_lowercase() == dir.to_lowercase()) {
            continue;
        }
        if existing && !std::path::Path::new(&dir).exists() {
            continue;
        }
        found.push(dir);
    }
    found
}

/// Where UAC file virtualization would have put this program's writes:
/// `%LOCALAPPDATA%\VirtualStore\<path without the drive>`, for a folder
/// strictly below Program Files, Program Files (x86) or ProgramData on the
/// system drive. The uninstaller never sees the copy.
pub fn virtual_store_mirrors(dirs: &[String], env: &Env) -> Vec<String> {
    let Some(local) = env.local_app_data.as_deref().filter(|l| !l.is_empty()) else { return Vec::new() };
    let system_drive = env.system_drive.clone().unwrap_or_else(|| "C:".to_owned()).to_lowercase();
    let roots: Vec<String> = [&env.program_files, &env.program_files_x86, &env.program_data]
        .into_iter()
        .flatten()
        .map(|r| r.trim_end_matches(['\\', '/']).to_lowercase())
        .collect();
    let mut mirrors = Vec::new();
    for dir in dirs {
        let clean = dir.trim_end_matches(['\\', '/']);
        let lower = clean.to_lowercase();
        if !lower.starts_with(&format!(r"{system_drive}\")) {
            continue;
        }
        if !roots.iter().any(|r| lower.starts_with(&format!(r"{r}\"))) {
            continue;
        }
        mirrors.push(format!(
            r"{}\VirtualStore\{}",
            local.trim_end_matches(['\\', '/']),
            &clean[system_drive.len() + 1..]
        ));
    }
    mirrors
}
