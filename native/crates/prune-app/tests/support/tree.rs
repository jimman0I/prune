//! Checking a screen-reader tree the way AccessKit does.
use std::collections::{HashMap, HashSet};

use accesskit::NodeId;

pub fn by_id(update: &accesskit::TreeUpdate) -> HashMap<NodeId, &accesskit::Node> {
    update.nodes.iter().map(|(id, n)| (*id, n)).collect()
}

/// AccessKit refuses a tree with a dangling child, a node nobody owns, or a
/// duplicate id; check the same things here, with the root as the only orphan.
pub fn assert_valid(update: &accesskit::TreeUpdate) {
    let nodes = by_id(update);
    assert_eq!(nodes.len(), update.nodes.len(), "an id appears twice");
    let root = update.tree.as_ref().expect("a full tree names its root").root;
    assert!(nodes.contains_key(&root));
    let mut owned = HashSet::new();
    for node in nodes.values() {
        for child in node.children() {
            assert!(nodes.contains_key(child), "child {child:?} is not in the tree");
            assert!(owned.insert(*child), "{child:?} has two parents");
        }
    }
    for id in nodes.keys() {
        assert!(*id == root || owned.contains(id), "{id:?} has no parent");
    }
    assert!(nodes.contains_key(&update.focus));
}
