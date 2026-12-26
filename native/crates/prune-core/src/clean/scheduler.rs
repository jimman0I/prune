//! The app's own runner for the scheduled scan or clean (3.x
//! `services/scheduleRunner.js`). It runs only while Prune is open, catches up
//! on a window that passed while it was not, and stands down while the Windows
//! task owns the schedule.
use std::path::PathBuf;
use std::sync::{Arc, Mutex, TryLockError, mpsc};
use std::thread::JoinHandle;
use std::time::Duration;

use serde_json::{Map, Value, json};

use super::actions::Hooks;
use super::cancel::Cancel;
use super::engine::{Event, execute_rules, scan_rules_progressively};
use super::guards::{CleanGuards, Removal};
use super::report;
use super::rules::{Action, Rule, load_all};
use super::schedule::{Due, LocalZone, Zone, due_run, schedule_of};
use super::user_rules::load_user_rules;
use crate::removal::quarantine::Store;
use crate::{data_dirs, settings, stats};

const CHECK_EVERY: Duration = Duration::from_secs(60);

/// The "always safe" set of the Scheduled safe clean module: temporary files
/// only. Nothing a program keeps for itself, no history and no logs.
pub const SAFE_RULES: [&str; 5] =
    ["user_temp", "windows_system_temp", "defender_temp", "winrar_temp", "windows_installer_orphans"];

/// What the scan found for one rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub id: String,
    pub recommended: bool,
    pub confirm_every_time: bool,
    pub present: bool,
    pub size_bytes: Option<u64>,
}

/// The engine, or a stand-in in a test.
pub trait Work: Send + Sync {
    fn measure(&self, guards: &CleanGuards) -> Result<Vec<Found>, String>;
    /// Cleans these rules; freed bytes, then moved bytes.
    fn clean(&self, ids: &[String], guards: &CleanGuards) -> Result<(u64, u64), String>;
}

/// The rules as a scheduled run measures them: without their searches of the
/// whole profile, which take minutes each and which no scheduled clean ticks by
/// itself. A rule that is only such a search is left out.
pub fn without_deep_scans(mut rules: Vec<Rule>) -> Vec<Rule> {
    for rule in &mut rules {
        rule.actions.retain(|a| !matches!(a, Action::Deepscan { .. }));
    }
    rules.retain(|r| !r.actions.is_empty());
    rules
}

/// The real engine over this PC.
pub struct SystemWork;

impl Work for SystemWork {
    fn measure(&self, guards: &CleanGuards) -> Result<Vec<Found>, String> {
        let rules = without_deep_scans(load_all(load_user_rules()).map_err(|e| e.to_string())?);
        let mut guards = guards.clone();
        guards.installed_program_names =
            crate::programs::registry::list_installed_programs().into_iter().map(|p| p.name.to_lowercase()).collect();
        let mut found = Vec::new();
        scan_rules_progressively(&rules, &guards, &Cancel::never(), &mut |event| {
            if let Event::Scanned(scan) = event
                && let Some(rule) = rules.iter().find(|r| r.id == scan.id)
            {
                found.push(Found {
                    id: scan.id.clone(),
                    recommended: rule.recommended,
                    confirm_every_time: rule.confirm_every_time,
                    present: scan.present,
                    size_bytes: scan.size_bytes,
                });
            }
        })
        .map_err(|e| e.to_string())?;
        Ok(found)
    }

    fn clean(&self, ids: &[String], guards: &CleanGuards) -> Result<(u64, u64), String> {
        let rules = load_all(load_user_rules()).map_err(|e| e.to_string())?;
        let store = Store::system();
        let (freed, moved, _) = execute_rules(&rules, ids, guards, &Hooks::new(&store));
        Ok((freed, moved))
    }
}

