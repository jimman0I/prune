//! What changed between two saved scans (3.x `lib/compareScans.js`,
//! `lib/growthSummary.js`).
use std::cmp::Reverse;
use std::collections::HashMap;

use super::archive::{Archive, Folder};
use super::paths::drive_root_letter;
use super::saved::Meta;

/// A folder is left out when one folder inside it accounts for this much of its
/// change: naming both would say the same thing twice.
const EXPLAINED_BY_CHILD: f64 = 0.9;
pub const LIMIT: usize = 25;

pub const GROWTH_ROWS: usize = 5;
pub const GROWTH_MIN_BYTES: u64 = 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub path: String,
    pub before: u64,
    pub after: u64,
    /// When something in it was last written, if that was looked up.
    pub changed: Option<u64>,
}

impl Change {
    pub fn delta(&self) -> i64 {
        self.after.cast_signed() - self.before.cast_signed()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Comparison {
    pub total_before: u64,
    pub total_after: u64,
    pub grew: Vec<Change>,
    pub shrank: Vec<Change>,
    pub added: Vec<Change>,
    pub removed: Vec<Change>,
}

impl Comparison {
    pub fn delta(&self) -> i64 {
        self.total_after.cast_signed() - self.total_before.cast_signed()
    }
}

struct Entry {
    path: String,
    size: u64,
    parent: Option<String>,
}

fn flatten(root: &Folder) -> HashMap<String, Entry> {
    let mut out = HashMap::new();
    let mut stack = vec![(root, root.name.to_string(), None)];
    while let Some((folder, path, parent)) = stack.pop() {
        let key = path.to_lowercase();
        for child in &folder.children {
            stack.push((child, format!(r"{path}\{}", child.name), Some(key.clone())));
        }
        out.insert(key, Entry { path, size: folder.size, parent });
    }
    out
}

pub fn compare(older: &Archive, newer: &Archive, limit: usize) -> Comparison {
    let (before, after) = (flatten(&older.root), flatten(&newer.root));
    let mut biggest_child: HashMap<&str, u64> = HashMap::new();
    let both = || after.iter().filter_map(|(key, now)| Some((key, before.get(key)?.size, now)));
    for (_, was, now) in both() {
        if let Some(parent) = &now.parent {
            let seen = biggest_child.entry(parent).or_default();
            *seen = (*seen).max(now.size.abs_diff(was));
        }
    }
    let mut out = Comparison { total_before: older.root.size, total_after: newer.root.size, ..Comparison::default() };
    for (key, was, now) in both().filter(|(_, was, now)| *was != now.size) {
        let explained = biggest_child.get(key.as_str()).copied().unwrap_or(0);
        if explained as f64 >= now.size.abs_diff(was) as f64 * EXPLAINED_BY_CHILD {
            continue;
        }
        let list = if now.size > was { &mut out.grew } else { &mut out.shrank };
        list.push(Change { path: now.path.clone(), before: was, after: now.size, changed: None });
    }
    // Of a new or vanished folder only the topmost: the rest is inside it.
    let only_in = |here: &HashMap<String, Entry>, there: &HashMap<String, Entry>, is_new: bool| -> Vec<Change> {
        here.iter()
            .filter(|(key, e)| !there.contains_key(*key) && e.parent.as_ref().is_none_or(|p| there.contains_key(p)))
            .map(|(_, e)| Change {
                path: e.path.clone(),
                before: if is_new { 0 } else { e.size },
                after: if is_new { e.size } else { 0 },
                changed: None,
            })
            .collect()
    };
    out.added = only_in(&after, &before, true);
    out.removed = only_in(&before, &after, false);
    for list in [&mut out.grew, &mut out.shrank, &mut out.added, &mut out.removed] {
        list.sort_by(|a, b| Reverse(a.delta().abs()).cmp(&Reverse(b.delta().abs())).then_with(|| a.path.cmp(&b.path)));
        list.truncate(limit);
    }
    out
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Growth {
    pub path: String,
    pub bytes: u64,
    pub is_new: bool,
    pub changed: Option<u64>,
}

/// Looks up when each folder that grew or is new was last written to, in the scan
/// that found it so. Two scans cannot say when it grew, only between which two
/// moments; this is the nearest there is. A date after the scan is a wrong one.
pub fn date_growth(comparison: &mut Comparison, newer: &Archive, scanned_at: u64) {
    for change in comparison.grew.iter_mut().chain(&mut comparison.added) {
        change.changed = last_written(newer, &change.path, scanned_at);
    }
}

fn last_written(scan: &Archive, path: &str, scanned_at: u64) -> Option<u64> {
    let inside = path.strip_prefix(&*scan.root.name)?;
    let mut folder = &scan.root;
    for name in inside.split('\\').filter(|n| !n.is_empty()) {
        folder = folder.children.iter().find(|c| *c.name == *name)?;
    }
    let mut last = None;
    let mut see = |date: Option<u64>| last = last.max(date.filter(|d| *d > 0 && *d <= scanned_at));
    let mut stack = vec![folder];
    while let Some(folder) = stack.pop() {
        see(folder.modified);
        stack.extend(&folder.children);
    }
    // A file written to in place leaves its folder's own date alone.
    let holds = |file: &str| file.strip_prefix(path).is_some_and(|rest| rest.starts_with('\\'));
    scan.top.iter().filter(|f| holds(&f.path)).for_each(|f| see(f.modified));
    last
}

/// The few folders that grew most. The drive itself is left out: that it grew is
/// the question, not the answer.
pub fn growth(comparison: &Comparison) -> Vec<Growth> {
    let row = |c: &Change, is_new| Growth {
        path: c.path.clone(),
        bytes: c.after.saturating_sub(c.before),
        is_new,
        changed: c.changed,
    };
    let mut rows: Vec<Growth> = comparison.grew.iter().map(|c| row(c, false)).collect();
    rows.extend(comparison.added.iter().map(|c| row(c, true)));
    rows.retain(|r| r.bytes >= GROWTH_MIN_BYTES && drive_root_letter(&r.path).is_none());
    rows.sort_by_key(|r| Reverse(r.bytes));
    rows.truncate(GROWTH_ROWS);
    rows
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Caveat {
    Partial,
    DifferentSize,
    DifferentMethod,
}

/// Why two scans might not compare cleanly.
pub fn caveats(older: &Meta, newer: &Meta) -> Vec<Caveat> {
    let mut out = Vec::new();
    if older.truncated || newer.truncated {
        out.push(Caveat::Partial);
    }
    if older.capacity_bytes.zip(newer.capacity_bytes).is_some_and(|(a, b)| a != b) {
        out.push(Caveat::DifferentSize);
    }
    if older.source != newer.source {
        out.push(Caveat::DifferentMethod);
    }
    out
}
