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
use super::rules::{Rule, RuleError, load_builtin};
use crate::programs::loader::panic_message;
use crate::removal::quarantine::Store;
use crate::uninstall::elevate::{self, ElevatedRequest, Elevation};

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
        Env { store: Store::system(), rules: Box::new(load_builtin), installed_names: Box::new(installed_names) }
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
/// whether in the job or in `sink`, is an `Error` event, never a screen left
/// waiting.
fn spawn(
    stats: std::path::PathBuf,
    mut sink: impl FnMut(Event) + Send + 'static,
    body: impl FnOnce(&Cancel, &mut Emit) -> Result<Event, String> + Send + 'static,
) -> JobHandle {
    let cancel = Cancel::new();
    let stop = cancel.clone();
    let thread = std::thread::spawn(move || {
        #[cfg(windows)]
        let _mta = crate::programs::loader::KeepMta::hold();
        // Added up from the rules as they report: a clean that fails partway has
        // still deleted what the earlier ones say it did.
        let mut freed = 0u64;
        let outcome = catch_unwind(AssertUnwindSafe(|| {
            body(&stop, &mut |event| {
                if let Event::Cleaned { result, .. } = event {
                    freed += result.freed_bytes;
                }
                sink(event.clone());
            })
        }));
        record(&stats, freed);
        let last = match outcome {
            Ok(Ok(done)) => done,
            Ok(Err(why)) => Event::Error(why),
            Err(payload) => Event::Error(panic_message(payload.as_ref())),
        };
        // A sink that panics on the last word has nobody left to tell.
        let _ = catch_unwind(AssertUnwindSafe(|| sink(last)));
    });
    JobHandle { cancel, thread: Some(thread) }
}

fn record(stats: &Path, bytes: u64) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
    crate::stats::record_freed_in(stats, bytes, now);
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
    clean_elevated_with(ids, guards, &crate::data_dirs::stats_file(), elevate::run)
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

/// The elevated copy's side. It rebuilds the rules itself and takes only ids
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
