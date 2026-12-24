//! Everything the Disk Map shows of a scan, worked out from the tree (3.x
//! `folderTable.js`, `sortFolderRows.js`, `largestFiles.js`, `sortFiles.js`,
//! `extensionBreakdown.js`, `limitCells.js`, `unscannedRemainder.js`,
//! `freeSpaceBlock.js`).
use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;

use super::fold::{ExtTotals, extension_of};
use super::paths::join;
use super::search::Filter;
use super::{Counts, ExtRow, Kind, Mark, Node, Tree};
use crate::programs::collate::{self, Mode};

/// More blocks than this are specks nobody can click; the rest become one.
pub const MAX_CELLS: usize = 120;
/// Files listed in the Files view.
pub const MAX_FILES: usize = 60;

/// What a row or a block stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum What {
    Folder,
    File,
    /// This many files too small to list by themselves.
    SmallerFiles(u64),
    /// This many entries of the folder, drawn as one block.
    SmallerItems(usize),
    /// In use on the drive, but never reached by the scan.
    NotScanned,
    FreeSpace,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    /// Empty for what has no name of its own; the screen words it.
    pub name: String,
    pub what: What,
    pub mark: Mark,
    pub size: u64,
    /// `None`: not measured, which is not zero.
    pub allocated: Option<u64>,
    pub modified: Option<i64>,
    /// `None`: not known.
    pub counts: Option<Counts>,
    /// Of everything in the folder, 0 to 100.
    pub percent: f64,
}

impl Row {
    fn made(what: What, size: u64) -> Row {
        Row {
            name: String::new(),
            what,
            mark: Mark::None,
            size,
            allocated: None,
            modified: None,
            counts: None,
            percent: 0.0,
        }
    }

    /// A real file or folder: one that can be opened, copied or moved.
    pub fn is_entry(&self) -> bool {
        matches!(self.what, What::Folder | What::File)
    }

    pub fn items(&self) -> Option<u64> {
        self.counts.map(|c| c.files + c.folders)
    }
}

/// What a folder holds, one row each, largest first. `not_scanned` is what a
/// stopped scan of a drive did not reach ([`remainder`]).
pub fn rows(node: &Node, not_scanned: Option<u64>) -> Vec<Row> {
    let mut rows: Vec<Row> = node
        .children
        .iter()
        .flatten()
        .map(|child| Row {
            name: child.name.to_string(),
            what: if child.is_folder() { What::Folder } else { What::File },
            mark: child.mark,
            size: child.size,
            // A file with none lives inside its own record: that is zero, as long
            // as this scan measured at all.
            allocated: child.allocated.or((node.allocated.is_some() && !child.is_folder()).then_some(0)),
            modified: child.modified,
            counts: count(child),
            percent: 0.0,
        })
        .collect();
    if let Some(folded) = &node.folded {
        let at = rows.iter().position(|r| r.size < folded.size).unwrap_or(rows.len());
        let mut row = Row::made(What::SmallerFiles(folded.count), folded.size);
        row.allocated = folded.allocated;
        row.counts = Some(Counts { files: folded.count, folders: 0 });
        rows.insert(at, row);
    }
    if let Some(bytes) = not_scanned {
        rows.push(Row { mark: Mark::Unscanned, ..Row::made(What::NotScanned, bytes) });
    }
    let total: u64 = rows.iter().map(|r| r.size).sum();
    if total > 0 {
        rows.iter_mut().for_each(|r| r.percent = r.size as f64 / total as f64 * 100.0);
    }
    rows
}

