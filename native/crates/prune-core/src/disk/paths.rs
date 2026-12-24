//! Where in a drive the screen is: roots, the trail of folders, and finding a
//! folder in a scan (3.x `driveRoot.js`, `breadcrumbTrail.js`, `mftSubtree.js`).
use super::{Node, Tree};

/// The drive a path is on (`C`), if it is on one.
pub fn drive_letter_of(path: &str) -> Option<char> {
    let mut chars = path.trim().chars();
    let letter = chars.next().filter(char::is_ascii_alphabetic)?;
    let after = (chars.next(), chars.next());
    matches!(after, (Some(':'), None | Some('\\' | '/'))).then(|| letter.to_ascii_uppercase())
}

/// `C:\`.
pub fn root_of_drive(letter: char) -> String {
    format!(r"{}:\", letter.to_ascii_uppercase())
}

/// The letter when `path` is a whole drive and not a folder on it.
pub fn drive_root_letter(path: &str) -> Option<char> {
    let letter = drive_letter_of(path)?;
    path.trim()[2..].chars().all(|c| matches!(c, '\\' | '/')).then_some(letter)
}

pub fn join(parent: &str, name: &str) -> String {
    if parent.ends_with('\\') { format!("{parent}{name}") } else { format!(r"{parent}\{name}") }
}

/// The folder a path is in: `C:\` for `C:\Games`, `None` at a root.
pub fn parent(path: &str) -> Option<String> {
    let trail = breadcrumbs(path);
    trail.len().checked_sub(2).map(|i| trail[i].path.clone())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crumb {
    pub label: String,
    pub path: String,
}

fn parts(text: &str) -> impl Iterator<Item = &str> {
    text.split(['\\', '/']).filter(|p| !p.is_empty())
}

/// Every step from the drive (or the network share, which is one step) down.
pub fn breadcrumbs(path: &str) -> Vec<Crumb> {
    let text = path.trim();
    let mut names = parts(text);
    let Some(first) = names.next() else { return Vec::new() };
    let mut trail = Vec::new();
    let mut current = if text.starts_with(r"\\") || text.starts_with("//") {
        let root = format!(r"\\{first}\{}", names.next().unwrap_or(""));
        trail.push(Crumb { label: root.clone(), path: root.clone() });
        root
    } else {
        trail.push(Crumb { label: first.to_owned(), path: format!(r"{first}\") });
        first.to_owned()
    };
    for name in names {
        current = format!(r"{current}\{name}");
        trail.push(Crumb { label: name.to_owned(), path: current.clone() });
    }
    trail
}

/// The folder at `path` in a scan of `root_path`, when the scan holds its list.
/// `None` past the depth limit: that is "not known", never "empty".
pub fn folder_at<'a>(tree: &'a Tree, root_path: &str, path: &str) -> Option<&'a Node> {
    let mut wanted = parts(path);
    for part in parts(root_path) {
        if !wanted.next()?.eq_ignore_ascii_case(part) {
            return None;
        }
    }
    let mut node = &tree.root;
    for name in wanted {
        let lower = name.to_lowercase();
        node = node.children.as_ref()?.iter().find(|c| c.is_folder() && c.name.to_lowercase() == lower)?;
    }
    node.children.is_some().then_some(node)
}

/// Moves one file or folder to Quarantine. The error is for the person.
pub fn quarantine(
    store: &crate::removal::quarantine::Store,
    guard: &crate::clean::path_guard::PathGuard,
    path: &str,
) -> Result<crate::removal::quarantine::Manifest, MoveError> {
    if let Some(reason) = guard.reason(path) {
        return Err(MoveError::Protected(reason.into()));
    }
    store.quarantine_one(path).map_err(|e| {
        MoveError::Failed(match e.raw_os_error() {
            Some(2 | 3) => "That path is no longer there.".into(),
            Some(5 | 32 | 33) => "Something is using that, or it is not yours to move.".into(),
            Some(17) => "That is on a different drive from the quarantine, so it cannot be moved there safely.".into(),
            _ => e.to_string(),
        })
    })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MoveError {
    /// Prune will not move this, and why.
    Protected(String),
    Failed(String),
}
