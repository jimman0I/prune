//! From a flat list of records to a tree (3.x `lib/ntfs/buildTree.js`).
//!
//! Every record names its parent, so the tree is there to be read off. Three
//! things keep the totals honest: a record whose folder is gone is still counted
//! (in a bucket of its own), nothing is counted twice, and folders below the depth
//! limit count in full although their own lists are left out.
//!
//! No step follows a chain of folders by recursion except the drawing of the kept
//! levels: a damaged table can claim any depth it likes.
use serde::{Deserialize, Serialize};

use super::super::exclude::Exclusions;
use super::super::fold::{Aggregate, BYTE_BUDGET, ExtTotals, FoldPlanner, KEEP_FILES_PER_FOLDER, ext_rows, kept_count};
use super::super::{DEFAULT_MAX_DEPTH, Kind, Mark, Node, Tree, sort_by_size};

/// The drive's root folder is always record 5.
pub const ROOT_RECORD: usize = 5;

/// Where records whose folder is missing go.
pub const ORPHAN_BUCKET: &str = "Unknown (orphaned entries)";

/// What the tree needs of a record.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Slot {
    pub name: Box<str>,
    pub parent: u64,
    pub size: u64,
    pub allocated: u64,
    pub modified: Option<i64>,
    pub links: Option<u16>,
    pub is_dir: bool,
}

pub struct Options<'a> {
    pub name: &'a str,
    pub max_depth: usize,
    pub exclusions: &'a Exclusions,
    pub keep_files: usize,
    pub byte_budget: u64,
}

impl<'a> Options<'a> {
    pub fn new(name: &'a str, exclusions: &'a Exclusions) -> Options<'a> {
        Options {
            name,
            max_depth: DEFAULT_MAX_DEPTH,
            exclusions,
            keep_files: KEEP_FILES_PER_FOLDER,
            byte_budget: BYTE_BUDGET,
        }
    }
}

/// What the tree does not list one by one, so the figures can be explained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Report {
    pub excluded_items: u64,
    pub excluded_bytes: u64,
    pub excluded_allocated: u64,
    pub folded_files: u64,
    pub folded_bytes: u64,
    /// Files at or below this size were folded to keep the tree in bounds.
    pub size_floor: Option<u64>,
}

struct Builder<'a> {
    slots: &'a [Option<Slot>],
    /// `kids[starts[r]..starts[r + 1]]` are the records in folder `r`.
    starts: Vec<u32>,
    kids: Vec<u32>,
    excluded: Vec<bool>,
    /// Size and allocation of everything in and under a record.
    totals: Vec<(u64, u64)>,
    keep: usize,
    floor: Option<u64>,
    exts: ExtTotals,
    report: Report,
}

pub fn build_tree(slots: &[Option<Slot>], options: &Options) -> (Tree, Report) {
    let (starts, kids) = children_of(slots);
    let mut planner = FoldPlanner::new(options.keep_files);
    let mut sizes = Vec::new();
    for w in starts.windows(2).filter(|w| w[0] < w[1]) {
        sizes.clear();
        let files = kids[w[0] as usize..w[1] as usize].iter().filter_map(|k| slots[*k as usize].as_ref());
        sizes.extend(files.filter(|s| !s.is_dir).map(|s| s.size));
        planner.add_folder(&mut sizes);
    }
    let floor = planner.floor_for(options.byte_budget);
    drop(planner);
    let mut b = Builder {
        slots,
        starts,
        kids,
        excluded: vec![false; slots.len()],
        totals: vec![(0, 0); slots.len()],
        keep: options.keep_files,
        floor,
        exts: ExtTotals::new(),
        report: Report { size_floor: floor, ..Report::default() },
    };
    let reached = b.walk(options);

    let root = slots.get(ROOT_RECORD).and_then(Option::as_ref);
    let mut node = match root {
        Some(_) => b.folder(ROOT_RECORD, options.max_depth),
        None => Node { allocated: Some(0), children: Some(Vec::new()), ..Node::default() },
    };
    node.name = options.name.into();
    if let Some(bucket) = b.orphans(&reached) {
        node.size += bucket.size;
        node.allocated = Some(node.allocated.unwrap_or(0) + bucket.allocated.unwrap_or(0));
        let children = node.children.get_or_insert_default();
        children.push(bucket);
        sort_by_size(children);
    }
    (Tree { root: node, folded_exts: ext_rows(b.exts), truncated: false }, b.report)
}

