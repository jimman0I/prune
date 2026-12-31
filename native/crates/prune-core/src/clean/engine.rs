//! The rule engine (3.x `cleanerRules.js`): measures a rule without touching
//! anything, or carries it out, by handing each of its actions to the module for
//! that kind and adding up what they say.
//!
//! **Preview equals clean.** A scan and a clean expand the same paths and apply
//! the same guards, so what the preview counts is what the clean takes.
//!
//! **Freed and moved are never added together** (see [`ActionResult`]).
//!
//! The progressive forms hand each rule over as soon as it is known and can be
//! stopped between rules. A scan that is stopped drops the rule it was in (a
//! partial figure must not look like a measurement); a clean finishes it (a
//! half-moved batch is worse), though a profile walk or a free-space wipe inside
//! it stops at once, having deleted nothing or put its filler back.
use std::collections::{HashMap, HashSet};
use std::fmt;
use std::io::ErrorKind;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use super::actions::deepscan::{self, DeepTarget, Watch};
use super::actions::delete::{self, DeleteTarget};
use super::actions::shell::{self, ShellTarget};
use super::actions::winreg::{self, RegTarget};
use super::actions::{ActionResult, Hooks, browser, cookie, json, recycle_bin, sqlite, wipe};
use super::cancel::Cancel;
use super::expand::expand_path;
use super::glob::resolve_action_paths;
use super::guards::{CleanGuards, Held};
use super::rules::{Action, Rule};
use super::steam;
use super::top_files::{FILE_LIST_LIMIT, TopFile, merge_top_files};
use crate::riot_hours;

/// What one rule would take.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RuleScan {
    pub id: String,
    /// `None` is "nothing to measure" (a command, a wipe), which is not zero.
    pub size_bytes: Option<u64>,
    pub file_count: Option<u64>,
    /// Files the guards are leaving alone.
    pub held_count: u64,
    /// There is something on this PC for the rule to work on.
    pub present: bool,
    /// `false`: a folder is there but Windows would not list it (needs administrator).
    pub accessible: bool,
    /// The biggest files a clean would take, for rules that take files.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub files: Option<Vec<TopFile>>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub files_listed: bool,
    /// Why a profile walk stopped short, when it did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub incomplete: Option<String>,
}

/// What carrying one rule out did. A field is only set when an action of that
/// kind was part of the rule.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct RuleResult {
    pub id: String,
    pub freed_bytes: u64,
    pub moved_bytes: u64,
    pub skipped: Vec<Held>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registry_keys_removed: Option<u64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub vacuumed: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub edited: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub wiped: Option<wipe::Wiped>,
    /// Locked files Windows will delete at the next restart.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_for_restart: Option<u64>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub recycled: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quarantine_batch: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub ran_command: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl RuleResult {
    fn take(&mut self, done: ActionResult) {
        self.freed_bytes += done.freed_bytes;
        self.moved_bytes += done.moved_bytes;
        self.skipped.extend(done.skipped);
        let scheduled = done.scheduled_for_restart.len() as u64;
        if scheduled > 0 {
            *self.scheduled_for_restart.get_or_insert(0) += scheduled;
        }
        self.recycled |= done.recycled;
        self.ran_command |= done.ran_command;
        if done.quarantine_batch.is_some() {
            self.quarantine_batch = done.quarantine_batch;
        }
        if done.error.is_some() {
            self.error = done.error;
        }
    }
}

/// Where a rule that takes a while has got to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RuleProgress {
    /// A search of the whole profile.
    Walk(deepscan::Progress),
    /// The free-space wipe.
    Wipe(wipe::Progress),
    /// Files being checked and then removed: `done` of `total` steps, two to a
    /// file.
    Remove { done: u64, total: u64 },
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ScanSummary {
    pub aborted: bool,
    pub total: usize,
    pub scanned: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExecSummary {
    pub aborted: bool,
    pub total: usize,
    pub executed: usize,
    pub freed_bytes: u64,
    pub moved_bytes: u64,
    pub results: Vec<RuleResult>,
}

/// What a running scan or clean tells the screen (3.x's five streams). The
/// engine sends `Start`, the rules and their progress; the job around it sends
/// how it ended.
#[derive(Debug, Clone)]
pub enum Event {
    Start { total: usize },
    Scanned(Box<RuleScan>),
    Cleaned { name: Option<String>, category: Option<String>, result: Box<RuleResult> },
    Progress { id: String, progress: RuleProgress },
    ScanDone(ScanSummary),
    CleanDone(ExecSummary),
    Error(String),
}

/// A rule that cannot be measured: how it was written is wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanError {
    pub id: String,
    pub message: String,
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.id, self.message)
    }
}

