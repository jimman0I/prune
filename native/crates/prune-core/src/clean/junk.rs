//! Junk files (3.x `services/junkScan.js`): files whose name is on the junk list,
//! looked for on the drives and folders the person picks and offered to tick.
//! The scan removes nothing.
//!
//! A list that can be edited, run over whole drives, meets everything a curated
//! rule never would, so this refuses a great deal: Windows, Program Files,
//! Prune's own data, the protected system folders, what an upgrade keeps to roll
//! back with, Windows components, other programs' folders, programs themselves,
//! and the person's own exclusions and recent files. Every refusal is counted,
//! and every check runs again at removal on the paths sent back.
use std::collections::HashSet;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use super::actions::deepscan::{self, DeepTarget, Limits, Truncated, Watch};
use super::actions::{Hooks, delete};
use super::cancel::Cancel;
use super::engine::RuleResult;
use super::glob::FoundFile;
use super::guards::{CleanGuards, Held, is_excluded, is_too_recent, matches_extension};
use super::junk_patterns::{Compiled, JunkPattern, compile, file_name_refusal, match_name};
use crate::programs::model::Program;
use crate::programs::protection::{Env, Footprint, build_footprints, is_at_or_under, norm, os_component_refusal};

/// More than a profile walk may spend, since it may be a whole drive. Matches are
/// capped well below a deep scan's because each becomes a row.
pub const JUNK_LIMITS: Limits = Limits { max_entries: 5_000_000, max_matches: 20_000, max_depth: 64, max_ms: 600_000 };
/// The most paths one removal takes: above the scan's cap, so a full result can
/// be removed in one go.
pub const MAX_REMOVE_PATHS: usize = 25_000;
pub const JUNK_RULE_ID: &str = "junk_files";

const FLUSH_FILES: usize = 200;
const FLUSH_EVERY: Duration = Duration::from_millis(250);

/// Folders a Windows upgrade or reset rolls back from. Full of `.tmp` and `.old`
/// that are not junk; Disk Cleanup removes them whole.
const ROLLBACK_FOLDERS: [&str; 6] =
    ["windows.old", "$windows.~bt", "$windows.~ws", "$winreagent", "$sysreset", "$getcurrent"];

/// Where never to look, and the person's own exclusions, built once per scan or
/// removal.
#[derive(Debug, Clone)]
pub struct Context {
    roots: Vec<(String, &'static str)>,
    pub footprints: Vec<Footprint>,
    exclude_folders: Vec<String>,
    exclude_extensions: Vec<String>,
    skip_recent_hours: f64,
    env: Env,
    now_ms: u64,
}

/// Why nothing under a path may be offered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Refusal {
    /// Excluded by the person, rather than protected by Prune.
    pub excluded: bool,
    pub code: &'static str,
    /// Whose folder it is, when the code is `program`.
    pub program: Option<String>,
}

/// The count a refused file goes into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refused {
    Executable,
    Protected,
    Excluded,
    Recent,
}

impl Refused {
    fn reason(self) -> &'static str {
        match self {
            Refused::Executable => "a program or system file, never removed as junk",
            Refused::Protected => "in a protected location",
            Refused::Excluded => "excluded in Settings",
            Refused::Recent => "modified too recently",
        }
    }
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// A program's claim about where it lives is only a registry value, and some
/// claim a drive or the whole of AppData. A footprint that broad would hide half
/// the disk, so only what could plausibly be one program's folder is kept.
pub fn usable_footprints(footprints: &[Footprint], env: &Env) -> Vec<Footprint> {
    let mut too_broad: Vec<String> = [&env.app_data, &env.local_app_data, &env.program_data, &env.public]
        .iter()
        .filter_map(|d| d.as_deref())
        .map(norm)
        .collect();
    if let Some(local) = &env.local_app_data {
        too_broad.push(norm(&format!(r"{local}\Programs")));
    }
    if let Some(drive) = &env.system_drive {
        too_broad.push(norm(&format!(r"{drive}\Users")));
    }
    let profile = env.user_profile.as_deref().map(norm);
    footprints
        .iter()
        .filter(|fp| {
            let b = fp.dir.trim().as_bytes();
            if !(b.len() > 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\') {
                return false;
            }
            let dir = norm(fp.dir.trim());
            let parts: Vec<&str> = dir.split('\\').collect();
            if parts.len() < 2 || too_broad.contains(&dir) {
                return false;
            }
            // The profile, anything above it, and its own top-level folders.
            if let Some(profile) = &profile
                && (is_at_or_under(profile, &dir) || dir.rsplit_once('\\').is_some_and(|(up, _)| up == profile))
            {
                return false;
            }
            // Anyone's whole profile.
            !(parts.len() == 3 && parts[1] == "users")
        })
        .cloned()
        .collect()
}

