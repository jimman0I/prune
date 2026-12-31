//! The Disk Map's engine: what is using the space on a drive, and where.
//!
//! Two ways to look (3.x `lib/ntfs/` and `services/diskScan.js`): the fast scan
//! reads the drive's own file table ([`ntfs`], administrator only), the folder
//! walk opens every folder ([`walk`], no permission needed). Both give the same
//! [`Tree`], and everything the screen shows is worked out from that.
use serde::{Deserialize, Deserializer, Serialize};

pub mod archive;
pub mod biggest;
pub mod colors;
pub mod compare;
pub mod duplicates;
pub mod edit;
pub mod exclude;
pub mod export;
pub mod fast;
pub mod fold;
pub mod live;
pub mod memory;
pub mod ntfs;
pub mod paths;
pub mod saved;
pub mod search;
pub mod treemap;
pub mod view;
pub mod walk;

/// How many levels of folders a scan keeps. A folder below that still counts in
/// full towards every total above it; only its own list is left out, and opening
/// it scans it afresh.
pub const DEFAULT_MAX_DEPTH: usize = 12;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Kind {
    #[default]
    #[serde(rename = "d")]
    Folder,
    #[serde(rename = "f")]
    File,
}

/// Why an entry's size is not the whole story. Size 0 with one of these does not
/// mean empty: the screen has to be able to say "we did not look".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Mark {
    #[default]
    #[serde(rename = "n")]
    None,
    /// Left out by the person's own exclusions.
    #[serde(rename = "x")]
    Excluded,
    /// There, but Windows does not let us list it.
    #[serde(rename = "u")]
    Unreadable,
    /// The scan was stopped before it got here.
    #[serde(rename = "s")]
    Unscanned,
    /// Another name of a file already counted elsewhere.
    #[serde(rename = "h")]
    HardLink,
}

impl Mark {
    fn is_none(&self) -> bool {
        *self == Mark::None
    }
}

/// One file type's share of a folded block: extension (with its dot, empty for
/// none), bytes, files.
pub type ExtRow = (Box<str>, u64, u64);

/// A folder's smaller files as one block (see [`fold`]).
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Folded {
    #[serde(rename = "n")]
    pub count: u64,
    #[serde(rename = "s")]
    pub size: u64,
    #[serde(rename = "a", default, skip_serializing_if = "Option::is_none")]
    pub allocated: Option<u64>,
    /// What types they were; only on blocks big enough for it to be worth it.
    #[serde(rename = "e", default, skip_serializing_if = "Vec::is_empty", deserialize_with = "snug")]
    pub exts: Vec<ExtRow>,
}

/// How many files and folders are inside, for a folder whose list was not kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Counts {
    pub files: u64,
    pub folders: u64,
}

/// Reads a list without the room for more that reading leaves behind: most
/// folders hold a few things, and what was kept spare for them took as much
/// memory again as the scan.
pub(crate) fn snug<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Vec<T>, D::Error> {
    let mut list = Vec::deserialize(d)?;
    list.shrink_to_fit();
    Ok(list)
}

fn snug_or_none<'de, D: Deserializer<'de>>(d: D) -> Result<Option<Vec<Node>>, D::Error> {
    let mut list: Option<Vec<Node>> = Option::deserialize(d)?;
    list.iter_mut().for_each(Vec::shrink_to_fit);
    Ok(list)
}

/// A file or a folder. Names only: where it is follows from its place in the tree.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Node {
    #[serde(rename = "n")]
    pub name: Box<str>,
    #[serde(rename = "k", default)]
    pub kind: Kind,
    /// Bytes of data: a file's length, or everything inside a folder.
    #[serde(rename = "s")]
    pub size: u64,
    /// Bytes it takes on the disk: whole clusters, holes of sparse files left
    /// out. `None` when it was not measured, or for a file small enough to live
    /// inside its own record.
    #[serde(rename = "a", default, skip_serializing_if = "Option::is_none")]
    pub allocated: Option<u64>,
    /// Last written, milliseconds since 1970.
    #[serde(rename = "m", default, skip_serializing_if = "Option::is_none")]
    pub modified: Option<i64>,
    #[serde(rename = "x", default, skip_serializing_if = "Mark::is_none")]
    pub mark: Mark,
    /// How many names the file has, when more than one.
    #[serde(rename = "l", default, skip_serializing_if = "Option::is_none")]
    pub links: Option<u16>,
    /// What is inside, largest first. `None` for a file, and for a folder past
    /// the depth the scan keeps.
    #[serde(rename = "c", default, skip_serializing_if = "Option::is_none", deserialize_with = "snug_or_none")]
    pub children: Option<Vec<Node>>,
    #[serde(rename = "g", default, skip_serializing_if = "Option::is_none")]
    pub folded: Option<Box<Folded>>,
    /// From a saved scan: counts taken when it was made.
    #[serde(rename = "t", default, skip_serializing_if = "Option::is_none")]
    pub counts: Option<Box<Counts>>,
}

impl Node {
    pub fn file(name: impl Into<Box<str>>, size: u64) -> Node {
        Node { name: name.into(), kind: Kind::File, size, ..Node::default() }
    }

    pub fn folder(name: impl Into<Box<str>>, children: Vec<Node>) -> Node {
        let size = children.iter().map(|c| c.size).sum();
        Node { name: name.into(), size, children: Some(children), ..Node::default() }
    }

    pub fn is_folder(&self) -> bool {
        self.kind == Kind::Folder
    }

    /// Whether its size was measured at all.
    pub fn scanned(&self) -> bool {
        self.mark != Mark::Unscanned
    }

    pub fn child(&self, name: &str) -> Option<&Node> {
        self.children.as_ref()?.iter().find(|c| &*c.name == name)
    }
}

/// A finished (or stopped) scan.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Tree {
    pub root: Node,
    /// What every folded block in the tree held, by type, so a drive's totals per
    /// type stay exact.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub folded_exts: Vec<ExtRow>,
    /// Stopped before the end: totals are a lower bound.
    #[serde(default)]
    pub truncated: bool,
}

/// Largest first; equal sizes keep the order they came in.
pub(crate) fn sort_by_size(children: &mut [Node]) {
    children.sort_by_key(|c| std::cmp::Reverse(c.size));
}
