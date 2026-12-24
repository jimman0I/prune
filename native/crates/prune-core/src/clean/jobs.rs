//! Deep Clean away from the window (3.x `lib/cleanJobs.js`, `cleanWorkerHost.js`
//! and `services/elevatedClean.js`).
//!
//! A scan or a clean walks and deletes with blocking calls, and a cache folder
//! can hold hundreds of thousands of files, so each runs on its own thread and
//! reports [`Event`]s in the order they happen, ending with exactly one of
//! `ScanDone`, `CleanDone` or `Error`. What was freed is added to the lifetime
//! total before that end is told, however the job ended.
use std::collections::HashSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::Path;
use std::thread::JoinHandle;

use serde::Deserialize;
use serde_json::{Value, json};

use super::actions::Hooks;
use super::cancel::Cancel;
use super::engine::{Event, RuleResult, execute_rules, execute_rules_progressively, scan_rules_progressively};
use super::guards::CleanGuards;
use super::junk::{self, Context, JunkFile, JunkProgress, JunkRemoval, JunkScan, Prepared, RefusedRoot};
use super::junk_patterns::JunkPattern;
use super::path_guard::PathGuard;
use super::rules::{Rule, RuleError, load_all, load_builtin};
use super::shred_tool::{self, ShredReport};
use super::user_rules::load_user_rules;
use crate::programs::loader::panic_message;
use crate::removal::limits::LimitsOutcome;
use crate::removal::quarantine::Store;
use crate::removal::shred::ShredProgress;
use crate::uninstall::elevate::{self, ElevatedRequest, Elevation};
use crate::uninstall::options::UninstallOptions;

/// Where a job gets what it needs from the machine.
pub struct Env {
    /// The Quarantine, and beside it the file the lifetime total is kept in.
    pub store: Store,
    pub rules: Box<dyn Fn() -> Result<Vec<Rule>, RuleError> + Send>,
    /// Lower-case names of the installed programs.
    pub installed_names: Box<dyn Fn() -> HashSet<String> + Send>,
}

fn installed_names() -> HashSet<String> {
    crate::programs::registry::list_installed_programs().into_iter().map(|p| p.name.to_lowercase()).collect()
}

impl Env {
    pub fn system() -> Env {
        Env {
            store: Store::system(),
            rules: Box::new(|| load_all(load_user_rules())),
            installed_names: Box::new(installed_names),
        }
    }
}

/// A running job.
pub struct JobHandle {
    cancel: Cancel,
    thread: Option<JoinHandle<()>>,
}

impl JobHandle {
    /// Asks the job to stop: a scan between rules (or inside a profile walk), a
    /// clean between rules. It still ends with its `done`.
    pub fn stop(&self) {
        self.cancel.cancel();
    }
    pub fn is_finished(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }
    /// Waits for the job to end.
    pub fn join(mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

type Emit<'a> = dyn FnMut(&Event) + 'a;

/// Runs `body` on a thread of its own and tells `sink` how it ended. A panic,
/// whether in the job or in `sink`, is an error event, never a screen left
/// waiting.
fn launch<E: 'static>(
    mut sink: impl FnMut(E) + Send + 'static,
    failed: fn(String) -> E,
    body: impl FnOnce(&Cancel, &mut dyn FnMut(E)) -> Result<E, String> + Send + 'static,
) -> JobHandle {
    let cancel = Cancel::new();
    let stop = cancel.clone();
    let thread = std::thread::spawn(move || {
        #[cfg(windows)]
        let _mta = crate::programs::loader::KeepMta::hold();
        let last = match catch_unwind(AssertUnwindSafe(|| body(&stop, &mut sink))) {
            Ok(Ok(done)) => done,
            Ok(Err(why)) => failed(why),
            Err(payload) => failed(panic_message(payload.as_ref())),
        };
        // A sink that panics on the last word has nobody left to tell.
        let _ = catch_unwind(AssertUnwindSafe(|| sink(last)));
    });
    JobHandle { cancel, thread: Some(thread) }
}

/// A Deep Clean job: what was freed is added up from the rules as they report,
/// so a clean that fails partway still counts what the earlier ones deleted.
fn spawn(
    stats: std::path::PathBuf,
    sink: impl FnMut(Event) + Send + 'static,
    body: impl FnOnce(&Cancel, &mut Emit) -> Result<Event, String> + Send + 'static,
) -> JobHandle {
    launch(sink, Event::Error, move |cancel, emit| {
        let mut freed = 0u64;
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            body(cancel, &mut |event| {
                if let Event::Cleaned { result, .. } = event {
                    freed += result.freed_bytes;
                }
                emit(event.clone());
            })
        }));
        record(&stats, freed);
        outcome.unwrap_or_else(|payload| std::panic::resume_unwind(payload))
    })
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

