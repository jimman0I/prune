//! Folding a folder's smaller files into one block (3.x `lib/foldFiles.js`).
//!
//! A drive can hold millions of files, and nobody reads the two-hundred-and-first
//! file of a folder. The largest stay as they are; the rest become one block that
//! says how many there were, how big, and what types, so no byte goes missing
//! from any total.
use std::collections::BTreeMap;

use super::{ExtRow, Folded, Node, sort_by_size};

/// Files kept by name in each folder.
pub const KEEP_FILES_PER_FOLDER: usize = 200;
/// One or two files are not folded: the block would cost as much as they do.
pub const MIN_FOLD: usize = 3;
/// A block of fewer files does not say its types.
pub const EXT_MIN_FOLD: u64 = 8;
/// How much a tree may cost before the smallest kept files are folded too.
pub const BYTE_BUDGET: u64 = 280_000_000;

const FOLDER_BYTES: u64 = 165;
const FILE_BYTES: u64 = 115;
const FOLD_BYTES: u64 = 90;
const FOLD_EXTS_BYTES: u64 = 90;

/// A file's type: its last extension with the dot, lower case; `None` for a name
/// without one, for one too long to be a type, and for a number (`.7`).
pub fn extension_of(name: &str) -> Option<String> {
    let dot = name.rfind('.')?;
    let ext = &name[dot + 1..];
    let ok = (1..=12).contains(&ext.len())
        && ext.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
        && ext.bytes().any(|b| b.is_ascii_alphabetic());
    ok.then(|| name[dot..].to_ascii_lowercase())
}

/// Bytes and files by type.
pub type ExtTotals = BTreeMap<String, (u64, u64)>;

pub(crate) fn ext_rows(totals: ExtTotals) -> Vec<ExtRow> {
    totals.into_iter().map(|(k, (bytes, count))| (k.into(), bytes, count)).collect()
}

/// The files of one folder being folded.
#[derive(Debug, Default)]
pub struct Aggregate {
    pub count: u64,
    pub size: u64,
    pub allocated: u64,
    exts: ExtTotals,
}

impl Aggregate {
    pub fn add(&mut self, name: &str, size: u64, allocated: u64) {
        self.count += 1;
        self.size += size;
        self.allocated += allocated;
        let row = self.exts.entry(extension_of(name).unwrap_or_default()).or_default();
        row.0 += size;
        row.1 += 1;
    }

    /// The block, its types added to the whole tree's.
    pub fn finish(self, tree: &mut ExtTotals) -> Folded {
        for (ext, (bytes, count)) in &self.exts {
            let row = tree.entry(ext.clone()).or_default();
            row.0 += bytes;
            row.1 += count;
        }
        Folded {
            count: self.count,
            size: self.size,
            allocated: (self.allocated > 0).then_some(self.allocated),
            exts: if self.count >= EXT_MIN_FOLD { ext_rows(self.exts) } else { Vec::new() },
        }
    }
}

/// How many of `n` files stay, given their sizes largest first: those above the
/// floor, at most `keep`, and all of them when too few would be folded.
pub fn kept_count(sizes: impl Iterator<Item = u64>, n: usize, floor: Option<u64>, keep: usize) -> usize {
    let kept = sizes.take(keep).take_while(|s| floor.is_none_or(|f| *s > f)).count();
    if n - kept < MIN_FOLD { n } else { kept }
}

/// Works out whether a tree fits its budget, and the size below which files have
/// to be folded as well if it does not.
#[derive(Debug, Default)]
pub struct FoldPlanner {
    keep: usize,
    folders: u64,
    /// Files in each folder that has any, and where its largest begin in `tops`.
    groups: Vec<(usize, usize)>,
    tops: Vec<u64>,
}

impl FoldPlanner {
    pub fn new(keep: usize) -> FoldPlanner {
        FoldPlanner { keep, ..FoldPlanner::default() }
    }

    /// `sizes` is reordered.
    pub fn add_folder(&mut self, sizes: &mut [u64]) {
        self.folders += 1;
        if sizes.is_empty() {
            return;
        }
        self.groups.push((sizes.len(), self.tops.len()));
        sizes.sort_unstable_by(|a, b| b.cmp(a));
        self.tops.extend_from_slice(&sizes[..sizes.len().min(self.keep)]);
    }

    pub fn cost(&self, floor: Option<u64>) -> u64 {
        let mut bytes = self.folders * FOLDER_BYTES;
        for (i, (n, from)) in self.groups.iter().enumerate() {
            let to = self.groups.get(i + 1).map_or(self.tops.len(), |g| g.1);
            let kept = kept_count(self.tops[*from..to].iter().copied(), *n, floor, self.keep);
            bytes += kept as u64 * FILE_BYTES;
            if kept < *n {
                bytes += FOLD_BYTES + if (n - kept) as u64 >= EXT_MIN_FOLD { FOLD_EXTS_BYTES } else { 0 };
            }
        }
        bytes
    }

    /// The smallest floor that fits `budget`; `None` when everything fits.
    pub fn floor_for(&self, budget: u64) -> Option<u64> {
        if self.cost(None) <= budget {
            return None;
        }
        // Half-powers of two up to 2^40, as 3.x steps them.
        let candidate = |i: usize| 2f64.powf(i as f64 / 2.0).floor() as u64;
        let (mut lo, mut hi) = (0, 80);
        while lo < hi {
            let mid = usize::midpoint(lo, hi);
            if self.cost(Some(candidate(mid))) <= budget { hi = mid } else { lo = mid + 1 }
        }
        Some(candidate(lo))
    }
}

/// Keeps the largest `keep` of a folder's files, largest first, and folds the rest.
/// Excluded ones are not files being counted, so the caller leaves them out.
pub fn fold_files(files: &mut Vec<Node>, keep: usize, totals: &mut ExtTotals) -> Option<Box<Folded>> {
    let kept = kept_count(files.iter().map(|f| f.size), files.len(), None, keep);
    if kept == files.len() {
        return None;
    }
    sort_by_size(files);
    let mut rest = Aggregate::default();
    for f in files.drain(kept..) {
        rest.add(&f.name, f.size, f.allocated.unwrap_or(0));
    }
    files.shrink_to_fit();
    Some(Box::new(rest.finish(totals)))
}