/// How much is inside; `None` when nobody looked.
fn count(node: &Node) -> Option<Counts> {
    if matches!(node.mark, Mark::Unscanned | Mark::Unreadable) {
        return None;
    }
    if !node.is_folder() {
        return Some(Counts { files: 1, folders: 0 });
    }
    if let Some(counts) = &node.counts {
        return Some(**counts);
    }
    node.children.as_ref()?;
    let mut total = Counts::default();
    let mut stack = vec![node];
    while let Some(folder) = stack.pop() {
        total.files += folder.folded.as_ref().map_or(0, |f| f.count);
        for child in folder.children.iter().flatten().filter(|c| c.mark != Mark::Unscanned) {
            if child.is_folder() {
                total.folders += 1;
                stack.push(child);
            } else {
                total.files += 1;
            }
        }
    }
    Some(total)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Column {
    Name,
    Percent,
    Size,
    Allocated,
    Items,
    Files,
    Folders,
    Modified,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sort {
    pub column: Column,
    pub ascending: bool,
}

impl Default for Sort {
    fn default() -> Sort {
        Sort { column: Column::Size, ascending: false }
    }
}

impl Sort {
    /// What pressing a heading does: names start at A, figures at the largest.
    pub fn pressed(self, column: Column) -> Sort {
        if self.column == column {
            Sort { ascending: !self.ascending, ..self }
        } else {
            Sort { column, ascending: column == Column::Name }
        }
    }

    /// Unknown figures sink to the bottom whichever way the list runs.
    fn order<T: PartialOrd>(self, a: Option<T>, b: Option<T>) -> Ordering {
        match (a, b) {
            (Some(a), Some(b)) => {
                let by = a.partial_cmp(&b).unwrap_or(Ordering::Equal);
                if self.ascending { by } else { by.reverse() }
            }
            (a, b) => b.is_some().cmp(&a.is_some()),
        }
    }
}

pub fn sort_rows(rows: &mut [Row], sort: Sort) {
    rows.sort_by(|a, b| {
        let names = || collate::compare(&a.name, &b.name, Mode::Numeric);
        let by = match sort.column {
            Column::Name => return if sort.ascending { names() } else { names().reverse() },
            // Shares of one folder are in the same order as the sizes.
            Column::Percent | Column::Size => sort.order(Some(a.size), Some(b.size)),
            Column::Allocated => sort.order(a.allocated, b.allocated),
            Column::Items => sort.order(a.items(), b.items()),
            Column::Files => sort.order(a.counts.map(|c| c.files), b.counts.map(|c| c.files)),
            Column::Folders => sort.order(a.counts.map(|c| c.folders), b.counts.map(|c| c.folders)),
            Column::Modified => sort.order(a.modified, b.modified),
        };
        by.then_with(names)
    });
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileRow {
    pub name: String,
    pub path: String,
    pub size: u64,
    pub allocated: Option<u64>,
    pub modified: Option<i64>,
}

/// The largest files anywhere under `node`, which is at `path`.
pub fn largest_files(node: &Node, path: &str, filter: &Filter, limit: usize) -> Vec<FileRow> {
    struct Search<'a> {
        filter: &'a Filter,
        limit: usize,
        /// The smallest of the best so far on top.
        best: BinaryHeap<Reverse<(u64, usize)>>,
        found: Vec<Option<FileRow>>,
    }
    impl Search<'_> {
        fn look(&mut self, node: &Node, path: &str) {
            for child in node.children.iter().flatten() {
                if child.is_folder() {
                    self.look(child, &join(path, &child.name));
                    continue;
                }
                let full = self.best.len() >= self.limit;
                if child.size == 0 || (full && self.best.peek().is_some_and(|m| child.size <= m.0.0)) {
                    continue;
                }
                let at = join(path, &child.name);
                if !self.filter.matches(&child.name, &at) {
                    continue;
                }
                if full && let Some(Reverse((_, i))) = self.best.pop() {
                    self.found[i] = None;
                }
                self.best.push(Reverse((child.size, self.found.len())));
                self.found.push(Some(FileRow {
                    name: child.name.to_string(),
                    path: at,
                    size: child.size,
                    allocated: child.allocated,
                    modified: child.modified,
                }));
            }
        }
    }
    if limit == 0 {
        return Vec::new();
    }
    let mut search = Search { filter, limit, best: BinaryHeap::new(), found: Vec::new() };
    search.look(node, path);
    let mut files: Vec<FileRow> = search.found.into_iter().flatten().collect();
    files.sort_by_key(|f| Reverse(f.size));
    files
}

pub fn sort_files(files: &mut [FileRow], sort: Sort) {
    files.sort_by(|a, b| {
        let names = || collate::compare(&a.name, &b.name, Mode::Numeric);
        let by = match sort.column {
            Column::Name => return if sort.ascending { names() } else { names().reverse() },
            Column::Modified => sort.order(a.modified, b.modified),
            Column::Allocated => sort.order(a.allocated, b.allocated),
            _ => sort.order(Some(a.size), Some(b.size)),
        };
        by.then_with(names)
    });
}

#[derive(Debug, Clone, PartialEq)]
pub struct TypeRow {
    /// `.dll`; empty for files without a type.
    pub extension: String,
    pub bytes: u64,
    pub files: u64,
    pub percent: f64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Breakdown {
    pub rows: Vec<TypeRow>,
    pub bytes: u64,
    pub files: u64,
    /// In folders the scan did not list, so their types are not known.
    pub unopened_bytes: u64,
}

/// What kinds of files the space goes to. `whole` is the tree's own list of
/// folded types, when `node` is its root: that one is exact.
pub fn breakdown(node: &Node, whole: Option<&[ExtRow]>) -> Breakdown {
    fn add(totals: &mut ExtTotals, rows: &[ExtRow]) {
        for (ext, bytes, count) in rows {
            let row = totals.entry(ext.to_string()).or_default();
            row.0 += bytes;
            row.1 += count;
        }
    }
    let whole = whole.filter(|rows| !rows.is_empty());
    let mut totals = ExtTotals::new();
    add(&mut totals, whole.unwrap_or_default());
    let mut stack = vec![node];
    while let Some(folder) = stack.pop() {
        if whole.is_none()
            && let Some(folded) = &folder.folded
        {
            add(&mut totals, &folded.exts);
        }
        for child in folder.children.iter().flatten().filter(|c| c.mark != Mark::Unscanned) {
            if child.is_folder() {
                stack.push(child);
            } else {
                let row = totals.entry(extension_of(&child.name).unwrap_or_default()).or_default();
                row.0 += child.size;
                row.1 += 1;
            }
        }
    }
    let bytes = totals.values().map(|t| t.0).sum();
    let files = totals.values().map(|t| t.1).sum();
    let mut rows: Vec<TypeRow> = totals
        .into_iter()
        .map(|(extension, (b, files))| TypeRow {
            extension,
            bytes: b,
            files,
            percent: if bytes > 0 { b as f64 / bytes as f64 * 100.0 } else { 0.0 },
        })
        .collect();
    rows.sort_by_key(|r| Reverse((r.bytes, r.files)));
    Breakdown { rows, bytes, files, unopened_bytes: node.size.saturating_sub(bytes) }
}

/// The blocks to draw: the largest, and the others as one. `free` is the drive's
/// free space when the map shows it.
pub fn cells(rows: &[Row], free: Option<u64>) -> Vec<Row> {
    let mut cells: Vec<Row> = rows.iter().filter(|r| r.size > 0).cloned().collect();
    cells.extend(free.filter(|b| *b > 0).map(|b| Row { mark: Mark::Unscanned, ..Row::made(What::FreeSpace, b) }));
    cells.sort_by_key(|c| Reverse(c.size));
    if cells.len() > MAX_CELLS + 1 {
        let rest = cells.split_off(MAX_CELLS);
        cells.push(Row::made(What::SmallerItems(rest.len()), rest.iter().map(|c| c.size).sum()));
    }
    cells
}

/// How much of a drive a stopped scan never reached, when that is more than the
/// small gap every scan has. `used` is what Windows says is in use.
pub fn remainder(tree: &Tree, used: Option<u64>) -> Option<u64> {
    let used = used.filter(|u| *u > 0 && tree.truncated)?;
    let left = used.checked_sub(tree.root.size)?;
    (left as f64 > used as f64 * 0.02).then_some(left)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coverage {
    pub used: u64,
    pub measured: u64,
    pub percent: u64,
}

pub fn coverage(tree: &Tree, used: Option<u64>) -> Option<Coverage> {
    let left = remainder(tree, used)?;
    let used = used?;
    let measured = used - left;
    let percent = if measured == 0 { 0 } else { (measured as f64 / used as f64 * 100.0).round().max(1.0) as u64 };
    Some(Coverage { used, measured, percent })
}

/// Whether anything in a folder has a size on disk to show a column for.
pub fn measures_allocation(node: &Node) -> bool {
    node.allocated.is_some() || node.children.iter().flatten().any(|c| c.allocated.is_some() && c.kind == Kind::Folder)
}