fn record(stats: &Path, bytes: u64) {
    crate::stats::record_freed_in(stats, bytes, now_ms());
}

/// Measures every rule.
pub fn start_scan(guards: CleanGuards, sink: impl FnMut(Event) + Send + 'static) -> JobHandle {
    start_scan_in(Env::system(), guards, sink)
}

pub fn start_scan_in(env: Env, mut guards: CleanGuards, sink: impl FnMut(Event) + Send + 'static) -> JobHandle {
    spawn(env.store.stats.clone(), sink, move |cancel, emit| {
        let rules = (env.rules)().map_err(|e| e.to_string())?;
        // Once per scan, not once per rule.
        guards.installed_program_names = (env.installed_names)();
        let summary = scan_rules_progressively(&rules, &guards, cancel, emit).map_err(|e| e.to_string())?;
        Ok(Event::ScanDone(summary))
    })
}

/// Cleans the rules named by `ids`.
pub fn start_clean(ids: Vec<String>, guards: CleanGuards, sink: impl FnMut(Event) + Send + 'static) -> JobHandle {
    start_clean_in(Env::system(), ids, guards, sink)
}

pub fn start_clean_in(
    env: Env,
    ids: Vec<String>,
    guards: CleanGuards,
    sink: impl FnMut(Event) + Send + 'static,
) -> JobHandle {
    spawn(env.store.stats.clone(), sink, move |cancel, emit| {
        let rules = (env.rules)().map_err(|e| e.to_string())?;
        let hooks = Hooks::new(&env.store);
        let summary = execute_rules_progressively(&rules, &ids, &guards, &hooks, cancel, emit);
        Ok(Event::CleanDone(summary))
    })
}

// ----------------------------------------------------------------- junk files

/// What a Junk files job reports.
#[derive(Debug, Clone, PartialEq)]
pub enum JunkEvent {
    /// The roots that will be walked, and those that cannot be.
    Start(Prepared),
    Files(Vec<JunkFile>),
    Progress(JunkProgress),
    ScanDone(JunkScan),
    /// Nothing to do: `noPatterns`, or `noUsableRoots` with why for each.
    Nothing {
        reason: &'static str,
        refused: Vec<RefusedRoot>,
    },
    /// The removal's answer, and what keeping Quarantine within its limits
    /// purged afterwards.
    Removed(Box<JunkRemoval>, Option<Box<LimitsOutcome>>),
    Error(String),
}

/// Builds where-not-to-look, on the job's thread: reading the installed programs
/// takes a moment.
pub type MakeContext = Box<dyn FnOnce(&CleanGuards) -> Context + Send>;

fn system_context() -> MakeContext {
    Box::new(|guards| Context::system(guards, &crate::programs::registry::list_installed_programs()))
}

/// Looks for junk files on the drives and folders in `roots`.
pub fn start_junk_scan(
    roots: Vec<String>,
    patterns: Vec<JunkPattern>,
    guards: CleanGuards,
    sink: impl FnMut(JunkEvent) + Send + 'static,
) -> JobHandle {
    start_junk_scan_in(system_context(), roots, patterns, guards, sink)
}

