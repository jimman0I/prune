//! The `delete` action: take the files a rule's paths match (3.x
//! `cleanerActions/delete.js`).
//!
//! Preview and Clean are built on the same two functions here, so a preview
//! always shows exactly what Clean would take: [`resolve_action_files`] (the
//! list) and [`scan`] (the same walk, judged file by file, keeping only the
//! totals and the biggest 200 because a rule can match millions of files). The
//! guards apply in that one place, not in each action separately; a preview
//! promising a number the removal then does not free is exactly the drift this
//! shared path exists to prevent.
use std::collections::HashSet;

use super::{ActionResult, Hooks};
use std::time::{Duration, Instant};

use crate::clean::cancel::Cancel;
use crate::clean::glob::{FoundFile, collect_files_until, resolve_action_paths, resolve_files};
use crate::clean::guards::{CleanGuards, Held, Removal, hold_reason, partition};
use crate::clean::path_guard::PathGuard;
use crate::clean::top_files::{TopFile, TopFiles};
use crate::removal::model::FailedFile;
use crate::removal::permanent::Candidate;
use crate::removal::quarantine::QuarantineOptions;

/// What a `delete` action names, already expanded.
#[derive(Debug, Clone, Copy)]
pub struct DeleteTarget<'a> {
    pub expanded_paths: &'a [String],
    /// Basenames (case-insensitive) a rule says must never be touched, even in a
    /// folder it otherwise takes whole.
    pub exclude_names: &'a [String],
    /// Files only: a folder that matches is not walked (the rule named a file, not a tree).
    pub files_only: bool,
    /// A rule nobody curated: every file is also checked against the protected places.
    pub user_defined: bool,
}

/// The files a Clean would take, the ones the guards held back, and the
/// folders Windows would not list.
#[derive(Debug, Clone, Default)]
pub struct ResolvedFiles {
    pub files: Vec<FoundFile>,
    pub denied: Vec<String>,
    pub held: Vec<Held>,
}

/// Every real file a `delete` action's paths currently match, judged by the guards.
pub fn resolve_action_files(target: &DeleteTarget, guards: &CleanGuards) -> ResolvedFiles {
    let found = resolve_files(target.expanded_paths, target.exclude_names, target.files_only);
    let protect = target.user_defined.then(PathGuard::from_env);
    let (files, held) = partition(&found.files, &guards.hold_options(protect.as_ref()));
    ResolvedFiles { files, denied: found.denied, held }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DeleteScan {
    pub size_bytes: u64,
    pub file_count: u64,
    /// What the guards held back, so the panel can say "and 12 files left alone"
    /// rather than quietly reporting a smaller number than Explorer shows.
    pub held_count: u64,
    /// False means "this exists but Windows would not let us look inside", which
    /// the screen must show as needing administrator rather than as 0 bytes.
    pub accessible: bool,
    /// The biggest files a Clean would take, for the per-file preview.
    pub files: Vec<TopFile>,
}

/// Every file or folder a `delete` action's paths name right now, before any walk.
pub fn matches_of(expanded_paths: &[String]) -> Vec<String> {
    expanded_paths.iter().flat_map(|p| resolve_action_paths(p)).collect()
}

/// Whether one match is, or lies inside, another: the only way a walk over them
/// can reach the same file twice.
pub fn overlaps<'a>(matches: impl IntoIterator<Item = &'a String>) -> bool {
    let mut seen = HashSet::new();
    for one in matches {
        if !seen.insert(one.to_lowercase()) {
            return true;
        }
    }
    seen.iter().any(|one| one.match_indices('\\').any(|(at, _)| seen.contains(&one[..at])))
}

/// How much a `delete` action would free, without touching anything.
pub fn scan(target: &DeleteTarget, guards: &CleanGuards, cancel: &Cancel) -> DeleteScan {
    let matches = matches_of(target.expanded_paths);
    let mut counted = overlaps(&matches).then(HashSet::new);
    scan_matches(target, &matches, guards, cancel, counted.as_mut())
}

