//! From a program file or a shortcut to the installed program it belongs to
//! (3.x `services/programFinder.js`).
//!
//! Dropping a `.exe` or `.lnk` on the Applications screen hands over a path;
//! this says which installed program owns it, with the same folder matching
//! Hunter uses ([`match_hunted`]), so the two cannot disagree. It only
//! LOOKS. The answer is a suggestion the screen turns into the ordinary
//! uninstall dialog (which asks before it removes anything) or Forced
//! uninstall (which scans, then asks).

use super::hunter::match_hunted;
use super::model::Program;
use super::protection::{Env, os_component_refusal};

/// Far beyond any real path, low enough to refuse an enormous one.
pub const MAX_PATH_LENGTH: usize = 4096;

/// A program file as it was given, or the program a shortcut points at.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Via {
    Program,
    Shortcut,
}

/// Why a path cannot be looked up at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unresolved {
    /// The file is gone.
    Missing,
    /// A shortcut that points at nothing readable.
    NoTarget,
    /// A shortcut to a folder, a document, a URL or a network path.
    NotProgram,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    /// An installed program owns it: its index in the programs given.
    Matched {
        exe: String,
        via: Via,
        program: usize,
    },
    /// Nothing installed owns it: Forced uninstall can be offered, seeded
    /// with this name and folder.
    Unmatched {
        exe: String,
        via: Via,
        name: String,
        folder: String,
    },
    /// Part of Windows: nothing is offered.
    Windows {
        exe: String,
        via: Via,
    },
    Unresolved(Unresolved),
}

/// The same rule as the Explorer verbs and Hunter: an absolute path on a
/// drive letter, no `..`, no control characters, none of the characters
/// Windows forbids in a name, a sane length.
pub fn is_drive_path(value: &str) -> bool {
    let b = value.as_bytes();
    if b.len() < 3 || value.chars().count() > MAX_PATH_LENGTH {
        return false;
    }
    if !(b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\') {
        return false;
    }
    if value.chars().any(|c| c < ' ' || c == '\u{7f}' || matches!(c, '<' | '>' | '"' | '|' | '?' | '*')) {
        return false;
    }
    if value[2..].contains(':') {
        return false;
    }
    !value.split('\\').any(|segment| segment == "..")
}

/// Why this cannot be looked up, or `None` when it can: a drive path that
/// ends in `.exe` or `.lnk`.
pub fn validate_program_file_path(path: &str) -> Option<&'static str> {
    if !is_drive_path(path) {
        return Some("Give the full path of a program (.exe) or a shortcut (.lnk) on a drive.");
    }
    let lower = path.to_lowercase();
    if !(lower.ends_with(".exe") || lower.ends_with(".lnk")) {
        return Some("Only a program (.exe) or a shortcut (.lnk) can be looked up.");
    }
    None
}

fn norm(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    let mut last_slash = false;
    for c in path.chars() {
        if c == '/' || c == '\\' {
            if !last_slash {
                out.push('\\');
            }
            last_slash = true;
        } else {
            out.extend(c.to_lowercase());
            last_slash = false;
        }
    }
    while out.ends_with('\\') {
        out.pop();
    }
    out
}

fn is_under(path: &str, root: &str) -> bool {
    let (p, r) = (norm(path), norm(root));
    p == r || p.starts_with(&format!("{r}\\"))
}

/// Looks a program file or shortcut up. `Err` is a path that is not one;
/// everything else is an answer. `is_file` and `resolve_shortcut` are the
/// disk and the shell, handed in so the rules are tested without either.
pub fn find_program_for_file(
    path: &str,
    programs: &[Program],
    env: &Env,
    is_file: impl Fn(&str) -> bool,
    resolve_shortcut: impl Fn(&str) -> Option<String>,
) -> Result<Found, &'static str> {
    if let Some(problem) = validate_program_file_path(path) {
        return Err(problem);
    }
    if !is_file(path) {
        return Ok(Found::Unresolved(Unresolved::Missing));
    }
    let (exe, via) = if path.to_lowercase().ends_with(".lnk") {
        let Some(target) = resolve_shortcut(path).map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()) else {
            return Ok(Found::Unresolved(Unresolved::NoTarget));
        };
        // Only a program on a drive: a folder, a document, a URL, an
        // unexpanded %variable% or a network path is not something to match.
        if !is_drive_path(&target) || !target.to_lowercase().ends_with(".exe") {
            return Ok(Found::Unresolved(Unresolved::NotProgram));
        }
        (target, Via::Shortcut)
    } else {
        (path.to_owned(), Via::Program)
    };

    if env.system_root.as_deref().is_some_and(|root| is_under(&exe, root)) {
        return Ok(Found::Windows { exe, via });
    }
    if let Some(program) = match_hunted(&exe, programs, &[], env).program {
        return Ok(Found::Matched { exe, via, program });
    }
    // A Windows component outside the Windows folder (WindowsApps, the shared
    // runtimes) that no program claims is not something to offer a removal for.
    if os_component_refusal(&exe, env).is_some() {
        return Ok(Found::Windows { exe, via });
    }
    let slash = exe.rfind('\\').unwrap_or(0);
    let leaf = &exe[slash + 1..];
    let name = leaf.strip_suffix(".exe").or_else(|| leaf.strip_suffix(".EXE")).unwrap_or(leaf).to_owned();
    let folder = exe[..slash].to_owned();
    Ok(Found::Unmatched { exe, via, name, folder })
}

/// The program a `.lnk` points at, or `None` when it has no readable target
/// (a shortcut to a Store app or a deleted file).
#[cfg(windows)]
pub fn resolve_shortcut_target(path: &str) -> Option<String> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile,
        STGM_READ,
    };
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
    use windows::core::{Interface, PCWSTR};

    fn read(path: &str) -> windows::core::Result<String> {
        // SAFETY: the buffers outlive each call, and the interfaces are released on drop.
        unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            let file: IPersistFile = link.cast()?;
            let wide: Vec<u16> = path.encode_utf16().chain(std::iter::once(0)).collect();
            file.Load(PCWSTR(wide.as_ptr()), STGM_READ)?;
            let mut buffer = [0u16; 32768];
            link.GetPath(&mut buffer, std::ptr::null_mut(), 0)?;
            let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
            Ok(String::from_utf16_lossy(&buffer[..end]))
        }
    }

    // SAFETY: balanced below, as in `dialogs`.
    unsafe {
        let initialised = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let target = read(path).ok().filter(|t| !t.trim().is_empty());
        if initialised {
            CoUninitialize();
        }
        target
    }
}

#[cfg(not(windows))]
pub fn resolve_shortcut_target(_: &str) -> Option<String> {
    None
}