pub fn start_junk_scan_in(
    context: MakeContext,
    roots: Vec<String>,
    patterns: Vec<JunkPattern>,
    guards: CleanGuards,
    sink: impl FnMut(JunkEvent) + Send + 'static,
) -> JobHandle {
    launch(sink, JunkEvent::Error, move |cancel, emit| {
        let ctx = context(&guards);
        let prepared = junk::prepare_roots(&roots, &ctx);
        if !patterns.iter().any(|p| p.enabled) {
            return Ok(JunkEvent::Nothing { reason: "noPatterns", refused: prepared.refused });
        }
        if prepared.roots.is_empty() {
            return Ok(JunkEvent::Nothing { reason: "noUsableRoots", refused: prepared.refused });
        }
        emit(JunkEvent::Start(prepared.clone()));
        // The two callbacks cannot both hold `emit`.
        let emit = std::cell::RefCell::new(emit);
        let found = junk::scan(
            &prepared.roots,
            &patterns,
            &ctx,
            junk::JUNK_LIMITS,
            cancel,
            &mut |files| (emit.borrow_mut())(JunkEvent::Files(files)),
            &mut |progress| (emit.borrow_mut())(JunkEvent::Progress(progress)),
        );
        Ok(JunkEvent::ScanDone(found))
    })
}

/// Removes the ticked files of a scan. There is no stopping it: a batch half
/// moved into Quarantine is worse than a finished one.
pub fn start_junk_remove(
    paths: Vec<String>,
    patterns: Vec<JunkPattern>,
    guards: CleanGuards,
    limits: UninstallOptions,
    sink: impl FnMut(JunkEvent) + Send + 'static,
) -> JobHandle {
    start_junk_remove_in(Store::system(), system_context(), paths, patterns, guards, limits, sink)
}

pub fn start_junk_remove_in(
    store: Store,
    context: MakeContext,
    paths: Vec<String>,
    patterns: Vec<JunkPattern>,
    guards: CleanGuards,
    limits: UninstallOptions,
    sink: impl FnMut(JunkEvent) + Send + 'static,
) -> JobHandle {
    launch(sink, JunkEvent::Error, move |_, _| {
        if paths.is_empty() || paths.len() > junk::MAX_REMOVE_PATHS {
            return Err(format!("Choose between 1 and {} files to remove.", junk::MAX_REMOVE_PATHS));
        }
        let ctx = context(&guards);
        let removal = junk::remove(&paths, &patterns, &ctx, &guards, &Hooks::new(&store));
        record(&store.stats, removal.freed_bytes);
        // Quarantine grew, so it may now be over a limit the person set.
        let purged = removal
            .result
            .quarantine_batch
            .is_some()
            .then(|| Box::new(crate::removal::limits::enforce(&store, &limits, now_ms())));
        Ok(JunkEvent::Removed(Box::new(removal), purged))
    })
}

// --------------------------------------------------------------------- shred

/// What a shred reports, ending with `Done` or `Error`.
#[derive(Debug, Clone, PartialEq)]
pub enum ShredEvent {
    Progress(ShredProgress),
    Done(Box<ShredReport>),
    Error(String),
}

/// A folder of a hundred thousand small files is not a hundred thousand
/// redraws: progress is told this often, and `Done` has the exact totals.
const SHRED_PROGRESS_EVERY: std::time::Duration = std::time::Duration::from_millis(50);

/// Overwrites and deletes the chosen files and folders. Only ever from the red
/// button on a preview of exactly these paths.
pub fn start_shred(
    paths: Vec<String>,
    passes: u32,
    guards: CleanGuards,
    sink: impl FnMut(ShredEvent) + Send + 'static,
) -> JobHandle {
    start_shred_in(crate::data_dirs::stats_file(), PathGuard::from_env(), paths, passes, guards, sink)
}

pub fn start_shred_in(
    stats: std::path::PathBuf,
    places: PathGuard,
    paths: Vec<String>,
    passes: u32,
    guards: CleanGuards,
    sink: impl FnMut(ShredEvent) + Send + 'static,
) -> JobHandle {
    launch(sink, ShredEvent::Error, move |cancel, emit| {
        // What is destroyed is counted even if the job ends badly.
        let mut freed = 0;
        let mut told: Option<std::time::Instant> = None;
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            shred_tool::shred(&paths, passes, &guards, &places, cancel, &mut |p| {
                freed = p.bytes;
                if told.is_none_or(|t| t.elapsed() >= SHRED_PROGRESS_EVERY) {
                    told = Some(std::time::Instant::now());
                    emit(ShredEvent::Progress(p));
                }
            })
        }));
        record(&stats, freed);
        let report = outcome.unwrap_or_else(|payload| std::panic::resume_unwind(payload))?;
        Ok(ShredEvent::Done(Box::new(report)))
    })
}

