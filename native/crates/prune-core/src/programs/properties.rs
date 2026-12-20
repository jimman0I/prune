//! Which file a program's Properties sheet is for (3.x
//! `services/fileProperties.js`): the program's own executable, never its
//! uninstaller, and only a real file given as a full path.

use std::path::Path;

use super::model::Program;
use super::paths::icon_source_for;
use super::versions::find_main_executable;

/// `\windows\system32\`, `\windows\syswow64\`, or msiexec, rundll32 or cmd:
/// Windows' own tools stand for no program in particular, so a DisplayIcon
/// pointing at one is not "the program's file".
fn is_system_tool(path: &str) -> bool {
    let p = path.to_lowercase().replace('/', "\\");
    if p.contains("\\windows\\system32\\") || p.contains("\\windows\\syswow64\\") {
        return true;
    }
    let leaf = p.rsplit('\\').next().unwrap_or("");
    matches!(leaf, "msiexec.exe" | "rundll32.exe" | "cmd.exe")
}

/// Vendors often register their uninstaller or installer as the icon
/// (`PawnIO\uninstall.exe,0`, `bin\Setup.exe`); neither is the program.
fn is_not_the_program(file_name: &str) -> bool {
    let n = file_name.to_lowercase();
    ["unins", "uninst", "uninstall", "setup"].iter().any(|p| n.starts_with(p))
}

fn leaf(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// The executable a program is built around: the vendor's DisplayIcon when
/// that is an `.exe` of its own that exists, else what [`find_main_executable`]
/// finds in its folder. `None` when neither gives a file.
pub fn main_executable_for(program: &Program) -> Option<String> {
    main_executable_with(program, |p| Path::new(p).exists(), find_main_executable)
}

/// [`main_executable_for`] with the disk and the folder search handed in.
pub fn main_executable_with(
    program: &Program,
    exists: impl Fn(&str) -> bool,
    find: impl Fn(&str, &str) -> Option<String>,
) -> Option<String> {
    if let Some(declared) = icon_source_for(program) {
        let path = declared.path;
        if path.to_lowercase().ends_with(".exe")
            && !is_system_tool(&path)
            && !is_not_the_program(leaf(&path))
            && exists(&path)
        {
            return Some(path);
        }
    }
    let location = program.install_location.as_deref().filter(|l| !l.trim().is_empty())?;
    let found = find(location, &program.name)?;
    (found.to_lowercase().ends_with(".exe") && !is_system_tool(&found)).then_some(found)
}

/// Whether `target` may be handed to the shell's Properties verb: a full path
/// (drive or UNC), no control characters or quotes, not a device path, a file
/// that exists. The path is passed as data and nothing runs it.
pub fn resolve_properties_target(target: &str) -> Result<String, &'static str> {
    let raw = target.trim();
    if raw.is_empty() {
        return Err("No file given.");
    }
    if raw.chars().count() > 32767 || raw.chars().any(|c| c < ' ' || c == '"') {
        return Err("That is not a file path.");
    }
    let b: Vec<char> = raw.chars().collect();
    let slash = |c: char| c == '\\' || c == '/';
    if b.len() >= 4 && slash(b[0]) && slash(b[1]) && (b[2] == '.' || b[2] == '?') && slash(b[3]) {
        return Err("That is not a file path.");
    }
    let drive = b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == ':' && slash(b[2]);
    let unc = b.len() >= 5 && slash(b[0]) && slash(b[1]) && {
        let rest: String = b[2..].iter().collect();
        let mut parts = rest.split(['\\', '/']);
        parts.next().is_some_and(|s| !s.is_empty()) && parts.next().is_some_and(|s| !s.is_empty())
    };
    if !(drive || unc) {
        return Err("Needs the full path to a file.");
    }
    let path = raw.replace('/', "\\");
    match std::fs::metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Err("That file is no longer on disk."),
        Err(_) => Err("That file could not be read."),
        Ok(m) if m.is_dir() => Err("That is a folder, not a file."),
        Ok(_) => Ok(path),
    }
}