/// What one check did.
#[derive(Debug, Clone, PartialEq)]
pub enum Check {
    /// Another check is still running.
    Busy,
    Idle(Due),
    /// Due, and left to the Windows task.
    Deferred(Due),
    /// Ran; this is what was saved as `automation.lastResult`.
    Ran {
        due: Due,
        result: Value,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Status {
    pub due: bool,
    pub missed: u32,
    pub next_run: Option<i64>,
    pub last_run_at: Option<i64>,
    pub last_result: Option<Value>,
    pub delegated_to_task: bool,
}

pub struct Scheduler {
    pub settings: PathBuf,
    pub stats: PathBuf,
    pub report: PathBuf,
    pub zone: Box<dyn Zone>,
    pub work: Box<dyn Work>,
    /// Whether the Windows task has the schedule (`ScheduledTask::delegates`).
    pub delegates: Box<dyn Fn() -> bool + Send + Sync>,
    running: Mutex<()>,
}

fn last_run_at(automation: &Value) -> Option<i64> {
    automation["lastRunAt"].as_f64().filter(|n| n.is_finite()).map(|n| n as i64)
}

/// Notes in `settings` that the schedule ran at `at` (milliseconds since 1970)
/// and what came of it, unless a later run is already noted there.
pub fn set_last_run(settings: &mut settings::Settings, at: i64, result: &Value) {
    let mut automation = settings.rest.get("automation").cloned().unwrap_or_else(|| json!({}));
    if last_run_at(&automation).is_some_and(|noted| noted > at) {
        return;
    }
    if let Some(map) = automation.as_object_mut() {
        map.insert("lastRunAt".into(), json!(at));
        map.insert("lastResult".into(), result.clone());
        settings.set_rest("automation", automation);
    }
}

/// Saves `settings` whole, keeping a run the schedule's runner noted in the file
/// after they were read.
pub fn save_beside_the_runner(path: &std::path::Path, settings: &settings::Settings) -> std::io::Result<()> {
    settings::update(path, |file| {
        let noted = file.rest.get("automation").cloned().unwrap_or(Value::Null);
        file.clone_from(settings);
        if let Some(at) = last_run_at(&noted) {
            set_last_run(file, at, &noted["lastResult"]);
        }
    })
}

impl Scheduler {
    pub fn new(
        settings: PathBuf,
        stats: PathBuf,
        report: PathBuf,
        zone: Box<dyn Zone>,
        work: Box<dyn Work>,
        delegates: Box<dyn Fn() -> bool + Send + Sync>,
    ) -> Scheduler {
        Scheduler { settings, stats, report, zone, work, delegates, running: Mutex::new(()) }
    }

    pub fn system(delegates: Box<dyn Fn() -> bool + Send + Sync>) -> Scheduler {
        Scheduler::new(
            settings::settings_path(),
            data_dirs::stats_file(),
            data_dirs::scheduled_clean_report_file(),
            Box::new(LocalZone),
            Box::new(SystemWork),
            delegates,
        )
    }

    fn automation(&self) -> Value {
        settings::load(&self.settings).rest.get("automation").cloned().unwrap_or(Value::Null)
    }

    /// Only a cleaning schedule can belong to the task, so nothing else asks.
    fn handed_over(&self, automation: &Value) -> bool {
        automation["enabled"] == true && automation["task"] == "clean" && (self.delegates)()
    }

    fn run(&self, automation: &Value, guards: &CleanGuards, now: i64) -> Result<Map<String, Value>, String> {
        let found = self.work.measure(guards)?;
        let mut out = Map::new();
        let safe = automation["task"] == "safe";
        if !safe && automation["task"] != "clean" {
            out.insert("task".into(), json!("scan"));
            out.insert("freedBytes".into(), json!(0));
            out.insert("foundBytes".into(), json!(found.iter().filter_map(|f| f.size_bytes).sum::<u64>()));
            out.insert("summary".into(), json!("Scan finished."));
            return Ok(out);
        }
        // Only what a clean would tick by itself, and only what has something in it.
        let ids: Vec<String> = found
            .into_iter()
            .filter(|f| f.recommended && !f.confirm_every_time && f.present && f.size_bytes.unwrap_or(0) > 0)
            .filter(|f| !safe || SAFE_RULES.contains(&f.id.as_str()))
            .map(|f| f.id)
            .collect();
        out.insert("task".into(), automation["task"].clone());
        if ids.is_empty() {
            out.insert("freedBytes".into(), json!(0));
            out.insert("summary".into(), json!("Nothing to clean."));
            return Ok(out);
        }
        let (freed, moved) = self.work.clean(&ids, guards)?;
        stats::record_freed_in(&self.stats, freed, now.max(0) as u64);
        out.insert("freedBytes".into(), json!(freed));
        out.insert("movedBytes".into(), json!(moved));
        let noun = if ids.len() == 1 { "rule" } else { "rules" };
        out.insert("summary".into(), json!(format!("Cleaned {} {noun}.", ids.len())));
        Ok(out)
    }

    /// Writes when it ran and what happened, over the settings as they are now:
    /// a clean can take minutes, and a change made meanwhile must survive.
    fn record(&self, now: i64, result: &Value) {
        // A save that fails means the same window is tried again; nothing is lost.
        let _ = settings::update(&self.settings, |saved| set_last_run(saved, now, result));
    }

    /// Runs what is owed at `now`.
    pub fn check(&self, now: i64) -> Check {
        let _running = match self.running.try_lock() {
            Ok(guard) => guard,
            Err(TryLockError::Poisoned(e)) => e.into_inner(),
            Err(TryLockError::WouldBlock) => return Check::Busy,
        };
        let automation = self.automation();
        let schedule = schedule_of(Some(&automation));
        let due = due_run(schedule.as_ref(), last_run_at(&automation), now, self.zone.as_ref());
        if !due.due {
            return Check::Idle(due);
        }
        if self.handed_over(&automation) {
            return Check::Deferred(due);
        }
        let mut guards = CleanGuards::from_settings(&settings::load(&self.settings), None);
        // Unattended work never deletes for good.
        guards.removal = Removal::Quarantine;
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.run(&automation, &guards, now)))
            .unwrap_or_else(|p| Err(crate::programs::loader::panic_message(p.as_ref())));
        let mut result = Map::new();
        result.insert("at".into(), json!(now));
        match outcome {
            Ok(done) => {
                result.insert("missedBefore".into(), json!(due.missed));
                result.insert("ok".into(), json!(true));
                result.extend(done);
            }
            Err(why) => {
                result.insert("ok".into(), json!(false));
                result.insert("task".into(), automation["task"].clone());
                result.insert("error".into(), json!(why));
            }
        }
        let result = Value::Object(result);
        self.record(now, &result);
        Check::Ran { due, result }
    }