impl Context {
    /// `own` are Prune's own folders: its Quarantine and its data.
    pub fn new(guards: &CleanGuards, footprints: &[Footprint], env: Env, own: &[String]) -> Context {
        let drive = env.system_drive.clone().unwrap_or_else(|| "C:".into());
        let or = |v: &Option<String>, rest: &str| v.clone().unwrap_or_else(|| format!(r"{drive}\{rest}"));
        let mut roots = vec![
            (or(&env.system_root, "Windows"), "windows"),
            (or(&env.program_files, "Program Files"), "programs"),
            (or(&env.program_files_x86, "Program Files (x86)"), "programs"),
        ];
        roots.extend(env.quarantine_root.iter().map(|d| (d.clone(), "prune")));
        roots.extend(own.iter().map(|d| (d.clone(), "prune")));
        roots.retain(|(d, _)| !d.is_empty());
        Context {
            roots,
            footprints: usable_footprints(footprints, &env),
            exclude_folders: guards.exclude_folders.clone(),
            exclude_extensions: guards.exclude_extensions.clone(),
            skip_recent_hours: guards.skip_recent_hours,
            env,
            now_ms: now_ms(),
        }
    }

    /// This machine's, keeping out of the folders of `installed`.
    pub fn system(guards: &CleanGuards, installed: &[Program]) -> Context {
        let env = Env::from_env();
        let footprints = build_footprints(installed, &env);
        Context::new(guards, &footprints, env, &deepscan::own_folders())
    }

    /// Why nothing under this path may be offered. Works on a folder, so the walk
    /// never enters it, and on a file, at the scan and again at removal.
    pub fn path_refusal(&self, path: &str) -> Option<Refusal> {
        let protected = |code| Some(Refusal { excluded: false, code, program: None });
        for (dir, code) in &self.roots {
            if is_at_or_under(path, dir) {
                return protected(code);
            }
        }
        if is_excluded(path, &[], &[]) {
            return protected("system");
        }
        let normal = norm(path);
        let segments: Vec<&str> = normal.split('\\').collect();
        // `recovery` only at a drive's root, where Windows keeps its own.
        if segments.iter().any(|s| ROLLBACK_FOLDERS.contains(s)) || segments.get(1) == Some(&"recovery") {
            return protected("rollback");
        }
        if os_component_refusal(path, &self.env).is_some() {
            return protected("system");
        }
        for Footprint { dir, program } in &self.footprints {
            if is_at_or_under(path, dir) {
                return Some(Refusal { excluded: false, code: "program", program: Some(program.clone()) });
            }
        }
        // Last, so a folder that is both is counted as the protection it is.
        if !self.exclude_folders.is_empty() && is_excluded(path, &self.exclude_folders, &[]) {
            return Some(Refusal { excluded: true, code: "folder", program: None });
        }
        None
    }

