//! The scheduled scan or clean, as the window runs it (3.x `index.js`): the
//! upkeep a launch owes it, and the checker that runs while Prune is open and a
//! schedule is on. Everything here touches this PC, and all of it happens on
//! threads that start only when the runtime runs the task.
use std::sync::{Arc, OnceLock, mpsc};
use std::time::Duration;

use iced::Task;
use iced::futures::SinkExt;
use iced::futures::channel::mpsc::Sender;
use prune_core::clean::actions::wipe::cleanup_all_leftovers;
use prune_core::clean::report;
use prune_core::clean::schedule::{LocalZone, Zone, schedule_of};
use prune_core::clean::scheduled_task::{EnableError, ScheduledTask, TaskStatus, WindowsTasks, task_schedule};
use prune_core::clean::scheduler::{self, Check, Scheduler};
use prune_core::integration::{Place, explorer_menu, start_with_windows};
use serde_json::Value;

use crate::app::Message;

/// How long after the window is up: past its own first load (3.x's two delays).
const UPKEEP_AFTER: Duration = Duration::from_secs(20);
const CATCH_UP_AFTER: Duration = Duration::from_secs(5);

fn now_ms() -> i64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

/// One for the whole app: the checker asks it who has the schedule, and must see
/// a change made from Settings at once.
fn windows_task() -> Option<&'static ScheduledTask<WindowsTasks>> {
    static TASK: OnceLock<Option<ScheduledTask<WindowsTasks>>> = OnceLock::new();
    TASK.get_or_init(|| ScheduledTask::system().ok()).as_ref()
}

fn follow(automation: &Value) {
    if let Some(task) = windows_task() {
        // A task that could not be changed shows as it really is in Settings.
        let _ = task.reconcile(task_schedule(Some(automation)).as_ref(), LocalZone.civil(now_ms()));
    }
}

/// Puts a Windows task that exists in line with the saved schedule.
pub fn reconcile(automation: Value) -> Task<Message> {
    crate::modal::worker(move |send| {
        follow(&automation);
        send(Message::Settings(crate::settings::Msg::TaskFollowed));
    })
}

/// Whether Windows runs the schedule, so Prune does not.
pub fn delegates() -> bool {
    windows_task().is_some_and(ScheduledTask::delegates)
}

const NO_TASK: &str = "Prune could not tell where it is installed.";

/// The Windows task as it is, against the saved schedule.
pub fn task_status(automation: &Value) -> Result<TaskStatus, String> {
    windows_task().ok_or(NO_TASK)?.status(task_schedule(Some(automation)).as_ref())
}

/// Makes the Windows task, or takes it away.
pub fn set_task(on: bool, automation: &Value) -> Result<TaskStatus, String> {
    let task = windows_task().ok_or(NO_TASK)?;
    let schedule = task_schedule(Some(automation));
    if !on {
        return task.disable(schedule.as_ref());
    }
    task.enable(schedule.as_ref(), LocalZone.civil(now_ms())).map_err(|e| match e {
        EnableError::Unsupported(_) => "This can only be set from the installed Prune app.".into(),
        EnableError::NeedsSchedule => "The schedule has to be on, and set to clean.".into(),
        EnableError::Windows(why) => why,
    })
}

/// What a launch owes the schedule: the space a clean freed while Prune was
/// closed is counted, a Windows task that exists follows the schedule and this
/// folder, what a wipe that was cut short left on a drive is deleted, and the
/// entries Windows has for Prune follow it to where it is now (none is made).
pub fn upkeep(automation: Value, language: String) -> Task<Message> {
    crate::modal::worker(move |_| {
        std::thread::sleep(UPKEEP_AFTER);
        report::ingest(now_ms().unsigned_abs());
        follow(&automation);
        cleanup_all_leftovers();
        let place = Place::system();
        let _ = start_with_windows::repair(&place);
        let _ = explorer_menu::repair(&place, &language);
    })
}

/// Whether the settings ask for anything to run by itself.
pub fn is_on(automation: Option<&Value>) -> bool {
    schedule_of(automation).is_some()
}

/// Says what a temporary-files run cleared.
fn tell(result: &Value) -> Option<prune_core::notify::Shown> {
    #[cfg(windows)]
    let _mta = prune_core::programs::loader::KeepMta::hold();
    let settings = prune_core::settings::load(&prune_core::settings::settings_path());
    let catalog = prune_core::i18n::Catalog::load(&settings.language);
    let (title, body) = crate::scheduled::notice(result, &catalog, settings.size_units)?;
    prune_core::notify::show(&title, &body, || {}).ok()
}

/// The checker, while there is one. Letting go of it ends it, after a run that
/// has begun; closing Prune does not wait for that.
#[derive(Debug, Default)]
pub struct Checker(Option<mpsc::Sender<()>>);

impl Checker {
    pub fn is_running(&self) -> bool {
        self.0.is_some()
    }

    pub fn stop(&mut self) {
        self.0 = None;
    }

    /// Starts checking, unless it already is.
    pub fn start(&mut self) -> Task<Message> {
        if self.is_running() {
            return Task::none();
        }
        let (held, let_go) = mpsc::channel::<()>();
        self.0 = Some(held);
        Task::run(
            iced::stream::channel(4, move |out: Sender<Message>| async move {
                std::thread::spawn(move || {
                    // Let go of before it began.
                    if let_go.recv_timeout(CATCH_UP_AFTER) != Err(mpsc::RecvTimeoutError::Timeout) {
                        return;
                    }
                    let mut out = out;
                    // Windows tells of a click only while the notification is kept.
                    let mut shown = Vec::new();
                    let told = move |check| {
                        if let Check::Ran { result, .. } = check {
                            if let Some(toast) = tell(&result) {
                                shown.truncate(3);
                                shown.insert(0, toast);
                            }
                            let _ = iced::futures::executor::block_on(out.send(Message::ScheduleRan(result)));
                        }
                    };
                    let running = scheduler::start(Arc::new(Scheduler::system(Box::new(delegates))), told);
                    let _ = let_go.recv();
                    drop(running);
                });
            }),
            |m| m,
        )
    }
}
