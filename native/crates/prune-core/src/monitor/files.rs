//! The file half of a before/after picture (3.x `installSnapshot.js`): a
//! depth-limited listing of the folders an installer writes to, and what is
//! new in them afterwards.
//!
//! Both halves are BOUNDED, in time and in entries, and say when a budget ran
//! out: a monitor that quietly walked a million files, or held them all in
//! memory, would be worse than none. The "before" half is one short string per
//! path; the "after" half is compared as it is walked and never stored.
//!
//! What a diff of a live machine includes is not only the installer's work (a
//! browser keeps writing its cache while the installer runs), so additions are
//! kept only where a program puts its own things (new folders and files near
//! the top of each root, not deep inside someone else's tree), folders that
//! churn by themselves are never entered, and a new folder is reported once,
//! as the folder, not as its thousand files.
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::programs::protection::Env;
use crate::programs::walk::measure_directory;

/// A new item deeper than this is not reported on its own.
pub const MAX_NEW_DEPTH: usize = 3;

/// Folders that change on their own while an installer runs, and that no
/// program's leftovers live in. Matched by exact name, below a root.
const CHURN: [&str; 19] = [
    "temp",
    "tmp",
    "microsoft",
    "packages",
    "crashdumps",
    "d3dscache",
    "cache",
    "caches",
    "code cache",
    "gpucache",
    "inetcache",
    "history",
    "windowsapps",
    "windows nt",
    "$recycle.bin",
    "system volume information",
    "installer",
    "package cache",
    "logs",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Root {
    pub path: PathBuf,
    pub depth: usize,
    pub shortcuts: bool,
}

/// Where installers write (3.x `monitorFileRoots`).
pub fn monitor_file_roots(env: &Env) -> Vec<Root> {
    let mut roots: Vec<Root> = Vec::new();
    let mut add = |base: &Option<String>, parts: &[&str], shortcuts: bool| {
        let Some(base) = base.as_deref().filter(|b| !b.is_empty()) else { return };
        let mut path = PathBuf::from(base);
        path.extend(parts);
        roots.push(Root { path, depth: 4, shortcuts });
    };
    add(&env.program_files, &[], false);
    add(&env.program_files_x86, &[], false);
    add(&env.program_data, &[], false);
    add(&env.local_app_data, &[], false);
    add(&env.app_data, &[], false);
    add(&env.app_data, &["Microsoft", "Windows", "Start Menu"], true);
    add(&env.program_data, &["Microsoft", "Windows", "Start Menu"], true);
    let mut seen = std::collections::HashSet::new();
    roots.retain(|r| seen.insert(r.path.to_string_lossy().to_lowercase()));
    roots
}

#[derive(Debug, Clone, Copy)]
pub struct Limits {
    pub max_entries: usize,
    pub budget: Duration,
    pub max_added: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Limits { max_entries: 400_000, budget: Duration::from_secs(90), max_added: 5000 }
    }
}

struct Item {
    path: PathBuf,
    is_directory: bool,
    depth: usize,
    size_bytes: u64,
    mtime_ms: i128,
}

