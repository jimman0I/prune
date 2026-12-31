//! Turning a rule's path into the files it names (the glob and `collectFiles`
//! half of 3.x's `cleanerActions/delete.js`).
//!
//! A rule's path may hold a `*` in any segment (`thumbcache_*.db`, or a whole
//! segment for Firefox's randomly named profile folder) and a segment that is
//! exactly `**`, meaning "zero or more folders". This module resolves those
//! against the real disk and lists what is there.
//!
//! What it never does: follow a link (a junction or symbolic link) found while
//! walking; the one exception is a *matched path* that is itself a link, which
//! is entered, because that is what makes a Temp folder redirected to another
//! drive cleanable at all (3.x stats the match, which follows a link, and only
//! the entries below it are checked for links). And it never reads a folder it
//! was denied as an empty one: that is reported in `denied`, so the screen can
//! say "needs administrator" instead of "0 bytes".
use std::collections::HashSet;
use std::ops::ControlFlow;
use std::path::Path;
use std::time::UNIX_EPOCH;

use super::cancel::Cancel;
use crate::programs::walk::{ReadDirError, list_trees, read_dir_checked, walk_threads};

/// One real file a rule's paths currently match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FoundFile {
    pub path: String,
    pub size_bytes: u64,
    /// Last write time in milliseconds since 1970 (Node's `mtimeMs`).
    pub mtime_ms: u64,
}

/// Everything a set of paths names, de-duplicated, and the folders that refused to be listed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    pub files: Vec<FoundFile>,
    pub denied: Vec<String>,
}

/// An expanded absolute path split into its parts. The drive (`C:`) is the first
/// and never holds a `*`.
pub fn path_to_segments(expanded: &str) -> Vec<String> {
    expanded.split(['\\', '/']).filter(|s| !s.is_empty()).map(str::to_owned).collect()
}

fn join(base: &str, segment: &str) -> String {
    format!(r"{}\{}", base.trim_end_matches(['\\', '/']), segment)
}

/// Whether `name` fits `pattern` as a whole, ignoring case. `*` is any run of
/// characters, none included; nothing else is special (a dot is a dot, `?` and
/// `[` are ordinary characters).
pub fn segment_matches(pattern: &str, name: &str) -> bool {
    let p: Vec<char> = pattern.to_lowercase().chars().collect();
    let n: Vec<char> = name.to_lowercase().chars().collect();
    let (mut pi, mut ni) = (0usize, 0usize);
    // Where the last `*` was, and how much of the name it has swallowed.
    let (mut star, mut mark) = (None::<usize>, 0usize);
    while ni < n.len() {
        if pi < p.len() && p[pi] == '*' {
            star = Some(pi);
            mark = ni;
            pi += 1;
        } else if pi < p.len() && p[pi] == n[ni] {
            pi += 1;
            ni += 1;
        } else if let Some(s) = star {
            // Let the last `*` take one more character and try again.
            pi = s + 1;
            mark += 1;
            ni = mark;
        } else {
            return false;
        }
    }
    p[pi..].iter().all(|c| *c == '*')
}

/// Every real path `segments` (below `base`, which is the drive) matches. A
/// segment with no `*` is just joined on, with nothing listed (existence is
/// checked later, by the caller); a segment with one lists its parent and keeps
/// the entries it matches (files and folders alike); a parent that cannot be
/// listed or does not exist is no match, not an error.
pub fn resolve_glob(base: &str, segments: &[String]) -> Vec<String> {
    let Some((segment, rest)) = segments.split_first() else {
        return vec![base.to_owned()];
    };
    if segment == "**" {
        return resolve_recursive(base, rest);
    }
    if !segment.contains('*') {
        return resolve_glob(&join(base, segment), rest);
    }
    let Ok(entries) = read_dir_checked(Path::new(base)) else {
        return Vec::new();
    };
    let mut matches = Vec::new();
    for entry in entries {
        if segment_matches(segment, &entry.name) {
            matches.extend(resolve_glob(&join(base, &entry.name), rest));
        }
    }
    matches
}

