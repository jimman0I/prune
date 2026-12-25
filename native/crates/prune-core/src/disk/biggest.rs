//! The biggest folders of a scan, for someone who does not want a map: what is
//! taking the room, by names they know.
use super::{Node, Tree};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Folder {
    pub path: String,
    pub size: u64,
}

/// Where Windows keeps other things. "Users" being the biggest folder tells
/// nobody anything, so these are opened and what is in them is listed instead.
/// Relative to the drive, lower case; `*` is any one name.
const CONTAINERS: [&[&str]; 9] = [
    &["users"],
    &["users", "*"],
    &["users", "*", "appdata"],
    &["users", "*", "appdata", "local"],
    &["users", "*", "appdata", "roaming"],
    &["users", "*", "appdata", "locallow"],
    &["program files"],
    &["program files (x86)"],
    &["programdata"],
];

fn holds_others(names: &[String]) -> bool {
    CONTAINERS.iter().any(|c| c.len() == names.len() && c.iter().zip(names).all(|(c, n)| *c == "*" || c == n))
}

fn walk(node: &Node, path: &str, names: &mut Vec<String>, out: &mut Vec<Folder>) {
    let folders = node.children.iter().flatten().filter(|c| c.is_folder() && c.size > 0);
    for child in folders {
        let path = format!("{}\\{}", path.trim_end_matches('\\'), child.name);
        names.push(child.name.to_lowercase());
        // One whose list was not kept cannot be opened, so it stands for itself.
        if holds_others(names) && child.children.is_some() {
            walk(child, &path, names, out);
        } else {
            out.push(Folder { path, size: child.size });
        }
        names.pop();
    }
}

/// The `most` largest folders under `root` (a drive), none inside another.
pub fn folders(tree: &Tree, root: &str, most: usize) -> Vec<Folder> {
    let mut out = Vec::new();
    walk(&tree.root, root, &mut Vec::new(), &mut out);
    out.sort_by_key(|f| std::cmp::Reverse(f.size));
    out.truncate(most);
    out
}