/// One walk over the roots, handing each thing found to `visit`. Breadth-first
/// per root, never entering a link or a churning folder. A directory `visit`
/// answers `true` for (a new folder, reported whole) is not entered either.
/// Returns `(visited, truncated)`.
fn walk(roots: &[Root], limits: &Limits, mut visit: impl FnMut(&Item) -> bool) -> (usize, bool) {
    let started = Instant::now();
    let mut visited = 0usize;
    for root in roots {
        let mut level: Vec<(PathBuf, usize)> = vec![(root.path.clone(), 0)];
        while !level.is_empty() {
            let mut next = Vec::new();
            for (path, depth) in level {
                if visited >= limits.max_entries || started.elapsed() > limits.budget {
                    return (visited, true);
                }
                let Ok(entries) = std::fs::read_dir(&path) else { continue };
                for entry in entries.flatten() {
                    let Ok(kind) = entry.file_type() else { continue };
                    if kind.is_symlink() {
                        continue;
                    }
                    let is_directory = kind.is_dir();
                    if !is_directory && !kind.is_file() {
                        continue;
                    }
                    let name = entry.file_name().to_string_lossy().to_lowercase();
                    if is_directory && CHURN.contains(&name.as_str()) {
                        continue;
                    }
                    // Prune's settings and Quarantine, which it writes while it watches.
                    if is_directory && depth == 0 && name == "prune" {
                        continue;
                    }
                    let (size_bytes, mtime_ms) = if is_directory {
                        (0, 0)
                    } else {
                        let Ok(meta) = entry.metadata() else { continue };
                        let mtime = meta
                            .modified()
                            .ok()
                            .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                            .map_or(0, |d| d.as_millis() as i128);
                        (meta.len(), mtime)
                    };
                    let item = Item { path: entry.path(), is_directory, depth: depth + 1, size_bytes, mtime_ms };
                    visited += 1;
                    let skip_children = visit(&item);
                    if is_directory && !skip_children && item.depth < root.depth {
                        next.push((item.path, item.depth));
                    }
                }
            }
            level = next;
        }
    }
    (visited, false)
}

fn signature(item: &Item) -> String {
    if item.is_directory { "d".into() } else { format!("{}|{}", item.size_bytes, item.mtime_ms) }
}

/// The "before" listing: path (lower-cased) to a short signature.
#[derive(Debug, Clone, Default)]
pub struct FileSnapshot {
    pub map: HashMap<String, String>,
    pub truncated: bool,
    pub visited: usize,
}

pub fn capture_files(roots: &[Root], limits: &Limits) -> FileSnapshot {
    let mut map = HashMap::new();
    let (visited, truncated) = walk(roots, limits, |item| {
        map.insert(item.path.to_string_lossy().to_lowercase(), signature(item));
        false
    });
    FileSnapshot { map, truncated, visited }
}

/// A new file or folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Added {
    pub path: String,
    pub is_directory: bool,
    pub size_bytes: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FileDiff {
    pub added: Vec<Added>,
    /// Files that changed: counted only.
    pub modified: usize,
    pub added_truncated: bool,
    pub truncated: bool,
    pub visited: usize,
}

/// The machine now against a "before" listing. Additions are the top-most new
/// folders and the new files near the top of each root; changed files are
/// only counted. New folders are measured at the end.
pub fn diff_files(before: &FileSnapshot, roots: &[Root], limits: &Limits) -> FileDiff {
    let mut added: Vec<Added> = Vec::new();
    let mut modified = 0usize;
    let mut added_truncated = false;
    let (visited, truncated) = walk(roots, limits, |item| {
        let known = before.map.get(&item.path.to_string_lossy().to_lowercase());
        match known {
            None => {
                if item.depth <= MAX_NEW_DEPTH {
                    if added.len() >= limits.max_added {
                        added_truncated = true;
                    } else {
                        added.push(Added {
                            path: item.path.to_string_lossy().into_owned(),
                            is_directory: item.is_directory,
                            size_bytes: (!item.is_directory).then_some(item.size_bytes),
                        });
                    }
                }
                // Reported whole: not entered.
                item.is_directory
            }
            Some(sig) => {
                if !item.is_directory && *sig != signature(item) {
                    modified += 1;
                }
                false
            }
        }
    });
    for entry in &mut added {
        if entry.is_directory {
            entry.size_bytes = Some(measure_directory(&entry.path, 200_000, Duration::from_millis(8000)));
        }
    }
    FileDiff { added, modified, added_truncated, truncated: truncated || before.truncated, visited }
}

/// Whether `path` sits under any of the roots (a trace is only about these).
pub fn under_a_root(path: &Path, roots: &[Root]) -> bool {
    roots.iter().any(|r| path.starts_with(&r.path))
}
