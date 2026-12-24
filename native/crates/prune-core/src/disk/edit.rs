//! A scan kept true to what Prune itself has just moved: something sent to
//! Quarantine leaves the picture, and comes back when that is undone. 3.x kept
//! showing it until the next scan.
use super::{Counts, Node, Tree};

/// What was taken out of a scan, for putting it back.
#[derive(Debug, Clone, PartialEq)]
pub struct Taken {
    /// Where it was.
    pub path: String,
    node: Node,
}

fn counts_of(node: &Node) -> Counts {
    match (&node.counts, node.is_folder()) {
        (Some(c), _) => Counts { files: c.files, folders: c.folders + 1 },
        (None, false) => Counts { files: 1, folders: 0 },
        (None, true) => Counts { files: 0, folders: 1 },
    }
}

/// The names from the scan's root down to `path`, which is not the root itself.
fn way<'a>(root_path: &str, path: &'a str) -> Option<Vec<&'a str>> {
    let split = |p: &'a str| p.split(['\\', '/']).filter(|s| !s.is_empty()).collect::<Vec<_>>();
    let mut names = split(path);
    for part in root_path.split(['\\', '/']).filter(|s| !s.is_empty()) {
        if names.is_empty() || !names.remove(0).eq_ignore_ascii_case(part) {
            return None;
        }
    }
    (!names.is_empty()).then_some(names)
}

fn child_at(node: &Node, name: &str) -> Option<usize> {
    let lower = name.to_lowercase();
    node.children.as_ref()?.iter().position(|c| c.name.to_lowercase() == lower)
}

fn take(node: &mut Node, names: &[&str]) -> Option<Node> {
    let (first, rest) = names.split_first()?;
    let at = child_at(node, first)?;
    let children = node.children.as_mut()?;
    let taken = if rest.is_empty() { children.remove(at) } else { take(&mut children[at], rest)? };
    let inside = counts_of(&taken);
    node.size = node.size.saturating_sub(taken.size);
    node.allocated = node.allocated.map(|a| a.saturating_sub(taken.allocated.unwrap_or(0)));
    if let Some(c) = &mut node.counts {
        c.files = c.files.saturating_sub(inside.files);
        c.folders = c.folders.saturating_sub(inside.folders);
    }
    Some(taken)
}

fn put(node: &mut Node, names: &[&str], back: &Node) -> bool {
    let Some((first, rest)) = names.split_first() else { return false };
    let at = child_at(node, first);
    let Some(children) = node.children.as_mut() else { return false };
    let done = match (at, rest.is_empty()) {
        // Already there: a scan has seen it since.
        (Some(_), true) | (None, false) => false,
        (None, true) => {
            let at = children.iter().position(|c| c.size < back.size).unwrap_or(children.len());
            children.insert(at, back.clone());
            true
        }
        (Some(at), false) => put(&mut children[at], rest, back),
    };
    if done {
        let inside = counts_of(back);
        node.size += back.size;
        node.allocated = node.allocated.map(|a| a + back.allocated.unwrap_or(0));
        if let Some(c) = &mut node.counts {
            c.files += inside.files;
            c.folders += inside.folders;
        }
    }
    done
}

/// Takes `path` out of a scan of `root_path`, and off the size of every folder
/// it was in. `None` when the scan does not list it.
pub fn take_out(tree: &mut Tree, root_path: &str, path: &str) -> Option<Taken> {
    let names = way(root_path, path)?;
    Some(Taken { path: path.to_owned(), node: take(&mut tree.root, &names)? })
}

/// Puts it back. `false` when there is no place for it, or it is there already.
pub fn put_back(tree: &mut Tree, root_path: &str, taken: &Taken) -> bool {
    way(root_path, &taken.path).is_some_and(|names| put(&mut tree.root, &names, &taken.node))
}
