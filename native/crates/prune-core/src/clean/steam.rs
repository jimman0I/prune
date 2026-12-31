//! Steam keeps games, and their shader caches, in libraries on any drive. A
//! rule names a folder under the `steamapps` of Steam's default place; it is
//! looked for in every library Steam lists.
use std::path::Path;

use super::expand::expand_path;
use crate::programs::launchers::parse_library_paths;

const DEFAULT: &str = r"%PROGRAMFILES(X86)%\Steam";

/// Steam's folder and every library it lists, each once.
pub fn libraries(root: &str) -> Vec<String> {
    let mut all = vec![root.to_owned()];
    let list = Path::new(root).join("steamapps").join("libraryfolders.vdf");
    if let Ok(vdf) = std::fs::read_to_string(list) {
        for library in parse_library_paths(&vdf) {
            if !all.iter().any(|one| one.eq_ignore_ascii_case(&library)) {
                all.push(library);
            }
        }
    }
    all
}

/// A path under `written_for`'s `steamapps`, as the same path in each library;
/// any other path as it is.
pub fn in_every_library(path: String, written_for: &str, libraries: &[String]) -> Vec<String> {
    let root = written_for.trim_end_matches(['\\', '/']);
    let start = format!(r"{root}\steamapps\");
    if !path.get(..start.len()).is_some_and(|head| head.eq_ignore_ascii_case(&start)) {
        return vec![path];
    }
    let rest = &path[root.len()..];
    libraries.iter().map(|library| format!("{}{rest}", library.trim_end_matches(['\\', '/']))).collect()
}

/// Where Steam says it is, else where it installs by default.
fn root() -> String {
    #[cfg(windows)]
    {
        use crate::winreg::{Key, Root};
        let own = Key::open(Root::CurrentUser, r"Software\Valve\Steam").and_then(|key| key.string("SteamPath"));
        if let Some(path) = own.filter(|p| !p.is_empty()) {
            return path.replace('/', r"\");
        }
    }
    expand_path(DEFAULT)
}

/// [`expand_path`] for the paths of a delete action.
pub fn expand_all(raw: &[String]) -> Vec<String> {
    let written_for = expand_path(DEFAULT);
    let mut found: Option<Vec<String>> = None;
    let mut all = Vec::with_capacity(raw.len());
    for path in raw.iter().map(|p| expand_path(p)) {
        if path.to_ascii_lowercase().contains(r"\steam\steamapps\") {
            let libraries = found.get_or_insert_with(|| libraries(&root()));
            all.extend(in_every_library(path, &written_for, libraries));
        } else {
            all.push(path);
        }
    }
    all
}