    pub fn status(&self, now: i64) -> Status {
        let automation = self.automation();
        let delegated = self.handed_over(&automation);
        let mut last = last_run_at(&automation);
        if delegated && let Some(run) = report::latest_run_in(&self.report) {
            last = last.max(Some(run.at as i64));
        }
        let due = due_run(schedule_of(Some(&automation)).as_ref(), last, now, self.zone.as_ref());
        Status {
            due: !delegated && due.due,
            missed: due.missed,
            next_run: due.next_run,
            last_run_at: last,
            last_result: Some(automation["lastResult"].clone()).filter(|r| !r.is_null()),
            delegated_to_task: delegated,
        }
    }
}

/// The running scheduler. Dropping it stops it, after any run in progress.
pub struct Running {
    stop: Option<mpsc::Sender<()>>,
    thread: Option<JoinHandle<()>>,
}

impl Drop for Running {
    fn drop(&mut self) {
        self.stop.take();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Checks now and every minute after, telling `told` each time something ran.
pub fn start(scheduler: Arc<Scheduler>, mut told: impl FnMut(Check) + Send + 'static) -> Running {
    let (stop, stopped) = mpsc::channel::<()>();
    let thread = std::thread::spawn(move || {
        loop {
            let now =
                std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
            let check = scheduler.check(now);
            if matches!(check, Check::Ran { .. }) {
                told(check);
            }
            if stopped.recv_timeout(CHECK_EVERY) != Err(mpsc::RecvTimeoutError::Timeout) {
                break;
            }
        }
    });
    Running { stop: Some(stop), thread: Some(thread) }
}