impl std::error::Error for ScanError {}

/// Whether a launcher's rule names a program that is not installed (ignoring
/// case on both sides). Its placeholder folder must never read as an install.
fn program_missing(rule: &Rule, guards: &CleanGuards) -> bool {
    rule.requires_program.as_deref().is_some_and(|required| {
        // Riot writes its name with a space after it.
        let required = required.trim().to_lowercase();
        !guards.installed_program_names.iter().any(|name| name.trim().to_lowercase() == required)
    })
}

/// Windows only answers "access denied" for something that is there to deny.
fn exists_or_denied(path: &str) -> bool {
    match std::fs::metadata(path) {
        Ok(_) => true,
        Err(e) => e.kind() == ErrorKind::PermissionDenied,
    }
}

fn path_is_there(raw: &str) -> bool {
    resolve_action_paths(&expand_path(raw)).iter().any(|p| exists_or_denied(p))
}

/// The single path of an action that edits one file.
fn file_of(action: &Action) -> Option<&str> {
    match action {
        Action::SqliteVacuum { path }
        | Action::Json { path, .. }
        | Action::Cookie { path }
        | Action::ChromeAutofill { path }
        | Action::ChromeKeywords { path }
        | Action::ChromeHistory { path }
        | Action::MozillaUrlHistory { path }
        | Action::MozillaFavicons { path } => Some(path),
        _ => None,
    }
}

/// Whether there is anything for a rule to work on, without measuring it: what
/// the list shows before a scan. A command, a registry key, a profile search and
/// the wipe cannot be answered from the filesystem and count as there.
pub fn rule_paths_exist(rule: &Rule, guards: &CleanGuards) -> bool {
    // A command is always applicable, whatever it names.
    if matches!(rule.actions.as_slice(), [Action::Shell { .. }]) {
        return true;
    }
    if program_missing(rule, guards) {
        return false;
    }
    rule.actions.iter().any(|action| match action {
        Action::Shell { .. } | Action::Winreg { .. } | Action::Deepscan { .. } | Action::WipeFreespace => true,
        // Every account has a bin.
        Action::RecycleBinEmpty => true,
        Action::Delete { paths, .. } => {
            steam::expand_all(paths).iter().any(|p| resolve_action_paths(p).iter().any(|found| exists_or_denied(found)))
        }
        other => file_of(other).is_some_and(path_is_there),
    })
}

/// Sends a walk's progress on, tagged with its rule.
struct Relay<'a> {
    id: &'a str,
    on_event: &'a mut dyn FnMut(&Event),
}

impl Watch for Relay<'_> {
    fn on_progress(&mut self, progress: deepscan::Progress) {
        (self.on_event)(&Event::Progress { id: self.id.to_owned(), progress: RuleProgress::Walk(progress) });
    }
    fn on_removing(&mut self, done: u64, total: u64) {
        let progress = RuleProgress::Remove { done, total };
        (self.on_event)(&Event::Progress { id: self.id.to_owned(), progress });
    }
}

fn deep_target(root: &str, patterns: &[String]) -> Result<DeepTarget, String> {
    DeepTarget::new(&expand_path(root), patterns).map_err(|e| e.to_string())
}

fn add(total: &mut Option<u64>, more: u64) {
    *total.get_or_insert(0) += more;
}

/// The searches by file name of a set of rules: those that look through the
/// same folder are walked together, once, when the first of them is reached.
pub struct Walks<'a> {
    rules: &'a [Rule],
    /// By rule and action, until that rule takes it.
    found: HashMap<(String, usize), deepscan::FindResult>,
}

