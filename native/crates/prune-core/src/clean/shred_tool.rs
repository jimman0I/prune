//! "Shred files" and "Shred folders" as a tool (3.x `services/shredTool.js`).
//!
//! Everything else Prune deletes is chosen by a rule someone wrote. This is
//! chosen by the person, one path at a time, and destroyed for good, so the
//! guard against a slip matters more here than anywhere: Windows, whole drives,
//! user profiles and Prune's own Quarantine are refused ([`PathGuard`]), and so
//! is everything the cleaner itself may never take (its protected folders and
//! the person's own exclusions). A folder is judged file by file, not just at
//! the top: a chosen folder can hold an antivirus's Quarantine three levels down.
use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::Path;

use super::cancel::Cancel;
use super::guards::{CleanGuards, Held, is_excluded, matches_extension};
use super::path_guard::PathGuard;
use crate::removal::shred::{ShredProgress, ShredWatch, normalize_passes, shred_paths_with};

/// More than this many targets at once is not a person choosing: it is a
/// script, or a mistake.
pub const MAX_PATHS: usize = 2000;
/// How many files and folders a preview looks at before its counts become a floor.
pub const ENTRY_LIMIT: usize = 250_000;
/// The lists can be as long as the folder was. The first few are enough to act
/// on, and the counts beside them are exact.
pub const LIST_CAP: usize = 200;

/// Paths with why each is listed: the first [`LIST_CAP`], and how many in all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Listed {
    pub items: Vec<Held>,
    pub count: usize,
}

impl Listed {
    fn push(&mut self, path: String, reason: String) {
        self.count += 1;
        if self.items.len() < LIST_CAP {
            self.items.push(Held { path, reason });
        }
    }
}

/// What shredding would destroy.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShredPreview {
    pub files: u64,
    pub bytes: u64,
    /// Left alone, and why.
    pub refused: Listed,
    /// There were too many to count: the real total is larger.
    pub truncated: bool,
}

/// What shredding destroyed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShredReport {
    pub files: u64,
    pub bytes: u64,
    /// It was stopped: what is above was already gone.
    pub stopped: bool,
    /// Could not be overwritten (in use, no permission).
    pub failed: Listed,
    /// Left alone by the guards.
    pub held: Listed,
}

/// Why this path must not be shredded, or `None` when it may be. The built-in
/// protected folders come before the person's own exclusions, so the reason
/// names the right place: an exclusion is changed in Settings, the built-in list
/// is not something they can edit.
pub fn refusal(path: &str, guards: &CleanGuards, places: &PathGuard) -> Option<&'static str> {
    if let Some(why) = places.reason(path) {
        return Some(why);
    }
    if is_excluded(path, &[], &[]) {
        return Some("That is a protected folder Prune never touches.");
    }
    if is_excluded(path, &guards.exclude_folders, &[]) {
        return Some("That is in an excluded folder.");
    }
    if matches_extension(path, &guards.exclude_extensions) {
        return Some("That is an excluded file type.");
    }
    None
}

