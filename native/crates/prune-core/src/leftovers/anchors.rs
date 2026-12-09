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
use crate::programs::protection::{Env, anchor_root_from_command, os_component_refusal, permanent_deletion_refusal};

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

/// The authoritative folders for one program, in 3.x's order and without
/// repeats. `existing` keeps only those still on disk: a folder that is gone
/// is not a leftover.
pub fn anchor_directories(anchors: &Anchors, existing: bool, env: &Env) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    let candidates = [
        anchors.install_location.clone(),
        anchors.display_icon.as_deref().and_then(|c| anchor_root_from_command(c, env)),
        anchors.uninstall_string.as_deref().and_then(|c| anchor_root_from_command(c, env)),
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
