//! Broken shortcuts: `.lnk` files on the desktops, in the Start menu and among
//! the taskbar pins whose target is gone.
//!
//! A shortcut is listed only when its target is certainly not there: a path on
//! a fixed drive that Windows says does not exist. Anything that cannot be told
//! (a network share, a drive that may only be unplugged, a folder that refuses
//! to answer, a Store app with no path) is left alone.
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::settings::Settings;
use crate::startup::shortcut;

/// Shortcuts the person wants left alone.
const IGNORED: &str = "brokenShortcutsIgnored";

pub fn ignored(s: &Settings) -> Vec<String> {
    let list = s.rest.get(IGNORED).and_then(Value::as_array);
    list.map(|l| l.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

pub fn set_ignored(s: &mut Settings, paths: &[String]) {
    s.set_rest(IGNORED, Value::Array(paths.iter().cloned().map(Value::String).collect()));
}

/// Folders under a root that are followed; the Start menu is not deeper.
const DEPTH: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Desktop,
    StartMenu,
    Taskbar,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Broken {
    /// The shortcut itself.
    pub path: String,
    /// Its file name without `.lnk`.
    pub name: String,
    pub place: Place,
    pub target: String,
    /// The program's folder is gone with it, so Recommended may take it.
    pub sure: bool,
}

/// A question about a path, which may have no answer.
pub type Ask<'a, T> = Box<dyn Fn(&str) -> Option<T> + 'a>;

/// What a scan asks about the machine, so that a test can answer.
pub struct Look<'a> {
    /// Where a shortcut points; `None` when it has no path.
    pub target: Ask<'a, String>,
    /// Whether a path is there; `None` when that cannot be told.
    pub exists: Ask<'a, bool>,
    /// Whether this drive letter is a fixed drive that is present.
    pub fixed: Box<dyn Fn(char) -> bool + 'a>,
}

/// This machine.
pub fn this_machine() -> Look<'static> {
    let fixed: BTreeSet<char> =
        crate::clean::local_drives::list_fixed_drives().iter().filter_map(|d| d.drive.chars().next()).collect();
    Look {
        target: Box::new(|link| Some(crate::winreg::expand_env(&shortcut::read(link)?.target))),
        exists: Box::new(|target| Path::new(target).try_exists().ok()),
        fixed: Box::new(move |letter| fixed.contains(&letter)),
    }
}

fn gone(target: &str, look: &Look) -> bool {
    let mut chars = target.chars();
    let (Some(letter), Some(':'), Some('\\')) = (chars.next(), chars.next(), chars.next()) else { return false };
    // Windows Installer's own stand-ins (advertised shortcuts) say nothing
    // about whether the program is there.
    if target.to_ascii_lowercase().contains(r"\windows\installer\") {
        return false;
    }
    (look.fixed)(letter.to_ascii_uppercase()) && (look.exists)(target) == Some(false)
}

/// The folder the target was in is gone too. Where the folder remains, the
/// program may only have renamed its file, and the same goes for an old version
/// folder beside a newer one.
fn surely(target: &str, look: &Look) -> bool {
    let missing = |path: &str| (look.exists)(path) == Some(false);
    let Some((folder, _)) = target.rsplit_once('\\') else { return false };
    match folder.rsplit_once('\\') {
        Some((above, name)) if versioned(name) => missing(folder) && missing(above),
        _ => missing(folder),
    }
}

/// A folder named for a version, like `app-1.0.9001`.
fn versioned(name: &str) -> bool {
    name.as_bytes().windows(3).any(|w| w[0].is_ascii_digit() && w[1] == b'.' && w[2].is_ascii_digit())
}

/// Every broken shortcut under `roots`, in name order.
pub fn find(roots: &[(Place, PathBuf)], look: &Look) -> Vec<Broken> {
    let mut seen = BTreeSet::new();
    let mut found = Vec::new();
    for (place, root) in roots {
        walk(*place, root, DEPTH, look, &mut seen, &mut found);
    }
    found.sort_by_key(|b| (b.name.to_lowercase(), b.path.to_lowercase()));
    found
}

fn walk(place: Place, folder: &Path, depth: usize, look: &Look, seen: &mut BTreeSet<String>, found: &mut Vec<Broken>) {
    let Ok(entries) = fs::read_dir(folder) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        // A junction reports as neither, so it is not followed.
        let Ok(kind) = entry.file_type() else { continue };
        if kind.is_dir() {
            if depth > 0 {
                walk(place, &path, depth - 1, look, seen, found);
            }
            continue;
        }
        if !path.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk")) {
            continue;
        }
        let full = path.display().to_string();
        if !seen.insert(full.to_lowercase()) {
            continue;
        }
        let Some(target) = (look.target)(&full) else { continue };
        if gone(&target, look) {
            let name = path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            let sure = surely(&target, look);
            found.push(Broken { path: full, name, place, target, sure });
        }
    }
}

/// Points the shortcut at `target`, keeping its arguments, icon and the rest.
pub fn retarget(link: &Path, target: &str) -> Result<(), String> {
    if !Path::new(target).exists() {
        return Err("That file is not there.".into());
    }
    shortcut::retarget(&link.display().to_string(), target)
}

/// The places this machine keeps shortcuts a person sees.
#[cfg(windows)]
pub fn roots() -> Vec<(Place, PathBuf)> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{
        FOLDERID_CommonPrograms, FOLDERID_Desktop, FOLDERID_Programs, FOLDERID_PublicDesktop, FOLDERID_RoamingAppData,
        KF_FLAG_DEFAULT, SHGetKnownFolderPath,
    };
    let known = |id| {
        // SAFETY: Windows allocates the string; it is copied, then freed once.
        unsafe {
            let raw = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
            let path = raw.to_string().ok().map(PathBuf::from);
            CoTaskMemFree(Some(raw.as_ptr().cast()));
            path
        }
    };
    let pins = known(&FOLDERID_RoamingAppData)
        .map(|a| a.join(r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar"));
    [
        (Place::Desktop, known(&FOLDERID_Desktop)),
        (Place::Desktop, known(&FOLDERID_PublicDesktop)),
        (Place::StartMenu, known(&FOLDERID_Programs)),
        (Place::StartMenu, known(&FOLDERID_CommonPrograms)),
        (Place::Taskbar, pins),
    ]
    .into_iter()
    .filter_map(|(place, path)| Some((place, path?)))
    .collect()
}

#[cfg(not(windows))]
pub fn roots() -> Vec<(Place, PathBuf)> {
    Vec::new()
}