/// `**`: zero or more folders, then `rest`. Only real folders are descended
/// (a link never is, so a junction loop cannot recurse for ever). A trailing
/// `**` is just its base, since the file walk already goes through a folder
/// whole and expanding it here would list every file twice; `**\**` is `**`.
fn resolve_recursive(base: &str, rest: &[String]) -> Vec<String> {
    let mut rest = rest;
    while rest.first().is_some_and(|s| s == "**") {
        rest = &rest[1..];
    }
    if rest.is_empty() {
        return vec![base.to_owned()];
    }
    let mut matches = Vec::new();
    // An explicit stack: a folder tree can be deeper than a thread's stack is.
    let mut pending = vec![base.to_owned()];
    while let Some(dir) = pending.pop() {
        matches.extend(resolve_glob(&dir, rest));
        let Ok(entries) = read_dir_checked(Path::new(&dir)) else { continue };
        for entry in entries.into_iter().rev() {
            if entry.is_dir {
                pending.push(join(&dir, &entry.name));
            }
        }
    }
    matches
}

fn is_denied(err: &std::io::Error) -> bool {
    err.kind() == std::io::ErrorKind::PermissionDenied
}

fn modified_ms(meta: &std::fs::Metadata) -> u64 {
    meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64)
}

/// Every real *file* under `target`: the one result if it is a file, every file
/// inside (recursively) if it is a folder. Anything that does not exist or
/// cannot be read contributes nothing, as 3.x's partial-over-total-failure
/// convention has it; a folder Windows refuses to list goes in `denied`.
///
/// `exclude_names` (lower case) are skipped by basename before they are even
/// looked at, files and folders alike: a rule-authored exclusion must never
/// appear in a scan or a Quarantine batch, not merely be re-excluded at removal.
/// `files_only` takes files and does not walk a matching folder: the rule named
/// a file, not a tree.
pub fn collect_files(
    target: &str,
    sink: &mut dyn FnMut(FoundFile),
    denied: &mut Vec<String>,
    exclude_names: Option<&HashSet<String>>,
    files_only: bool,
) {
    collect_files_until(&[target.to_owned()], sink, denied, exclude_names, files_only, &Cancel::never());
}

/// Targets looked at by one thread: fewer than this need no second one.
const A_THREADS_WORTH: usize = 256;

/// What each target is, in their order. `metadata` follows a link: a matched path
/// may itself be a junction. Tens of thousands of them, one after another, take
/// longer than the walk that follows.
fn look_at(targets: &[String], cancel: &Cancel) -> Vec<std::io::Result<std::fs::Metadata>> {
    let look = |some: &[String]| -> Vec<_> {
        some.iter().take_while(|_| !cancel.is_cancelled()).map(std::fs::metadata).collect()
    };
    if targets.len() <= A_THREADS_WORTH {
        return look(targets);
    }
    let share = targets.len().div_ceil(walk_threads()).max(A_THREADS_WORTH);
    std::thread::scope(|scope| {
        let parts: Vec<_> = targets.chunks(share).map(|some| scope.spawn(move || look(some))).collect();
        parts.into_iter().flat_map(|p| p.join().unwrap_or_else(|e| std::panic::resume_unwind(e))).collect()
    })
}