    /// Why this matched file may not be offered.
    pub fn file_refusal(&self, file: &FoundFile) -> Option<Refused> {
        if file_name_refusal(last_part(&file.path)).is_some() {
            return Some(Refused::Executable);
        }
        if let Some(refusal) = self.path_refusal(&file.path) {
            return Some(if refusal.excluded { Refused::Excluded } else { Refused::Protected });
        }
        if matches_extension(&file.path, &self.exclude_extensions) {
            return Some(Refused::Excluded);
        }
        is_too_recent(file.mtime_ms, self.skip_recent_hours, self.now_ms).then_some(Refused::Recent)
    }
}

fn last_part(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// The pattern a path's name matches, with the folder facts Check Disk needs.
fn pattern_for<'a>(path: &str, compiled: &'a [Compiled]) -> Option<&'a Compiled> {
    let parts: Vec<&str> = path.split(['\\', '/']).filter(|p| !p.is_empty()).collect();
    let parent = parts.len().checked_sub(2).map_or("", |i| parts[i]);
    let at_drive = parts.len() == 3 && parts[0].ends_with(':');
    match_name(last_part(path), compiled, parent, at_drive)
}

// --------------------------------------------------------------- what to scan

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RefusedRoot {
    pub path: String,
    /// `relative`, `climb`, `missing` or `protected`.
    pub reason: &'static str,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Prepared {
    pub roots: Vec<String>,
    pub refused: Vec<RefusedRoot>,
}

/// The drives and folders to scan, tidied: a root inside another is dropped, and
/// one inside a place never looked at is refused rather than walked for nothing.
pub fn prepare_roots(list: &[String], ctx: &Context) -> Prepared {
    let mut refused = Vec::new();
    let mut roots: Vec<String> = Vec::new();
    for raw in list {
        let mut path = raw.trim().replace('/', r"\");
        if path.is_empty() {
            continue;
        }
        let b = path.as_bytes();
        let drive = (b.len() == 2 || b.len() == 3 && b[2] == b'\\') && b[0].is_ascii_alphabetic() && b[1] == b':';
        if drive {
            path = format!("{}\\", path[..2].to_ascii_uppercase());
        } else {
            path.truncate(path.trim_end_matches('\\').len());
        }
        let b = path.as_bytes();
        let full = b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\';
        let reason = if path.contains("..") {
            Some("climb")
        } else if !full {
            Some("relative")
        } else if !drive && ctx.path_refusal(&path).is_some_and(|r| !r.excluded) {
            Some("protected")
        } else if !std::fs::metadata(&path).is_ok_and(|m| m.is_dir()) {
            Some("missing")
        } else {
            None
        };
        match reason {
            Some(reason) => refused.push(RefusedRoot { path, reason }),
            None => roots.push(path),
        }
    }
    // Shortest first, so a drive is kept and the folders on it dropped.
    roots.sort_by_key(String::len);
    let mut kept: Vec<String> = Vec::new();
    for root in roots {
        if !kept.iter().any(|k| is_at_or_under(&root, k)) {
            kept.push(root);
        }
    }
    Prepared { roots: kept, refused }
}

// ----------------------------------------------------------------------- scan

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JunkFile {
    pub path: String,
    pub size_bytes: u64,
    pub mtime_ms: u64,
    pub pattern: String,
}

/// What was left alone, by kind: "and 214 files left alone".
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Skipped {
    pub protected_folders: u64,
    pub excluded_folders: u64,
    pub protected: u64,
    pub excluded: u64,
    pub recent: u64,
    pub executable: u64,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct JunkProgress {
    pub dirs: u64,
    pub entries: u64,
    /// Files offered so far.
    pub matches: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JunkScan {
    pub offered: u64,
    pub offered_bytes: u64,
    pub dirs: u64,
    pub entries: u64,
    /// `None` for a complete walk, or why it stopped.
    pub truncated: Option<&'static str>,
    pub skipped: Skipped,
    /// Roots Windows would not list.
    pub unreadable: Vec<String>,
}

struct Walk<'a> {
    ctx: &'a Context,
    compiled: &'a [Compiled],
    out: JunkScan,
    matches: u64,
    batch: Vec<JunkFile>,
    flushed: Instant,
    on_files: &'a mut dyn FnMut(Vec<JunkFile>),
    on_progress: &'a mut dyn FnMut(JunkProgress),
}

impl Walk<'_> {
    fn flush(&mut self, force: bool) {
        if self.batch.is_empty() || (!force && self.batch.len() < FLUSH_FILES && self.flushed.elapsed() < FLUSH_EVERY) {
            return;
        }
        (self.on_files)(std::mem::take(&mut self.batch));
        self.flushed = Instant::now();
    }
}

impl Watch for Walk<'_> {
    fn skip_dir(&mut self, dir: &str) -> bool {
        let Some(refusal) = self.ctx.path_refusal(dir) else { return false };
        if refusal.excluded {
            self.out.skipped.excluded_folders += 1;
        } else {
            self.out.skipped.protected_folders += 1;
        }
        true
    }

    fn accepts(&mut self, name: &str) -> bool {
        self.compiled.iter().any(|c| c.matches_name(name))
    }

    fn on_match(&mut self, file: &FoundFile) {
        // A `.chk` outside FOUND.### is not a match at all, so it is not counted.
        let Some(found) = pattern_for(&file.path, self.compiled) else { return };
        self.matches += 1;
        match self.ctx.file_refusal(file) {
            Some(Refused::Executable) => self.out.skipped.executable += 1,
            Some(Refused::Protected) => self.out.skipped.protected += 1,
            Some(Refused::Excluded) => self.out.skipped.excluded += 1,
            Some(Refused::Recent) => self.out.skipped.recent += 1,
            None => {
                self.out.offered += 1;
                self.out.offered_bytes += file.size_bytes;
                self.batch.push(JunkFile {
                    path: file.path.clone(),
                    size_bytes: file.size_bytes,
                    mtime_ms: file.mtime_ms,
                    pattern: found.pattern.clone(),
                });
                self.flush(false);
            }
        }
    }

    fn on_progress(&mut self, p: deepscan::Progress) {
        self.flush(false);
        (self.on_progress)(JunkProgress {
            dirs: self.out.dirs + p.dirs,
            entries: self.out.entries + p.entries,
            matches: self.out.offered,
        });
    }
}