/// One spelling for one place: Windows ignores case, and takes either slash.
fn spelled(path: &str) -> String {
    path.replace('/', r"\").trim_end_matches('\\').to_lowercase()
}

/// The paths asked for, each once.
pub fn validate(paths: &[String]) -> Result<Vec<String>, String> {
    if paths.is_empty() {
        return Err("Give at least one file or folder to shred.".into());
    }
    if paths.len() > MAX_PATHS {
        return Err(format!("Give at most {MAX_PATHS} paths at once."));
    }
    if paths.iter().any(|p| p.is_empty() || p.chars().count() > 32_000) {
        return Err("Every path must be text.".into());
    }
    let mut seen = HashSet::new();
    Ok(paths.iter().filter(|p| seen.insert(spelled(p))).cloned().collect())
}

/// Where a path really is. The guards compare text, so `C:\PROGRA~1`, or a
/// folder reached through a link, would otherwise walk past them. A link that
/// was itself chosen stays the link: it is what gets removed, not its target.
/// Anything already refused, missing or the same place keeps the name it was given.
fn settled(path: &str, guards: &CleanGuards, places: &PathGuard) -> String {
    if refusal(path, guards, places).is_some() {
        return path.to_owned();
    }
    let given = Path::new(path);
    let real = match fs::symlink_metadata(given) {
        Ok(info) if info.file_type().is_symlink() => {
            given.parent().zip(given.file_name()).and_then(|(dir, name)| Some(fs::canonicalize(dir).ok()?.join(name)))
        }
        Ok(_) => fs::canonicalize(given).ok(),
        Err(_) => None,
    };
    let Some(real) = real else { return path.to_owned() };
    let real = real.to_string_lossy();
    // Windows answers in its long form.
    let real = match real.strip_prefix(r"\\?\UNC\") {
        Some(share) => format!(r"\\{share}"),
        None => real.strip_prefix(r"\\?\").unwrap_or(&real).to_owned(),
    };
    if spelled(&real) == spelled(path) { path.to_owned() } else { real }
}

/// Validated, and each named by where it really is.
fn targets(paths: &[String], guards: &CleanGuards, places: &PathGuard) -> Result<Vec<String>, String> {
    let real: Vec<String> = validate(paths)?.iter().map(|p| settled(p, guards, places)).collect();
    validate(&real)
}

fn why(e: &io::Error) -> String {
    if e.kind() == io::ErrorKind::NotFound { "It does not exist.".into() } else { e.to_string() }
}

struct Count<'a> {
    guards: &'a CleanGuards,
    places: &'a PathGuard,
    limit: usize,
    entries: usize,
    out: ShredPreview,
}

impl Count<'_> {
    fn walk(&mut self, path: &Path) {
        if self.out.truncated {
            return;
        }
        let text = path.to_string_lossy().into_owned();
        if let Some(reason) = refusal(&text, self.guards, self.places) {
            self.out.refused.push(text, reason.to_owned());
            return;
        }
        if self.entries >= self.limit {
            self.out.truncated = true;
            return;
        }
        self.entries += 1;
        let info = match fs::symlink_metadata(path) {
            Ok(info) => info,
            Err(e) => return self.out.refused.push(text, why(&e)),
        };
        if info.file_type().is_symlink() {
            self.out.files += 1;
            return;
        }
        if !info.is_dir() {
            self.out.files += 1;
            self.out.bytes += info.len();
            return;
        }
        match fs::read_dir(path) {
            Ok(entries) => {
                for entry in entries {
                    match entry {
                        Ok(entry) => self.walk(&entry.path()),
                        Err(e) => self.out.refused.push(text.clone(), why(&e)),
                    }
                }
            }
            Err(e) => self.out.refused.push(text, why(&e)),
        }
    }
}

/// What shredding these would destroy, counted without touching anything: the
/// files, their bytes, and every path that would be left alone with the reason.
pub fn preview(paths: &[String], guards: &CleanGuards) -> Result<ShredPreview, String> {
    preview_with(paths, guards, &PathGuard::from_env(), ENTRY_LIMIT)
}

/// [`preview`] with the places it protects and the size of the walk given. A
/// chosen folder as big as a drive must not hang the question.
pub fn preview_with(
    paths: &[String],
    guards: &CleanGuards,
    places: &PathGuard,
    limit: usize,
) -> Result<ShredPreview, String> {
    let mut count = Count { guards, places, limit, entries: 0, out: ShredPreview::default() };
    for path in targets(paths, guards, places)? {
        count.walk(Path::new(&path));
    }
    Ok(count.out)
}

/// Shreds the chosen paths. A file that will not shred is reported and the rest
/// carry on; Stop ends it at once, and what was already destroyed stays destroyed.
pub fn shred(
    paths: &[String],
    passes: u32,
    guards: &CleanGuards,
    places: &PathGuard,
    cancel: &Cancel,
    on_progress: &mut dyn FnMut(ShredProgress),
) -> Result<ShredReport, String> {
    let targets = targets(paths, guards, places)?;
    let refuse = |path: &str| refusal(path, guards, places).map(str::to_owned);
    let done = shred_paths_with(
        &targets,
        normalize_passes(passes),
        &mut ShredWatch { cancel, refuse: &refuse, on_progress, on_stage: &mut |_, _| {} },
    );
    let listed = |all: Vec<Held>| {
        let count = all.len();
        Listed { items: all.into_iter().take(LIST_CAP).collect(), count }
    };
    Ok(ShredReport {
        files: done.shredded.len() as u64,
        bytes: done.bytes,
        stopped: done.stopped,
        failed: listed(done.failed.into_iter().map(|f| Held { path: f.path, reason: f.reason }).collect()),
        held: listed(done.held),
    })
}
