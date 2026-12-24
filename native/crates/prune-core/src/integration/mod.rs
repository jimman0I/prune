//! Prune's own places in Windows: the right-click menu, starting at sign-in and
//! "run as administrator". All of it is this account's (HKCU), needs no
//! administrator and can be taken out again. Only an installed copy may write any
//! of it: a build in somebody's source folder must never point Windows at itself.
use std::path::Path;

use crate::clean::scheduled_task::is_build_output;
use crate::removal::regexe;
#[cfg(windows)]
use crate::winreg::{Key, Root};

pub mod captions;
pub mod explorer_menu;
pub mod run_as_admin;
pub mod start_with_windows;
#[cfg(all(test, windows))]
mod tests;

/// This program, and the part of the registry it may speak of. Tests give a
/// throwaway key; everybody else [`Place::system`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub exe: String,
    /// Under HKCU, where `Software` is.
    pub software: String,
    /// An installed copy, and not a build.
    pub installed: bool,
}

impl Place {
    pub fn system() -> Place {
        let exe = std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let installed = !cfg!(debug_assertions) && is_prune(&exe) && !is_build_output(Path::new(&exe));
        Place { exe, software: "Software".into(), installed }
    }

    fn is_me(&self, exe: &str) -> bool {
        self.exe.to_lowercase() == exe.to_lowercase()
    }

    /// `path` under this place's `Software`.
    fn key(&self, path: &str) -> String {
        format!(r"{}\{path}", self.software)
    }
}

/// A full path on a drive to a program named Prune.
pub fn is_prune(exe: &str) -> bool {
    let bytes = exe.as_bytes();
    bytes.len() > 3
        && bytes[0].is_ascii_alphabetic()
        && &bytes[1..3] == br":\"
        && !exe.contains(['\r', '\n'])
        && exe.to_lowercase().ends_with(r"\prune.exe")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// A copy that is not installed, or a folder no command line can name.
    Unsupported,
    Windows(String),
}

impl std::fmt::Display for Refused {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refused::Unsupported => f.write_str("This can only be set from the installed Prune app."),
            Refused::Windows(why) => f.write_str(why),
        }
    }
}

type Done<T = ()> = Result<T, Refused>;

#[cfg(windows)]
fn read(key: &str, name: &str) -> Option<String> {
    Key::open(Root::CurrentUser, key)?.string(name)
}

#[cfg(windows)]
fn write(key: &str, values: &[(&str, &str)]) -> Done {
    let open = Key::create(Root::CurrentUser, key).map_err(Refused::Windows)?;
    values.iter().try_for_each(|(name, text)| open.set_string(name, text)).map_err(Refused::Windows)
}

/// Something that is already gone is what was asked for.
fn gone(done: std::io::Result<()>) -> Done {
    match done {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(Refused::Windows(e.to_string())),
        _ => Ok(()),
    }
}

fn delete_value(key: &str, name: &str) -> Done {
    gone(regexe::delete_value(&format!(r"HKCU\{key}"), name))
}

fn delete_key(key: &str) -> Done {
    gone(regexe::delete_key(&format!(r"HKCU\{key}")))
}

#[cfg(not(windows))]
fn read(_: &str, _: &str) -> Option<String> {
    None
}

#[cfg(not(windows))]
fn write(_: &str, _: &[(&str, &str)]) -> Done {
    Err(Refused::Unsupported)
}

const RUN: &str = r"Microsoft\Windows\CurrentVersion\Run";
const APPROVED_RUN: &str = r"Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run";

/// Windows' own on/off mark for the sign-in entry of this name: whether it lets
/// it run, and whether there is a mark at all.
#[cfg(windows)]
fn approved(place: &Place, name: &str) -> (bool, bool) {
    let mark = Key::open(Root::CurrentUser, &place.key(APPROVED_RUN)).and_then(|k| k.value(name));
    let bytes = match &mark {
        Some(crate::winreg::Value::Binary(b)) => Some(b.as_slice()),
        _ => None,
    };
    (crate::startup::approved::is_enabled(bytes), mark.is_some())
}

#[cfg(not(windows))]
fn approved(_: &Place, _: &str) -> (bool, bool) {
    (true, false)
}