/// The records in each folder, in record order, as one flat list.
fn children_of(slots: &[Option<Slot>]) -> (Vec<u32>, Vec<u32>) {
    let parent = |i: usize| -> Option<usize> {
        if i == ROOT_RECORD {
            return None; // the root is its own parent
        }
        let p = usize::try_from(slots[i].as_ref()?.parent).ok()?;
        slots.get(p)?.as_ref().map(|_| p)
    };
    let mut starts = vec![0u32; slots.len() + 1];
    for p in (0..slots.len()).filter_map(parent) {
        starts[p + 1] += 1;
    }
    for i in 0..slots.len() {
        starts[i + 1] += starts[i];
    }
    let mut next = starts.clone();
    let mut kids = vec![0u32; starts[slots.len()] as usize];
    for (i, p) in (0..slots.len()).filter_map(|i| Some((i, parent(i)?))) {
        kids[next[p] as usize] = i as u32;
        next[p] += 1;
    }
    (starts, kids)
}

impl Builder<'_> {
    fn kids(&self, record: usize) -> std::ops::Range<usize> {
        self.starts[record] as usize..self.starts[record + 1] as usize
    }

    /// Goes through every folder that hangs from the root, marks what is excluded
    /// and adds sizes up from the bottom. Says which records it came across.
    fn walk(&mut self, options: &Options) -> Vec<bool> {
        let slots = self.slots;
        let mut reached = vec![false; slots.len()];
        if slots.get(ROOT_RECORD).and_then(Option::as_ref).is_none() {
            return reached;
        }
        reached[ROOT_RECORD] = true;
        let watch = !options.exclusions.is_empty();
        let mut order = vec![ROOT_RECORD];
        // Paths are only worth building when there is something to match.
        let mut paths = vec![if watch { options.name.to_owned() } else { String::new() }];
        let mut at = 0;
        while at < order.len() {
            let folder = order[at];
            for k in self.kids(folder) {
                let kid = self.kids[k] as usize;
                let Some(slot) = &slots[kid] else { continue };
                if reached[kid] {
                    continue;
                }
                reached[kid] = true;
                let path = if watch { format!(r"{}\{}", paths[at], slot.name) } else { String::new() };
                if watch && options.exclusions.matches(&path) {
                    self.excluded[kid] = true;
                    self.leave_out(kid, &mut reached);
                } else if slot.is_dir {
                    order.push(kid);
                    paths.push(path);
                }
            }
            at += 1;
        }
        // A folder comes after its parent in `order`, so backwards is bottom up.
        for &folder in order.iter().rev() {
            let mut total = (0, slots[folder].as_ref().map_or(0, |s| s.allocated));
            for k in self.kids(folder) {
                let kid = self.kids[k] as usize;
                let Some(slot) = slots[kid].as_ref().filter(|_| !self.excluded[kid]) else { continue };
                let (size, allocated) = if slot.is_dir { self.totals[kid] } else { (slot.size, slot.allocated) };
                total = (total.0 + size, total.1 + allocated);
            }
            self.totals[folder] = total;
        }
        reached
    }

    /// Counts an excluded record and everything under it as left out, so none of
    /// it turns up again among the orphans.
    fn leave_out(&mut self, record: usize, reached: &mut [bool]) {
        let mut stack = vec![record];
        while let Some(current) = stack.pop() {
            let Some(slot) = &self.slots[current] else { continue };
            self.report.excluded_items += 1;
            self.report.excluded_bytes += if slot.is_dir { 0 } else { slot.size };
            self.report.excluded_allocated += slot.allocated;
            for k in self.kids(current) {
                let kid = self.kids[k] as usize;
                if !reached[kid] {
                    reached[kid] = true;
                    stack.push(kid);
                }
            }
        }
    }

    /// `depth` levels of lists from here down.
    fn folder(&mut self, record: usize, depth: usize) -> Node {
        let slots = self.slots;
        let Some(slot) = &slots[record] else { return Node::default() };
        let (size, allocated) = self.totals[record];
        let mut node = Node {
            name: slot.name.clone(),
            size,
            allocated: Some(allocated),
            modified: slot.modified,
            ..Node::default()
        };
        if depth == 0 {
            return node;
        }
        let (mut children, mut files) = (Vec::new(), Vec::new());
        for k in self.kids(record) {
            let kid = self.kids[k] as usize;
            let Some(s) = &slots[kid] else { continue };
            if self.excluded[kid] {
                children.push(Node {
                    name: s.name.clone(),
                    kind: if s.is_dir { Kind::Folder } else { Kind::File },
                    mark: Mark::Excluded,
                    allocated: s.is_dir.then_some(0),
                    children: s.is_dir.then(Vec::new),
                    ..Node::default()
                });
            } else if s.is_dir {
                children.push(self.folder(kid, depth - 1));
            } else {
                files.push(s);
            }
        }
        node.folded = self.add_files(files, &mut children);
        sort_by_size(&mut children);
        node.children = Some(children);
        node
    }

    /// Puts a folder's largest files in its list and folds the rest.
    fn add_files(&mut self, mut files: Vec<&Slot>, into: &mut Vec<Node>) -> Option<Box<super::super::Folded>> {
        files.sort_by_key(|f| std::cmp::Reverse(f.size));
        let kept = kept_count(files.iter().map(|f| f.size), files.len(), self.floor, self.keep);
        into.reserve_exact(kept);
        into.extend(files[..kept].iter().map(|f| Node {
            name: f.name.clone(),
            kind: Kind::File,
            size: f.size,
            allocated: (f.allocated > 0).then_some(f.allocated),
            modified: f.modified,
            links: f.links,
            ..Node::default()
        }));
        if kept == files.len() {
            return None;
        }
        let mut rest = Aggregate::default();
        for f in &files[kept..] {
            rest.add(&f.name, f.size, f.allocated);
        }
        self.report.folded_files += rest.count;
        self.report.folded_bytes += rest.size;
        Some(Box::new(rest.finish(&mut self.exts)))
    }

    /// Everything the walk never came across: its folder is gone, or its folders
    /// go round in a circle.
    fn orphans(&mut self, reached: &[bool]) -> Option<Node> {
        let slots = self.slots;
        let (mut children, mut files) = (Vec::new(), Vec::new());
        for (i, slot) in slots.iter().enumerate() {
            let Some(slot) = slot.as_ref().filter(|_| i != ROOT_RECORD && !reached[i]) else { continue };
            if slot.is_dir {
                children.push(Node {
                    name: slot.name.clone(),
                    allocated: Some(slot.allocated),
                    modified: slot.modified,
                    ..Node::default()
                });
            } else {
                files.push(slot);
            }
        }
        if children.is_empty() && files.is_empty() {
            return None;
        }
        let size = files.iter().map(|f| f.size).sum();
        let allocated =
            files.iter().map(|f| f.allocated).sum::<u64>() + children.iter().filter_map(|c| c.allocated).sum::<u64>();
        let folded = self.add_files(files, &mut children);
        sort_by_size(&mut children);
        Some(Node {
            name: ORPHAN_BUCKET.into(),
            size,
            allocated: Some(allocated),
            children: Some(children),
            folded,
            ..Node::default()
        })
    }
}
