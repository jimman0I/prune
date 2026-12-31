//! A scan as it is saved: folders with their totals, and only the largest files
//! (3.x `lib/scanArchive.js`, `lib/compactTree.js`). 3.x reads what 4.0 writes
//! and the other way round.
use std::cmp::Reverse;
use std::collections::HashMap;

use serde::{Deserialize, Deserializer, Serialize};

use super::paths::join;
use super::{Counts, Folded, Kind, Mark, Node, Tree, snug, sort_by_size};

pub const VERSION: u64 = 1;
const MAX_NODES: u64 = 3_000_000;
/// 3.x's limit is 64. Neither version keeps more than twelve levels, and the
/// reader stops at about this one by itself.
const MAX_DEPTH: usize = 60;
const MAX_TOP_FILES: usize = 1000;
const TOP_FILES: usize = 200;
const MAX_NAME: usize = 1024;
const MAX_PATH: usize = 4096;

/// A figure that is not a sensible number is left out rather than refused.
fn figure<'de, D: Deserializer<'de>>(d: D) -> Result<Option<u64>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Any {
        Whole(u64),
        Real(f64),
        Other(serde::de::IgnoredAny),
    }
    Ok(match Any::deserialize(d)? {
        Any::Whole(n) => Some(n),
        // 3.x wrote dates with a fraction of a millisecond.
        Any::Real(n) if n.is_finite() && n >= 0.0 => Some(n as u64),
        Any::Real(_) | Any::Other(_) => None,
    })
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Folder {
    #[serde(rename = "n")]
    pub name: Box<str>,
    #[serde(rename = "s")]
    pub size: u64,
    #[serde(rename = "a", default, skip_serializing_if = "Option::is_none", deserialize_with = "figure")]
    pub allocated: Option<u64>,
    #[serde(rename = "m", default, skip_serializing_if = "Option::is_none", deserialize_with = "figure")]
    pub modified: Option<u64>,
    /// Files and folders inside, at any depth. Absent: the scan did not list it.
    #[serde(rename = "f", default, skip_serializing_if = "Option::is_none", deserialize_with = "figure")]
    pub files: Option<u64>,
    #[serde(rename = "d", default, skip_serializing_if = "Option::is_none", deserialize_with = "figure")]
    pub folders: Option<u64>,
    /// Files right in it, and their bytes.
    #[serde(rename = "fc", default, skip_serializing_if = "Option::is_none", deserialize_with = "figure")]
    pub own_files: Option<u64>,
    #[serde(rename = "fb", default, skip_serializing_if = "Option::is_none", deserialize_with = "figure")]
    pub own_bytes: Option<u64>,
    #[serde(rename = "c", default, skip_serializing_if = "Vec::is_empty", deserialize_with = "snug")]
    pub children: Vec<Folder>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TopFile {
    #[serde(rename = "p")]
    pub path: String,
    #[serde(rename = "s")]
    pub size: u64,
    #[serde(rename = "a", default, skip_serializing_if = "Option::is_none", deserialize_with = "figure")]
    pub allocated: Option<u64>,
    #[serde(rename = "m", default, skip_serializing_if = "Option::is_none", deserialize_with = "figure")]
    pub modified: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Archive {
    pub v: u64,
    pub root: Folder,
    #[serde(default)]
    pub top: Vec<TopFile>,
}

/// Reads and checks one: how many folders it holds goes with it.
pub fn parse(json: &[u8]) -> Result<(Archive, u64), String> {
    #[derive(Deserialize)]
    struct Version {
        v: Option<u64>,
    }
    let not_ours = || "That is not a saved-scan file this version of Prune understands.".to_owned();
    let version: Version = serde_json::from_slice(json).map_err(|_| not_ours())?;
    if version.v != Some(VERSION) {
        return Err(not_ours());
    }
    let archive = serde_json::from_slice(json).map_err(|_| "The scan contains a folder that is not valid.")?;
    check(archive)
}

pub fn check(mut archive: Archive) -> Result<(Archive, u64), String> {
    let named = |f: &Folder| !f.name.is_empty() && f.name.len() <= MAX_NAME;
    if archive.v != VERSION {
        return Err("That is not a saved-scan file this version of Prune understands.".into());
    }
    if !named(&archive.root) {
        return Err("The scan has no valid root folder.".into());
    }
    let mut count = 1;
    let mut stack = vec![(&archive.root, 0)];
    while let Some((folder, depth)) = stack.pop() {
        if !folder.children.is_empty() && depth + 1 > MAX_DEPTH {
            return Err("The scan nests deeper than Prune saves.".into());
        }
        for child in &folder.children {
            if !named(child) {
                return Err("The scan contains a folder that is not valid.".into());
            }
            count += 1;
            if count > MAX_NODES {
                return Err("The scan has more folders than Prune saves.".into());
            }
            stack.push((child, depth + 1));
        }
    }
    archive.top.truncate(MAX_TOP_FILES);
    archive.top.retain(|f| f.path.len() <= MAX_PATH);
    Ok((archive, count))
}

/// The part of a scan that is worth keeping. `root` is the folder scanned.
pub fn compact(tree: &Tree, root: &str) -> Archive {
    fn date(m: Option<i64>) -> Option<u64> {
        m.and_then(|m| u64::try_from(m).ok())
    }
    fn trim(top: &mut Vec<TopFile>) {
        top.sort_by_key(|f| Reverse(f.size));
        top.truncate(TOP_FILES);
    }
    fn walk(node: &Node, path: &str, top: &mut Vec<TopFile>) -> Folder {
        let mut out = Folder {
            name: node.name.clone(),
            size: node.size,
            allocated: node.allocated,
            modified: date(node.modified),
            ..Folder::default()
        };
        let Some(children) = &node.children else { return out };
        let (mut files, mut folders, mut own_files, mut own_bytes) = (0, 0, 0, 0);
        if let Some(folded) = &node.folded {
            files += folded.count;
            own_files += folded.count;
            own_bytes += folded.size;
        }
        for child in children.iter().filter(|c| c.mark != Mark::Unscanned) {
            if child.is_folder() {
                let kept = walk(child, &join(path, &child.name), top);
                folders += 1 + kept.folders.unwrap_or(0);
                files += kept.files.unwrap_or(0);
                out.children.push(kept);
                continue;
            }
            files += 1;
            own_files += 1;
            own_bytes += child.size;
            if child.size > 0 && (top.len() < TOP_FILES || child.size > top[TOP_FILES - 1].size) {
                top.push(TopFile {
                    path: join(path, &child.name),
                    size: child.size,
                    allocated: child.allocated,
                    modified: date(child.modified),
                });
                if top.len() > TOP_FILES * 2 {
                    trim(top);
                }
            }
        }
        out.files = Some(files);
        out.folders = Some(folders);
        out.own_files = Some(own_files);
        out.own_bytes = Some(own_bytes);
        out
    }
    let root = root.trim_end_matches('\\');
    let mut top = Vec::new();
    let mut folder = walk(&tree.root, root, &mut top);
    folder.name = root.into();
    trim(&mut top);
    Archive { v: VERSION, root: folder, top }
}

/// A saved scan as a tree to browse: the files that were not kept by name are one
/// block in each folder.
pub fn expand(archive: &Archive, truncated: bool) -> Tree {
    fn build(folder: &Folder, path: &str, kept: &mut HashMap<String, Vec<&TopFile>>) -> Node {
        let mut node = Node {
            name: folder.name.clone(),
            size: folder.size,
            allocated: folder.allocated,
            modified: folder.modified.map(u64::cast_signed),
            counts: folder.files.map(|files| Box::new(Counts { files, folders: folder.folders.unwrap_or(0) })),
            ..Node::default()
        };
        if folder.children.is_empty() && folder.files.is_none() {
            return node;
        }
        let mut children: Vec<Node> = folder.children.iter().map(|c| build(c, &join(path, &c.name), kept)).collect();
        let (mut count, mut bytes) = (0, 0);
        for file in kept.remove(&path.to_lowercase()).unwrap_or_default() {
            count += 1;
            bytes += file.size;
            children.push(Node {
                name: file.path.rsplit('\\').next().unwrap_or_default().into(),
                kind: Kind::File,
                size: file.size,
                allocated: file.allocated,
                modified: file.modified.map(u64::cast_signed),
                ..Node::default()
            });
        }
        let left = folder.own_files.unwrap_or(0).saturating_sub(count);
        let left_bytes = folder.own_bytes.unwrap_or(0).saturating_sub(bytes);
        if left > 0 || left_bytes > 0 {
            node.folded = Some(Box::new(Folded { count: left.max(1), size: left_bytes, ..Folded::default() }));
        }
        sort_by_size(&mut children);
        node.children = Some(children);
        node
    }
    let mut kept: HashMap<String, Vec<&TopFile>> = HashMap::new();
    for file in &archive.top {
        let parent = file.path.rfind('\\').map_or("", |i| &file.path[..i]);
        kept.entry(parent.to_lowercase()).or_default().push(file);
    }
    let root = archive.root.name.trim_end_matches('\\');
    Tree { root: build(&archive.root, root, &mut kept), folded_exts: Vec::new(), truncated }
}
