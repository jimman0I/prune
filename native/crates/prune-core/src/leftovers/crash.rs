//! Files Windows writes about a program's executable and keeps after the
//! program is gone (`crashArtifacts.js`): its Prefetch trace, its Windows
//! Error Reporting folders and its crash dumps, each named for the
//! executable.
//!
//! Two of the three live under the Windows folder or `Microsoft\Windows`,
//! which the leftover guard refuses wholesale. `crash_artifact_exe` is that
//! guard's single, exact exception: the precise shape of each artifact,
//! directly inside its one folder, never the folder itself nor anything else
//! beside it.
use std::time::Duration;

use super::model::{FileItem, Group};
use crate::programs::protection::{Env, norm};
use crate::programs::walk::measure_directory;

#[derive(Clone, Copy)]
enum Shape {
    /// `NOTEPAD++.EXE-1A2B3C4D.pf`: the name, then an 8-hex-digit path hash.
    Prefetch,
    /// `AppCrash_notepad++.exe_<16+ hex>_...`: one folder per report.
    Report,
    /// `notepad++.exe.12345.dmp`: the name, then the crashed process's id.
    Dump,
}

struct Kind {
    dirs: Vec<String>,
    shape: Shape,
    directory: bool,
}

fn kinds(env: &Env) -> Vec<Kind> {
    let wer: Vec<String> = [env.program_data.as_deref(), env.local_app_data.as_deref()]
        .into_iter()
        .flatten()
        .flat_map(|base| ["ReportArchive", "ReportQueue"].map(|leaf| format!(r"{base}\Microsoft\Windows\WER\{leaf}")))
        .collect();
    vec![
        Kind {
            dirs: env.system_root.iter().map(|r| format!(r"{r}\Prefetch")).collect(),
            shape: Shape::Prefetch,
            directory: false,
        },
        Kind { dirs: wer, shape: Shape::Report, directory: true },
        Kind {
            dirs: env.local_app_data.iter().map(|l| format!(r"{l}\CrashDumps")).collect(),
            shape: Shape::Dump,
            directory: false,
        },
    ]
}

fn ends_with_ci(text: &str, suffix: &str) -> bool {
    text.len() >= suffix.len()
        && text.is_char_boundary(text.len() - suffix.len())
        && text[text.len() - suffix.len()..].eq_ignore_ascii_case(suffix)
}

fn starts_with_ci(text: &str, prefix: &str) -> bool {
    text.len() >= prefix.len()
        && text.is_char_boundary(prefix.len())
        && text[..prefix.len()].eq_ignore_ascii_case(prefix)
}

/// The executable part of a name in one of the shapes, as the shape's
/// regular expression in 3.x captures it.
fn captured(leaf: &str, shape: Shape) -> Option<&str> {
    match shape {
        // ^(.+)-[0-9a-f]{8}\.pf$
        Shape::Prefetch => {
            if !ends_with_ci(leaf, ".pf") {
                return None;
            }
            let body = &leaf[..leaf.len() - 3];
            let (name, hash) = body.rsplit_once('-')?;
            (hash.len() == 8 && hash.bytes().all(|b| b.is_ascii_hexdigit()) && !name.is_empty()).then_some(name)
        }
        // ^App(?:Crash|Hang)_(.+?)_[0-9a-f]{16,}_ : the shortest name followed
        // by `_`, sixteen or more hex digits and another `_`.
        Shape::Report => {
            let rest = if starts_with_ci(leaf, "AppCrash_") {
                &leaf[9..]
            } else if starts_with_ci(leaf, "AppHang_") {
                &leaf[8..]
            } else {
                return None;
            };
            let bytes = rest.as_bytes();
            for (i, &b) in bytes.iter().enumerate().skip(1) {
                if b != b'_' {
                    continue;
                }
                let hex = bytes[i + 1..].iter().take_while(|c| c.is_ascii_hexdigit()).count();
                if hex >= 16 && bytes.get(i + 1 + hex) == Some(&b'_') {
                    return Some(&rest[..i]);
                }
            }
            None
        }
        // ^(.+)\.\d+\.dmp$
        Shape::Dump => {
            if !ends_with_ci(leaf, ".dmp") {
                return None;
            }
            let body = &leaf[..leaf.len() - 4];
            let digits = body.bytes().rev().take_while(u8::is_ascii_digit).count();
            if digits == 0 {
                return None;
            }
            let before = &body[..body.len() - digits];
            let name = before.strip_suffix('.')?;
            (!name.is_empty()).then_some(name)
        }
    }
}

/// `notepad++` for `NOTEPAD++.EXE`: lower case, without `.exe`.
fn exe_base(name: &str) -> String {
    let lower = name.to_lowercase();
    lower.strip_suffix(".exe").map(str::to_owned).unwrap_or(lower)
}

/// The executable a path is an artifact OF, or `None` when the path is not
/// exactly one of the shapes, directly inside its folder.
pub fn crash_artifact_exe(path: &str, env: &Env) -> Option<String> {
    let full = norm(path);
    let cut = full.rfind('\\')?;
    let parent = &full[..cut];
    let leaf = path.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next()?;
    for kind in kinds(env) {
        if !kind.dirs.iter().any(|d| norm(d) == parent) {
            continue;
        }
        if let Some(name) = captured(leaf, kind.shape) {
            return Some(exe_base(name));
        }
    }
    None
}

/// Every artifact whose executable `matches` accepts. A folder that cannot
/// be read (Prefetch without elevation) is simply empty.
pub fn scan_crash_artifacts(matches: &dyn Fn(&str) -> bool, env: &Env) -> Group<FileItem> {
    let mut items = Vec::new();
    for kind in kinds(env) {
        for dir in &kind.dirs {
            let Ok(entries) = std::fs::read_dir(dir) else { continue };
            for entry in entries.flatten() {
                let Ok(file_type) = entry.file_type() else { continue };
                if file_type.is_dir() != kind.directory {
                    continue;
                }
                let name = entry.file_name().to_string_lossy().into_owned();
                let Some(exe) = captured(&name, kind.shape) else { continue };
                if !matches(&exe_base(exe)) {
                    continue;
                }
                let path = format!(r"{}\{name}", dir.trim_end_matches('\\'));
                let max = if kind.directory { 200_000 } else { 1 };
                let size_bytes = measure_directory(&path, max, Duration::from_millis(8000));
                items.push(FileItem { path, size_bytes, ..FileItem::default() });
            }
        }
    }
    Group::of(items)
}