/// [`scan`] over matches already resolved. `counted` holds the files counted so
/// far (lower case) and is only needed when matches can overlap: a set of every
/// path in a million-file rule would cost what walking without a list saves.
pub fn scan_matches(
    target: &DeleteTarget,
    matches: &[String],
    guards: &CleanGuards,
    cancel: &Cancel,
    mut counted: Option<&mut HashSet<String>>,
) -> DeleteScan {
    let protect = target.user_defined.then(PathGuard::from_env);
    // One clock for the whole scan, as 3.x reads `Date.now()` once.
    let options = guards.hold_options(protect.as_ref());
    let exclude: Option<HashSet<String>> =
        (!target.exclude_names.is_empty()).then(|| target.exclude_names.iter().map(|n| n.to_lowercase()).collect());
    let mut top = TopFiles::default();
    let (mut size_bytes, mut file_count, mut held_count) = (0u64, 0u64, 0u64);
    let mut denied = Vec::new();
    for one in matches {
        if cancel.is_cancelled() {
            break;
        }
        let mut sink = |file: FoundFile| {
            if let Some(counted) = counted.as_deref_mut()
                && !counted.insert(file.path.to_lowercase())
            {
                return;
            }
            if hold_reason(&file.path, file.mtime_ms, &options).is_some() {
                held_count += 1;
                return;
            }
            size_bytes += file.size_bytes;
            file_count += 1;
            top.add(&file.path, file.size_bytes);
        };
        collect_files_until(one, &mut sink, &mut denied, exclude.as_ref(), target.files_only, cancel);
    }
    DeleteScan { size_bytes, file_count, held_count, accessible: denied.is_empty(), files: top.to_vec() }
}

/// Executes a `delete` action for real.
pub fn execute(
    target: &DeleteTarget,
    rule_name: &str,
    guards: &CleanGuards,
    hooks: &Hooks,
    tick: &mut dyn FnMut(u64, u64),
) -> ActionResult {
    let resolved = resolve_action_files(target, guards);
    execute_files(&resolved.files, resolved.held, rule_name, guards, hooks, tick)
}

/// Files handed over at a time, so that there is something to say between them.
const AT_A_TIME: usize = 200;

/// How far a removal is, said often enough to watch and no more: at the start,
/// at the end, and between them when a moment has passed or a batch is done.
struct Steps<'a> {
    tick: &'a mut dyn FnMut(u64, u64),
    total: u64,
    said: Instant,
    last: Option<u64>,
}

impl Steps<'_> {
    fn at(&mut self, done: usize) {
        let done = (done as u64).min(self.total);
        if self.last == Some(done) {
            return;
        }
        if done == 0
            || done >= self.total
            || done.is_multiple_of(AT_A_TIME as u64)
            || self.said.elapsed() >= Duration::from_millis(100)
        {
            (self.said, self.last) = (Instant::now(), Some(done));
            (self.tick)(done, self.total);
        }
    }
}