/// Walks `roots` (from [`prepare_roots`]) for files matching the enabled
/// `patterns`. What may be offered arrives at `on_files` in batches as it is
/// found. All the roots share one budget.
#[allow(clippy::too_many_arguments)]
pub fn scan(
    roots: &[String],
    patterns: &[JunkPattern],
    ctx: &Context,
    limits: Limits,
    cancel: &Cancel,
    on_files: &mut dyn FnMut(Vec<JunkFile>),
    on_progress: &mut dyn FnMut(JunkProgress),
) -> JunkScan {
    let compiled = compile(patterns);
    if compiled.is_empty() {
        return JunkScan::default();
    }
    let started = Instant::now();
    let mut walk = Walk {
        ctx,
        compiled: &compiled,
        out: JunkScan::default(),
        matches: 0,
        batch: Vec::new(),
        flushed: started,
        on_files,
        on_progress,
    };
    for root in roots {
        if cancel.is_cancelled() {
            walk.out.truncated = Some(Truncated::Cancelled.as_str());
            break;
        }
        let elapsed = started.elapsed().as_millis() as u64;
        if elapsed >= limits.max_ms {
            walk.out.truncated = Some(Truncated::Time.as_str());
            break;
        }
        // No patterns of its own: the walk asks `accepts`. An invalid root is
        // impossible to build from none.
        let Ok(mut target) = DeepTarget::new(root, &[]) else { continue };
        target.limits = Limits {
            max_entries: limits.max_entries.saturating_sub(walk.out.entries).max(1),
            max_matches: limits.max_matches.saturating_sub(walk.matches as usize).max(1),
            max_depth: limits.max_depth,
            max_ms: (limits.max_ms - elapsed).max(1),
        };
        let found = deepscan::find_files(&target, &[], cancel, &mut walk);
        walk.out.dirs += found.dirs;
        walk.out.entries += found.entries;
        if !found.root_readable {
            walk.out.unreadable.push(root.clone());
        }
        match found.truncated {
            // A note, not a stop: the rest of the walk went on.
            Some(Truncated::Depth) => {
                walk.out.truncated.get_or_insert(Truncated::Depth.as_str());
            }
            Some(why) => {
                walk.out.truncated = Some(why.as_str());
                break;
            }
            None => {}
        }
    }
    walk.flush(true);
    let last = JunkProgress { dirs: walk.out.dirs, entries: walk.out.entries, matches: walk.out.offered };
    (walk.on_progress)(last);
    walk.out
}