// --------------------------------------------------------------- as administrator

/// How "Clean as administrator" ended.
#[derive(Debug, Clone, PartialEq)]
pub enum ElevatedClean {
    Done {
        freed_bytes: u64,
        moved_bytes: u64,
        results: Vec<RuleResult>,
    },
    /// The prompt was declined: an ordinary outcome.
    Cancelled,
    Failed(String),
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Answer {
    freed_bytes: u64,
    moved_bytes: u64,
    results: Vec<RuleResult>,
}

/// Cleans the rules a scan could not look into (Prefetch, the Defender and
/// component logs) from a copy of Prune that has administrator rights, under the
/// same guards. Raises a UAC prompt: only ever from a button the person pressed.
/// Blocks until that copy answers, so call it from a worker thread.
pub fn clean_elevated(ids: &[String], guards: &CleanGuards) -> ElevatedClean {
    let own = match load_builtin() {
        Ok(rules) => elevatable(ids, &rules),
        Err(e) => return ElevatedClean::Failed(e.to_string()),
    };
    if own.is_empty() && !ids.is_empty() {
        return ElevatedClean::Failed("Only Prune's own rules can be cleaned as administrator.".into());
    }
    clean_elevated_with(&own, guards, &crate::data_dirs::stats_file(), elevate::run)
}

/// Which of these the elevated copy can be asked for: Prune's own rules. The
/// person's and imported rules live in files that anyone on the account can
/// change, so nothing that runs as administrator reads them; and it would refuse
/// the whole request over one id it does not know.
pub fn elevatable(ids: &[String], own: &[Rule]) -> Vec<String> {
    ids.iter().filter(|id| own.iter().any(|r| &r.id == *id)).cloned().collect()
}

/// [`clean_elevated`] with the elevation replaced.
pub fn clean_elevated_with(
    ids: &[String],
    guards: &CleanGuards,
    stats: &Path,
    run: impl FnOnce(&ElevatedRequest) -> Result<Value, Elevation>,
) -> ElevatedClean {
    if ids.is_empty() {
        return ElevatedClean::Failed("No rules were given to clean.".into());
    }
    let request = ElevatedRequest::Clean { rule_ids: ids.to_vec(), guards: Box::new(guards.clone()) };
    match run(&request) {
        Ok(value) => match serde_json::from_value::<Answer>(value) {
            Ok(answer) => {
                // The elevated copy does not count it: it does not know where
                // this one keeps its data.
                record(stats, answer.freed_bytes);
                ElevatedClean::Done {
                    freed_bytes: answer.freed_bytes,
                    moved_bytes: answer.moved_bytes,
                    results: answer.results,
                }
            }
            Err(e) => ElevatedClean::Failed(format!("The elevated step's answer could not be read: {e}")),
        },
        Err(Elevation::Cancelled) => ElevatedClean::Cancelled,
        Err(Elevation::Failed(why)) => ElevatedClean::Failed(why),
    }
}

/// The elevated copy's side. It rebuilds Prune's own rules (never the person's
/// or imported ones, whose files can be edited without administrator rights) and takes only ids
/// from the request, so nothing it is sent can name a path or a command; an id
/// it does not know refuses the lot, before anything is touched.
pub fn run_elevated_request(
    ids: &[String],
    guards: &CleanGuards,
    rules: &[Rule],
    hooks: &Hooks,
) -> Result<Value, String> {
    if let Some(unknown) = ids.iter().find(|id| rules.iter().all(|r| &r.id != *id)) {
        return Err(format!("Unknown rule id \"{unknown}\""));
    }
    let (freed, moved, results) = execute_rules(rules, ids, guards, hooks);
    Ok(json!({ "freedBytes": freed, "movedBytes": moved, "results": results }))
}
