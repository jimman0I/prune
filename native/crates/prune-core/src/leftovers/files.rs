//! Leftover files and folders (`leftoverScan.js`'s file half).
//!
//! Three sources: the folders the program itself names (anchors), the
//! Moderate name search one level under the roots Prune has always searched,
//! and the Advanced walk (`walk.rs`) plus crash artifacts.
use std::path::Path;
use std::time::Duration;

use super::crash::scan_crash_artifacts;
use super::model::{FileItem, Group};
use super::modes::FileRoot;
use super::pattern::Pattern;
use super::walk::{WalkLimits, walk_for_leftovers};
use crate::programs::protection::Env;
use crate::programs::walk::{measure_directory, measure_folder, read_dir};

/// `measureDirectory`'s defaults: 200,000 entries, 8 seconds.
const MEASURE_ENTRIES: usize = 200_000;
const MEASURE_BUDGET: Duration = Duration::from_millis(8000);

/// Folder names the Advanced walk never enters: neither can hold a program's
/// leftovers, and both are enormous.
const NEVER_ENTER: [&str; 4] = ["windowsapps", "windows nt", "$recycle.bin", "system volume information"];

/// The Moderate search's roots, in 3.x's order (`SEARCH_ROOTS`). Only those
/// whose variable is set; whether they exist is the search's business.
pub fn search_roots(env: &Env) -> Vec<String> {
    let join = |base: &Option<String>, tail: &str| {
        base.as_deref().filter(|b| !b.is_empty()).map(|b| {
            let b = b.trim_end_matches('\\');
            if tail.is_empty() { b.to_owned() } else { format!(r"{b}\{tail}") }
        })
    };
    [
        join(&env.program_files, ""),
        join(&env.program_files_x86, ""),
        join(&env.app_data, ""),
        join(&env.local_app_data, ""),
        join(&env.local_app_data, "Programs"),
        join(&env.program_data, ""),
        join(&env.app_data, r"Microsoft\Windows\Start Menu\Programs"),
    ]
    .into_iter()
    .flatten()
    .collect()
}

fn is_under(path: &str, dirs: &[String]) -> bool {
    let lower = path.to_lowercase();
    let lower = lower.trim_end_matches(['\\', '/']);
    dirs.iter().any(|dir| {
        let root = dir.to_lowercase();
        let root = root.trim_end_matches(['\\', '/']);
        lower == root || lower.starts_with(&format!(r"{root}\"))
    })
}

/// The anchor folders as scan items, sized.
pub fn scan_anchor_files(dirs: &[String]) -> Group<FileItem> {
    Group::of(
        dirs.iter()
            .map(|path| FileItem {
                path: path.clone(),
                size_bytes: measure_directory(path, MEASURE_ENTRIES, MEASURE_BUDGET),
                ..FileItem::default()
            })
            .collect(),
    )
}

/// Adds the anchor folders to a name-search result without listing one
/// twice: a hit lying inside an anchor is dropped, since the anchor already
/// covers it. A failed search stays failed.
pub fn with_anchor_files(found: Group<FileItem>, dirs: &[String]) -> Group<FileItem> {
    if dirs.is_empty() || !found.ok {
        return found;
    }
    let mut items = scan_anchor_files(dirs).items;
    items.extend(found.items.into_iter().filter(|i| !is_under(&i.path, dirs)));
    Group { items, ..found }
}

/// The Moderate search: the folders directly under each existing root whose
/// name matches the program's name or publisher, each sized in full. Hidden
/// folders are skipped, as PowerShell's `Get-ChildItem -Directory` (without
/// `-Force`) skipped them.
pub fn scan_files(name: &str, publisher: &str, roots: &[String]) -> Group<FileItem> {
    let Some(pattern) = Pattern::for_program(name, Some(publisher)) else { return Group::empty() };
    let mut items = Vec::new();
    for root in roots {
        if !Path::new(root).exists() {
            continue;
        }
        let Some(entries) = read_dir(Path::new(root)) else { continue };
        for entry in entries {
            if !entry.is_dir || entry.hidden || !pattern.is_match(&entry.name) {
                continue;
            }
            let path = format!(r"{}\{}", root.trim_end_matches('\\'), entry.name);
            let size_bytes = measure_folder(&path, &[]);
            items.push(FileItem { path, size_bytes, ..FileItem::default() });
        }
    }
    Group::of(items)
}

/// The folders directly under the roots called exactly one of `names`
/// (`own_folder_names`), besides those `found` already has.
pub fn with_folders_named(mut found: Group<FileItem>, names: &[String], roots: &[String]) -> Group<FileItem> {
    if names.is_empty() || !found.ok {
        return found;
    }
    for root in roots {
        for entry in read_dir(Path::new(root)).unwrap_or_default() {
            if !entry.is_dir || entry.hidden || entry.is_link || !names.contains(&entry.name.to_lowercase()) {
                continue;
            }
            let path = format!(r"{}\{}", root.trim_end_matches('\\'), entry.name);
            if found.items.iter().any(|i| i.path.eq_ignore_ascii_case(&path)) {
                continue;
            }
            let size_bytes = measure_folder(&path, &[]);
            found.items.push(FileItem { path, size_bytes, ..FileItem::default() });
        }
    }
    found
}

/// The Advanced search: the walk below every root, matching the name, the
/// publisher or one distinctive word; then crash artifacts named for the
/// executable. A match under a user-data root is marked so the scan never
/// rates it above possible.
pub fn scan_files_advanced(
    name: &str,
    publisher: &str,
    tokens: &[String],
    roots: &[FileRoot],
    limits: &WalkLimits,
    env: &Env,
) -> Group<FileItem> {
    let Some(named) = Pattern::for_program(name, Some(publisher)) else { return Group::empty() };
    let token = Pattern::tokens(tokens);
    let matches = |label: &str| named.is_match(label) || token.as_ref().is_some_and(|t| t.is_match(label));
    let is_match = |entry_name: &str, _full: &str, is_dir: bool| {
        // A shortcut is matched on its name without the extension: "Acme.lnk".
        let cut = entry_name.len().wrapping_sub(4);
        let shortcut = !is_dir
            && entry_name.is_char_boundary(cut)
            && (entry_name[cut..].eq_ignore_ascii_case(".lnk") || entry_name[cut..].eq_ignore_ascii_case(".url"));
        matches(if shortcut { &entry_name[..cut] } else { entry_name })
    };
    let skip = |folder: &str| NEVER_ENTER.contains(&folder.to_lowercase().as_str());
    let walked = walk_for_leftovers(roots, &is_match, &skip, limits);
    let user_roots: Vec<String> = roots.iter().filter(|r| r.user_data).map(|r| r.path.to_lowercase()).collect();

    let mut items: Vec<FileItem> = walked
        .matches
        .iter()
        .map(|m| FileItem {
            path: m.path.clone(),
            size_bytes: measure_directory(&m.path, if m.is_directory { MEASURE_ENTRIES } else { 1 }, MEASURE_BUDGET),
            confidence: None,
            user_data: user_roots.contains(&m.root.to_lowercase()),
        })
        .collect();
    let crash = scan_crash_artifacts(&|exe| matches(exe), env);
    for item in crash.items {
        if !items.iter().any(|known| known.path.to_lowercase() == item.path.to_lowercase()) {
            items.push(item);
        }
    }
    Group { truncated: walked.truncated, ..Group::of(items) }
}