// -------------------------------------------------------------------- removal

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JunkRemoval {
    pub freed_bytes: u64,
    pub moved_bytes: u64,
    pub removed_count: u64,
    /// Shaped like one Deep Clean rule's, so it is described in the same words.
    /// Its `skipped` is every path that is still where it was.
    pub result: RuleResult,
}

fn judged(path: &str, compiled: &[Compiled], ctx: &Context) -> Result<FoundFile, &'static str> {
    let b = path.as_bytes();
    if path.contains("..") || !(b.len() > 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && b[2] == b'\\') {
        return Err("not a full path");
    }
    let info = std::fs::symlink_metadata(path).map_err(|_| "no longer there")?;
    if !info.is_file() {
        return Err("not a file");
    }
    if pattern_for(path, compiled).is_none() {
        return Err("does not match a junk pattern that is turned on");
    }
    let mtime_ms =
        info.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0, |d| d.as_millis() as u64);
    let file = FoundFile { path: path.to_owned(), size_bytes: info.len(), mtime_ms };
    match ctx.file_refusal(&file) {
        Some(why) => Err(why.reason()),
        None => Ok(file),
    }
}

/// Removes the ticked files, judging every one again: `paths` is a request, not
/// a fact. What passes takes the road a Deep Clean rule's files take, as one
/// batch: Quarantine, the Recycle Bin or Delete now, as Settings says. A removal
/// that has started finishes.
pub fn remove(
    paths: &[String],
    patterns: &[JunkPattern],
    ctx: &Context,
    guards: &CleanGuards,
    hooks: &Hooks,
) -> JunkRemoval {
    let compiled = compile(patterns);
    let mut candidates = Vec::new();
    let mut held = Vec::new();
    let mut seen = HashSet::new();
    for raw in paths {
        let path = raw.trim();
        if path.is_empty() || !seen.insert(path.to_lowercase()) {
            continue;
        }
        match judged(path, &compiled, ctx) {
            Ok(file) => candidates.push(file),
            Err(reason) => held.push(Held { path: path.to_owned(), reason: reason.to_owned() }),
        }
    }

    let refused = held.len();
    let mut result = RuleResult { id: JUNK_RULE_ID.to_owned(), ..RuleResult::default() };
    if candidates.is_empty() {
        result.skipped = held;
        return JunkRemoval { result, ..JunkRemoval::default() };
    }
    let done = delete::execute_files(&candidates, held, "Junk files", guards, hooks, &mut |_, _| {});
    let scheduled = done.scheduled_for_restart.len();
    let not_removed = done.skipped.len().saturating_sub(refused);
    result.freed_bytes = done.freed_bytes;
    result.moved_bytes = done.moved_bytes;
    result.recycled = done.recycled;
    result.quarantine_batch = done.quarantine_batch;
    result.scheduled_for_restart = (scheduled > 0).then_some(scheduled as u64);
    result.skipped = done.skipped;
    result.error = done.error;
    JunkRemoval {
        freed_bytes: result.freed_bytes,
        moved_bytes: result.moved_bytes,
        removed_count: candidates.len().saturating_sub(not_removed + scheduled) as u64,
        result,
    }
}
