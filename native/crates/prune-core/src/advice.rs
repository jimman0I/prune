//! What "Recommended" picks: plain functions of what Prune already read.
//! Unknown is never a reason to tick.
use std::cmp::Reverse;

use crate::disk::duplicates::{Copy, Group};

/// `folder` as a prefix of the paths inside it.
fn prefix(folder: &str) -> String {
    format!("{}\\", folder.trim_end_matches('\\').to_lowercase())
}

/// The copies in `downloads` that can go, always leaving one of each group.
/// Where every copy is in there, the one with the plainest path stays.
pub fn downloads_copies(groups: &[Group], downloads: &str) -> Vec<String> {
    if downloads.is_empty() {
        return Vec::new();
    }
    let root = prefix(downloads);
    let mut out = Vec::new();
    for group in groups {
        let mut here: Vec<&Copy> = group.files.iter().filter(|f| f.path.to_lowercase().starts_with(&root)).collect();
        if here.len() == group.files.len() {
            here.sort_by_key(|f| Reverse((f.path.len(), &f.path)));
            here.pop();
        }
        out.extend(here.into_iter().map(|f| f.path.clone()));
    }
    out
}