/// [`collect_files`] for several targets, in one walk, that stops, quietly, once
/// `cancel` is set. What it had
/// already handed to `sink` stays handed; the caller decides what a cut-short
/// walk means (a scan drops it).
pub fn collect_files_until(
    targets: &[String],
    sink: &mut dyn FnMut(FoundFile),
    denied: &mut Vec<String>,
    exclude_names: Option<&HashSet<String>>,
    files_only: bool,
    cancel: &Cancel,
) {
    let mut folders = Vec::new();
    for (target, meta) in targets.iter().zip(look_at(targets, cancel)) {
        if cancel.is_cancelled() {
            return;
        }
        match meta {
            Err(e) if is_denied(&e) => denied.push(target.clone()),
            Err(_) => {}
            Ok(meta) if meta.is_file() => {
                sink(FoundFile { path: target.clone(), size_bytes: meta.len(), mtime_ms: modified_ms(&meta) });
            }
            Ok(meta) if meta.is_dir() && !files_only => folders.push(target.clone()),
            Ok(_) => {}
        }
    }

    list_trees(folders, &mut |dir, depth, listing, next| {
        if cancel.is_cancelled() {
            return ControlFlow::Break(());
        }
        let entries = match listing {
            Ok(entries) => entries,
            // A folder that exists but refuses to be listed is not an empty one:
            // C:\Windows\Prefetch is the everyday case.
            Err(ReadDirError::Denied) => {
                denied.push(dir.to_owned());
                return ControlFlow::Continue(());
            }
            Err(_) => return ControlFlow::Continue(()),
        };
        for entry in entries {
            if cancel.is_cancelled() {
                return ControlFlow::Break(());
            }
            if exclude_names.is_some_and(|names| names.contains(&entry.name.to_lowercase())) {
                continue;
            }
            let full = join(dir, &entry.name);
            if entry.is_dir {
                next.push((full, depth + 1));
            } else if !entry.is_link {
                sink(FoundFile { path: full, size_bytes: entry.size, mtime_ms: entry.modified_ms });
            }
        }
        ControlFlow::Continue(())
    });
}

/// Every concrete path an expanded action path (which may hold `*`) currently
/// names (`resolveBespokeActionPaths`): one path with no `*` is itself, whether or
/// not it exists; a `*` expands to every match (every browser profile), possibly
/// none. A path with no drive names nothing.
pub fn resolve_action_paths(expanded: &str) -> Vec<String> {
    let segments = path_to_segments(expanded);
    let Some((drive, rest)) = segments.split_first() else { return Vec::new() };
    if !is_drive(drive) || expanded.trim_start().starts_with(r"\\") {
        return Vec::new();
    }
    resolve_glob(drive, rest)
}

/// A drive letter and a colon: the only first segment a rule's path may start with.
fn is_drive(segment: &str) -> bool {
    let b = segment.as_bytes();
    b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}

/// Resolves each expanded path against the disk and hands every file it names
/// to `sink` as the walk finds it (not collected: a rule can match millions).
/// A path with no drive matches nothing: 3.x read it against the process's
/// working folder, which is how a rule whose variable is not set could have
/// matched something it never meant to. UNC paths match nothing either.
pub fn walk_paths(
    expanded_paths: &[String],
    sink: &mut dyn FnMut(FoundFile),
    denied: &mut Vec<String>,
    exclude_names: &[String],
    files_only: bool,
) {
    let exclude: Option<HashSet<String>> =
        (!exclude_names.is_empty()).then(|| exclude_names.iter().map(|n| n.to_lowercase()).collect());
    for expanded in expanded_paths {
        let segments = path_to_segments(expanded);
        let Some((drive, rest)) = segments.split_first() else { continue };
        if !is_drive(drive) || expanded.trim_start().starts_with(r"\\") {
            continue;
        }
        collect_files_until(&resolve_glob(drive, rest), sink, denied, exclude.as_ref(), files_only, &Cancel::never());
    }
}

/// Every file the paths name, as a list: de-duplicated (case-insensitively,
/// because Windows paths are; `**` can reach one file through a matched folder
/// and again through its own descent into that folder, and a file counted twice
/// would inflate the scan and fail its second move), with the denied folders
/// once each.
pub fn resolve_files(expanded_paths: &[String], exclude_names: &[String], files_only: bool) -> Found {
    let mut files = Vec::new();
    let mut denied = Vec::new();
    walk_paths(expanded_paths, &mut |f| files.push(f), &mut denied, exclude_names, files_only);

    let mut seen = HashSet::new();
    files.retain(|f| seen.insert(f.path.to_lowercase()));
    let mut seen = HashSet::new();
    denied.retain(|p| seen.insert(p.to_lowercase()));
    Found { files, denied }
}