impl<'a> Walks<'a> {
    pub fn of(rules: &'a [Rule]) -> Walks<'a> {
        Walks { rules, found: HashMap::new() }
    }

    fn take(
        &mut self,
        rule: &Rule,
        at: usize,
        target: DeepTarget,
        guards: &CleanGuards,
        cancel: &Cancel,
        on_event: &mut dyn FnMut(&Event),
    ) -> deepscan::FindResult {
        let wanted = (rule.id.clone(), at);
        if let Some(found) = self.found.remove(&wanted) {
            return found;
        }
        let root = target.expanded_root.clone();
        let (mut keys, mut targets) = (vec![wanted.clone()], vec![target]);
        for other in self.rules.iter().filter(|r| r.id != rule.id && !program_missing(r, guards)) {
            for (at, action) in other.actions.iter().enumerate() {
                if let Action::Deepscan { root: theirs, patterns } = action
                    && expand_path(theirs) == root
                    // A pattern nobody can read is that rule's error to report.
                    && let Ok(target) = deep_target(theirs, patterns)
                {
                    keys.push((other.id.clone(), at));
                    targets.push(target);
                }
            }
        }
        let found =
            deepscan::find_many(&targets, &guards.exclude_folders, cancel, &mut Relay { id: &rule.id, on_event });
        self.found.extend(keys.into_iter().zip(found));
        self.found.remove(&wanted).unwrap_or_default()
    }
}

/// What one rule would take, touching nothing. `None` when it was stopped.
pub fn scan_rule(
    rule: &Rule,
    guards: &CleanGuards,
    cancel: &Cancel,
    on_event: &mut dyn FnMut(&Event),
) -> Result<Option<RuleScan>, ScanError> {
    scan_rule_sharing(rule, guards, cancel, on_event, &mut Walks::of(&[]))
}

/// [`scan_rule`] for one rule of many, so that their walks are shared.
pub fn scan_rule_sharing(
    rule: &Rule,
    guards: &CleanGuards,
    cancel: &Cancel,
    on_event: &mut dyn FnMut(&Event),
    walks: &mut Walks,
) -> Result<Option<RuleScan>, ScanError> {
    let mut scan = RuleScan { id: rule.id.clone(), accessible: true, ..RuleScan::default() };
    // Before anything else is looked at.
    if program_missing(rule, guards) {
        (scan.size_bytes, scan.file_count) = (Some(0), Some(0));
        return Ok(Some(scan));
    }
    let failed = |message: String| ScanError { id: rule.id.clone(), message };
    let mut lists: Vec<Vec<TopFile>> = Vec::new();
    // What each delete action names, resolved up front: two of them can name the
    // same files, which a clean takes once and so a preview counts once.
    let mut matches: Vec<Vec<String>> = rule
        .actions
        .iter()
        .map(|action| match action {
            Action::Delete { paths, .. } => delete::matches_of(&steam::expand_all(paths)),
            _ => Vec::new(),
        })
        .collect();
    let mut counted = delete::overlaps(matches.iter().flatten()).then(HashSet::new);
    for (at, action) in rule.actions.iter().enumerate() {
        if cancel.is_cancelled() {
            return Ok(None);
        }
        match action {
            // Nothing to size, and nothing to claim: the figures stay `None`.
            Action::Shell { .. } | Action::WipeFreespace => scan.present = true,
            Action::RecycleBinEmpty => {
                let bin = recycle_bin::measure(&recycle_bin::own_folders());
                add(&mut scan.size_bytes, bin.size_bytes);
                add(&mut scan.file_count, bin.items.len() as u64);
                scan.present = true;
            }
            Action::Delete { paths, exclude_names, files_only, user_defined } => {
                let expanded = steam::expand_all(paths);
                let target = DeleteTarget {
                    expanded_paths: &expanded,
                    exclude_names,
                    files_only: *files_only,
                    user_defined: *user_defined,
                };
                let found =
                    delete::scan_matches(&target, &std::mem::take(&mut matches[at]), guards, cancel, counted.as_mut());
                add(&mut scan.size_bytes, found.size_bytes);
                add(&mut scan.file_count, found.file_count);
                scan.held_count += found.held_count;
                scan.accessible &= found.accessible;
                lists.push(found.files);
                scan.files_listed = true;
                scan.present |= paths.iter().any(|p| path_is_there(p));
            }
            Action::Deepscan { root, patterns } => {
                let target = deep_target(root, patterns).map_err(failed)?;
                let found = walks.take(rule, at, target, guards, cancel, on_event);
                let found = deepscan::measure(found, guards);
                add(&mut scan.size_bytes, found.size_bytes);
                add(&mut scan.file_count, found.file_count);
                scan.held_count += found.held_count;
                scan.accessible &= found.accessible;
                lists.push(found.files);
                scan.files_listed = true;
                scan.present = true;
                if let Some(why) = found.incomplete {
                    scan.incomplete = Some(why.as_str().to_owned());
                }
            }
            Action::Winreg { key, value } => {
                // Skipped once something is already there: each look costs a moment.
                if !scan.present {
                    scan.present = winreg::scan_present(&expand_path(key), value.as_deref());
                }
            }
            Action::SqliteVacuum { path } => {
                let found = sqlite::vacuum_scan(&expand_path(path));
                add(&mut scan.size_bytes, found.size_bytes);
                scan.present |= found.present;
            }
            Action::Json { path, address } => {
                for file in resolve_action_paths(&expand_path(path)) {
                    let found = json::scan(&file, address).map_err(|e| failed(e.to_string()))?;
                    add(&mut scan.size_bytes, found.size_bytes);
                    scan.present |= found.present;
                }
            }
            Action::Cookie { path } => {
                for file in resolve_action_paths(&expand_path(path)) {
                    let found = cookie::scan(&file);
                    add(&mut scan.size_bytes, found.size_bytes);
                    scan.present |= found.present;
                }
            }
            Action::ChromeAutofill { path }
            | Action::ChromeKeywords { path }
            | Action::ChromeHistory { path }
            | Action::MozillaUrlHistory { path }
            | Action::MozillaFavicons { path } => {
                for file in resolve_action_paths(&expand_path(path)) {
                    let found = browser::scan(&file);
                    add(&mut scan.size_bytes, found.size_bytes);
                    scan.present |= found.present;
                }
            }
        }
    }
    if cancel.is_cancelled() {
        return Ok(None);
    }
    if scan.files_listed {
        let slices: Vec<Option<&[TopFile]>> = lists.iter().map(|l| Some(l.as_slice())).collect();
        scan.files = Some(merge_top_files(&slices, FILE_LIST_LIMIT));
    }
    Ok(Some(scan))
}

/// The folders the League log rule clears.
fn league_logs(rule: &Rule) -> Vec<PathBuf> {
    rule.actions
        .iter()
        .flat_map(|action| match action {
            Action::Delete { paths, .. } => paths.as_slice(),
            _ => &[],
        })
        .map(|p| PathBuf::from(expand_path(p)))
        .collect()
}

/// Carries one rule out. A failure is `error` on the result, never a stop: the
/// other actions and rules carry on. `cancel` reaches only the profile walk and
/// the wipe, the two that can be stopped without leaving something half done.
pub fn execute_rule(
    rule: &Rule,
    guards: &CleanGuards,
    hooks: &Hooks,
    cancel: &Cancel,
    on_event: &mut dyn FnMut(&Event),
) -> RuleResult {
    let mut out = RuleResult { id: rule.id.clone(), ..RuleResult::default() };
    let name = rule.name.as_str();
    // The play time is in these logs and nowhere else on the PC.
    if rule.id == "league_of_legends_logs" {
        riot_hours::count(&league_logs(rule), false);
    }
    let mut registry = Vec::new();
    for action in &rule.actions {
        match action {
            Action::Shell { command } => out.take(shell::execute(&ShellTarget { command })),
            Action::RecycleBinEmpty => out.take(recycle_bin::execute(guards, hooks)),
            Action::Delete { paths, exclude_names, files_only, user_defined } => {
                let expanded = steam::expand_all(paths);
                let target = DeleteTarget {
                    expanded_paths: &expanded,
                    exclude_names,
                    files_only: *files_only,
                    user_defined: *user_defined,
                };
                out.take(delete::execute(&target, name, guards, hooks, &mut |done, total| {
                    let progress = RuleProgress::Remove { done, total };
                    on_event(&Event::Progress { id: rule.id.clone(), progress });
                }));
            }
            Action::Deepscan { root, patterns } => match deep_target(root, patterns) {
                Ok(target) => {
                    let mut relay = Relay { id: &rule.id, on_event };
                    out.take(deepscan::execute(&target, name, guards, hooks, cancel, &mut relay));
                }
                Err(why) => out.error = Some(why),
            },
            Action::WipeFreespace => {
                let wiped = (hooks.wipe)(guards, cancel, &mut |progress| {
                    on_event(&Event::Progress { id: rule.id.clone(), progress: RuleProgress::Wipe(*progress) });
                });
                match wiped {
                    Ok(wiped) => out.wiped = Some(wiped),
                    Err(why) => out.error = Some(why.to_string()),
                }
            }
            Action::Winreg { key, value } => {
                registry.push(RegTarget { key: expand_path(key), value: value.clone() });
            }
            Action::SqliteVacuum { path } => {
                out.take(sqlite::vacuum_execute(&expand_path(path), guards));
                out.vacuumed = true;
            }
            Action::Json { path, address } => {
                for file in resolve_action_paths(&expand_path(path)) {
                    match json::execute(&file, address, name, guards, hooks) {
                        Ok(done) => out.take(done),
                        Err(why) => out.error = Some(why.to_string()),
                    }
                    out.edited = true;
                }
            }
            Action::Cookie { path } => {
                for file in resolve_action_paths(&expand_path(path)) {
                    out.take(cookie::execute(&file, name, guards, hooks));
                }
            }
            Action::ChromeAutofill { path }
            | Action::ChromeKeywords { path }
            | Action::ChromeHistory { path }
            | Action::MozillaUrlHistory { path }
            | Action::MozillaFavicons { path } => {
                let clear = match action {
                    Action::ChromeAutofill { .. } => browser::chrome_autofill,
                    Action::ChromeKeywords { .. } => browser::chrome_keywords,
                    Action::ChromeHistory { .. } => browser::chrome_history,
                    Action::MozillaUrlHistory { .. } => browser::mozilla_url_history,
                    _ => browser::mozilla_favicons,
                };
                for file in resolve_action_paths(&expand_path(path)) {
                    out.take(clear(&file, name, guards, hooks));
                }
            }
        }
    }
    // All of a rule's registry targets go into one Quarantine batch.
    if !registry.is_empty() {
        let done = winreg::execute_all(&registry, name, hooks.store);
        out.registry_keys_removed = Some(done.registry_keys_removed);
        out.take(done);
    }
    out
}

/// Scans every rule, handing each over as soon as it is known.
pub fn scan_rules_progressively(
    rules: &[Rule],
    guards: &CleanGuards,
    cancel: &Cancel,
    on_event: &mut dyn FnMut(&Event),
) -> Result<ScanSummary, ScanError> {
    let mut summary = ScanSummary { total: rules.len(), ..ScanSummary::default() };
    on_event(&Event::Start { total: rules.len() });
    let mut walks = Walks::of(rules);
    for rule in rules {
        let scanned = match cancel.is_cancelled() {
            true => None,
            false => scan_rule_sharing(rule, guards, cancel, on_event, &mut walks)?,
        };
        let Some(scanned) = scanned else {
            summary.aborted = true;
            break;
        };
        on_event(&Event::Scanned(Box::new(scanned)));
        summary.scanned += 1;
    }
    Ok(summary)
}

/// Cleans the rules named by `ids`, handing each result over as it is known. An id
/// that is no rule is reported as an error entry.
///
/// In that order, but the Recycle Bin is emptied before anything else runs: with
/// "send to the Recycle Bin" chosen the other rules put files there on the promise
/// that they can be taken back out, and emptying it after them would break that.
pub fn execute_rules_progressively(
    rules: &[Rule],
    ids: &[String],
    guards: &CleanGuards,
    hooks: &Hooks,
    cancel: &Cancel,
    on_event: &mut dyn FnMut(&Event),
) -> ExecSummary {
    let mut summary = ExecSummary { total: ids.len(), ..ExecSummary::default() };
    on_event(&Event::Start { total: ids.len() });
    let empties_bin = |id: &&String| {
        rules.iter().any(|r| r.id == **id && r.actions.iter().any(|a| matches!(a, Action::RecycleBinEmpty)))
    };
    let (first, rest): (Vec<&String>, Vec<&String>) = ids.iter().partition(empties_bin);
    for id in first.into_iter().chain(rest) {
        if cancel.is_cancelled() {
            summary.aborted = true;
            break;
        }
        let rule = rules.iter().find(|r| &r.id == id);
        let result = match rule {
            Some(rule) => execute_rule(rule, guards, hooks, cancel, on_event),
            None => {
                RuleResult { id: id.clone(), error: Some(format!("Unknown rule id \"{id}\"")), ..RuleResult::default() }
            }
        };
        summary.freed_bytes += result.freed_bytes;
        summary.moved_bytes += result.moved_bytes;
        summary.executed += 1;
        on_event(&Event::Cleaned {
            name: rule.map(|r| r.name.clone()),
            category: rule.map(|r| r.category.clone()),
            result: Box::new(result.clone()),
        });
        summary.results.push(result);
    }
    summary
}

/// The one-shot form: freed, moved and each result.
pub fn execute_rules(
    rules: &[Rule],
    ids: &[String],
    guards: &CleanGuards,
    hooks: &Hooks,
) -> (u64, u64, Vec<RuleResult>) {
    let done = execute_rules_progressively(rules, ids, guards, hooks, &Cancel::never(), &mut |_| {});
    (done.freed_bytes, done.moved_bytes, done.results)
}