/// The removal half of `execute`, for any action that has already worked out
/// *which* files (and which the guards held back): `delete` finds them from
/// paths, `deepscan` and Junk files by walking; all then take the same road: a
/// locked-file check, then the Recycle Bin, a real delete or Quarantine,
/// depending on `guards`.
pub fn execute_files(
    candidates: &[FoundFile],
    held: Vec<Held>,
    rule_name: &str,
    guards: &CleanGuards,
    hooks: &Hooks,
    tick: &mut dyn FnMut(u64, u64),
) -> ActionResult {
    // Every file is a lock check, then a removal.
    let found = candidates.len();
    let mut steps = Steps { tick, total: 2 * found as u64, said: Instant::now(), last: None };
    let mut accessible: Vec<&FoundFile> = Vec::new();
    // Seeded with what the guards refused, each carrying its own reason: the only
    // way a person discovers that their own exclusion is what held a file back.
    let mut skipped = held;
    // Files handed to Windows to delete at the next restart.
    let mut scheduled = Vec::new();
    // Set after the first scheduling failure that looks like missing administrator
    // rights: the rest would fail the same way, slowly, so they are skipped with
    // the same honest reason.
    let mut schedule_blocked: Option<String> = None;

    for (i, file) in candidates.iter().enumerate() {
        steps.at(i);
        let Some(lock) = (hooks.lock)(&file.path) else {
            accessible.push(file);
            continue;
        };
        if guards.delete_locked_on_restart && lock.is_lock_like() && hooks.delete_guard.reason(&file.path).is_none() {
            if schedule_blocked.is_none() {
                match (hooks.schedule)(&file.path) {
                    Ok(()) => {
                        scheduled.push(file.path.clone());
                        continue;
                    }
                    Err(e) => {
                        let message = e.to_string();
                        let lower = message.to_lowercase();
                        schedule_blocked = Some(
                            if ["denied", "administrator", "privilege", "permission"].iter().any(|w| lower.contains(w))
                            {
                                "needs administrator".to_owned()
                            } else if message.is_empty() {
                                "failed".to_owned()
                            } else {
                                message
                            },
                        );
                    }
                }
            }
            skipped.push(Held {
                path: file.path.clone(),
                reason: format!(
                    "locked, and could not be scheduled for deletion at restart ({})",
                    schedule_blocked.as_deref().unwrap_or("failed")
                ),
            });
            continue;
        }
        skipped.push(Held { path: file.path.clone(), reason: "locked or inaccessible".to_owned() });
    }

    let mut result = ActionResult { scheduled_for_restart: scheduled, ..ActionResult::default() };
    // What is not going to be removed is already dealt with.
    let settled = 2 * found - accessible.len();
    steps.at(settled);
    if accessible.is_empty() {
        result.skipped = skipped;
        return result;
    }

    // "Delete now": the same guards have already run (exclusions, recency, locked
    // files); what is left is removed through the one delete implementation the
    // uninstall flow's "Delete permanently" also uses. `auto_quarantine` is not
    // consulted: it chooses between Quarantine and the Recycle Bin, and this is neither.
    if guards.removal == Removal::Delete {
        delete_permanently(&accessible, &mut skipped, guards, hooks, &mut result, &mut |gone| steps.at(settled + gone));
    } else if !guards.auto_quarantine {
        // Off means the Recycle Bin rather than Prune's own Quarantine, and the bin is
        // the right alternative: the person gets the space back from somewhere they
        // already know how to empty.
        let size_of: std::collections::HashMap<&str, u64> =
            candidates.iter().map(|f| (f.path.as_str(), f.size_bytes)).collect();
        let paths: Vec<String> = accessible.iter().map(|f| f.path.clone()).collect();
        for (i, some) in paths.chunks(AT_A_TIME).enumerate() {
            let outcome = (hooks.recycle)(some);
            for path in outcome.failed {
                skipped.push(Held {
                    path,
                    reason: match &outcome.error {
                        Some(e) => format!("could not be recycled: {e}"),
                        None => "could not be recycled".to_owned(),
                    },
                });
            }
            // Summed from what actually went, not from what was asked for.
            let went = outcome.recycled.iter().map(|p| size_of.get(p.as_str()).copied().unwrap_or(0));
            result.moved_bytes += went.sum::<u64>();
            steps.at(settled + i * AT_A_TIME + some.len());
        }
        result.recycled = true;
    } else {
        let paths: Vec<String> = accessible.iter().map(|f| f.path.clone()).collect();
        let manifest = hooks.store.quarantine_and_delete_watched(
            &format!("Deep Clean: {rule_name}"),
            &paths,
            &[],
            &QuarantineOptions::default(),
            &mut |moved| steps.at(settled + moved),
        );
        // A file Quarantine could not move is reported, never silently missing from
        // both lists (3.x ignores the manifest's failed list here).
        for FailedFile { path, reason } in &manifest.failed_files {
            skipped.push(Held { path: path.clone(), reason: reason.clone() });
        }
        if !manifest.files.is_empty() {
            result.moved_bytes =
                manifest.total_size_bytes.unwrap_or_else(|| manifest.files.iter().map(|f| f.size_bytes).sum());
            result.quarantine_batch = Some(manifest.batch_dir.clone());
        }
    }
    steps.at(2 * found);
    result.skipped = skipped;
    result
}

/// What may never be deleted outright by a Deep Clean rule, whatever it matched
/// (a whole drive, a relative or climbing path, a profile folder, Prune's own
/// Quarantine), then the removal itself. `overwrite_passes` is 0 unless
/// "Overwrite files before deleting" is on, and applies only here, where the file
/// is destroyed: Quarantine and the Recycle Bin keep the file, and overwriting it
/// first would wreck the copy the person is being promised they can get back.
fn delete_permanently(
    accessible: &[&FoundFile],
    skipped: &mut Vec<Held>,
    guards: &CleanGuards,
    hooks: &Hooks,
    result: &mut ActionResult,
    gone: &mut dyn FnMut(usize),
) {
    let mut allowed = Vec::new();
    for file in accessible {
        match hooks.delete_guard.reason(&file.path) {
            Some(reason) => skipped.push(Held { path: file.path.clone(), reason: reason.to_owned() }),
            None => allowed.push(Candidate {
                path: file.path.clone(),
                size_bytes: file.size_bytes,
                is_directory: false,
                file_count: 1,
            }),
        }
    }
    for (i, some) in allowed.chunks(AT_A_TIME).enumerate() {
        let (removed, failed) = (hooks.remove)(some, guards.overwrite_passes);
        for FailedFile { path, reason } in failed {
            skipped.push(Held { path, reason });
        }
        // Summed from what was actually removed, not from what was asked for.
        result.freed_bytes += removed.iter().map(|f| f.size_bytes).sum::<u64>();
        gone(i * AT_A_TIME + some.len());
    }
}
