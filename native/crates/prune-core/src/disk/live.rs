//! The picture so far, while a folder walk is still going (3.x `lib/liveTree.js`):
//! two levels, largest first, the rest of each folder as one block.
use std::collections::HashMap;

use super::{Folded, Kind, Node, Tree, sort_by_size};

const DEPTH: usize = 2;
const MAX_CHILDREN: usize = 60;

#[derive(Debug, Default)]
struct Folder {
    size: u64,
    allocated: u64,
    folders: HashMap<String, Folder>,
    files: Vec<(Box<str>, u64, u64)>,
}

#[derive(Debug)]
pub struct LiveTree {
    name: String,
    root: Folder,
}

impl LiveTree {
    pub fn new(name: &str) -> LiveTree {
        LiveTree { name: name.to_owned(), root: Folder::default() }
    }

    /// A file found in `folders`, the names below the folder being scanned.
    pub fn add(&mut self, folders: &[String], name: &str, size: u64, allocated: u64) {
        if size == 0 {
            return;
        }
        let mut node = &mut self.root;
        node.size += size;
        node.allocated += allocated;
        for folder in folders.iter().take(DEPTH) {
            if !node.folders.contains_key(folder) {
                node.folders.insert(folder.clone(), Folder::default());
            }
            node = node.folders.get_mut(folder).expect("just put there");
            node.size += size;
            node.allocated += allocated;
        }
        if folders.len() < DEPTH {
            node.files.push((name.into(), size, allocated));
        }
    }

    pub fn snapshot(&self) -> Tree {
        Tree { root: view(&self.name, &self.root, 0), folded_exts: Vec::new(), truncated: true }
    }
}

fn view(name: &str, folder: &Folder, level: usize) -> Node {
    let mut node = Node { name: name.into(), size: folder.size, allocated: Some(folder.allocated), ..Node::default() };
    if level >= DEPTH {
        return node;
    }
    let mut children: Vec<Node> = folder.folders.iter().map(|(n, f)| view(n, f, level + 1)).collect();
    children.extend(folder.files.iter().map(|(n, size, allocated)| Node {
        name: n.clone(),
        kind: Kind::File,
        size: *size,
        allocated: (*allocated > 0).then_some(*allocated),
        ..Node::default()
    }));
    // The map holds folders in no order: names settle ties, so cells do not swap
    // places between two pictures.
    children.sort_by(|a, b| a.name.cmp(&b.name));
    sort_by_size(&mut children);
    if children.len() > MAX_CHILDREN {
        let rest = children.split_off(MAX_CHILDREN);
        node.folded = Some(Box::new(Folded {
            count: rest.len() as u64,
            size: rest.iter().map(|c| c.size).sum(),
            ..Folded::default()
        }));
    }
    node.children = Some(children);
    node
}
