//! The one Windows task that runs the scheduled clean while Prune is closed (3.x
//! `services/scheduledCleanTask.js`): `\Prune\Scheduled clean`.
//!
//! It runs as the current user, only while they are signed in, with their own
//! token (no password asked for or stored), at the limited run level: **never
//! elevated**. It runs one thing, `prune-cli clean --preset recommended
//! --report`, from the folder of the running program. Its real state is read
//! back from Task Scheduler; nothing about it is remembered in the settings.
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::schedule::{Civil, Frequency, Schedule};
use super::xml;

pub const TASK_FOLDER: &str = "Prune";
pub const TASK_NAME: &str = "Scheduled clean";
pub const TASK_ARGUMENTS: &str = "clean --preset recommended --report";
pub const CLI_NAME: &str = "prune-cli.exe";
const WEEKDAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
/// How long the answer to "is there a task?" is kept.
const PRESENCE_TTL: Duration = Duration::from_secs(5 * 60);

/// The schedule the task follows: only a schedule that is on and cleans.
pub fn task_schedule(automation: Option<&serde_json::Value>) -> Option<Schedule> {
    automation.filter(|a| a["task"] == "clean").and_then(|a| super::schedule::schedule_of(Some(a)))
}

fn escape(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}

/// The task's definition. `today` is where its start boundary falls, so the
/// first run is the next one.
pub fn build_task_xml(cli: &str, folder: &str, user: Option<&str>, schedule: &Schedule, today: Civil) -> String {
    let start =
        format!("{:04}-{:02}-{:02}T{:02}:{:02}:00", today.year, today.month, today.day, schedule.hour, schedule.minute);
    let recurrence = match schedule.frequency {
        Frequency::Weekly(day) => format!(
            "<ScheduleByWeek><DaysOfWeek><{} /></DaysOfWeek><WeeksInterval>1</WeeksInterval></ScheduleByWeek>",
            WEEKDAYS[usize::from(day % 7)]
        ),
        Frequency::Daily => "<ScheduleByDay><DaysInterval>1</DaysInterval></ScheduleByDay>".into(),
    };
    let user = user.map(|u| format!("\n      <UserId>{}</UserId>", escape(u))).unwrap_or_default();
    format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <RegistrationInfo>
    <Author>Prune</Author>
    <Description>Cleans the Prune "recommended" rules on a schedule, even when Prune is closed. Created from Prune's Settings; turn it off there or uninstall Prune to remove it.</Description>
    <URI>\{TASK_FOLDER}\{TASK_NAME}</URI>
  </RegistrationInfo>
  <Triggers>
    <CalendarTrigger>
      <StartBoundary>{start}</StartBoundary>
      <Enabled>true</Enabled>
      {recurrence}
    </CalendarTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">{user}
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>true</StartWhenAvailable>
    <RunOnlyIfNetworkAvailable>false</RunOnlyIfNetworkAvailable>
    <AllowStartOnDemand>true</AllowStartOnDemand>
    <Enabled>true</Enabled>
    <Hidden>false</Hidden>
    <RunOnlyIfIdle>false</RunOnlyIfIdle>
    <WakeToRun>false</WakeToRun>
    <ExecutionTimeLimit>PT2H</ExecutionTimeLimit>
    <Priority>7</Priority>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{command}</Command>
      <Arguments>{arguments}</Arguments>
      <WorkingDirectory>{folder}</WorkingDirectory>
    </Exec>
  </Actions>
</Task>
"#,
        command = escape(cli),
        arguments = escape(TASK_ARGUMENTS),
        folder = escape(folder),
    )
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Trigger {
    Daily,
    Weekly,
    #[default]
    Other,
}

/// The task as Task Scheduler has it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskInfo {
    pub disabled: bool,
    pub execute: String,
    pub arguments: String,
    pub trigger: Trigger,
    /// Hour and minute of the start boundary.
    pub time: Option<(u8, u8)>,
    /// Bit 0 is Sunday.
    pub days_of_week: Option<u32>,
    pub next_run: Option<i64>,
    pub last_run: Option<i64>,
    pub last_task_result: Option<i64>,
}

/// What a task definition says. Anything unreadable is left at its default,
/// which matches no schedule.
pub fn read_task_xml(text: &str) -> TaskInfo {
    let mut info = TaskInfo::default();
    let Ok(root) = xml::parse(text) else { return info };
    info.disabled = root
        .first_child("Settings")
        .and_then(|s| s.first_child("Enabled"))
        .is_some_and(|e| e.collapsed_text() == "false");
    if let Some(exec) = root.first_child("Actions").and_then(|a| a.first_child("Exec")) {
        info.execute = exec.first_child("Command").map(|c| c.text.trim().to_owned()).unwrap_or_default();
        info.arguments = exec.first_child("Arguments").map(|c| c.text.trim().to_owned()).unwrap_or_default();
    }
    let Some(trigger) = root.first_child("Triggers").and_then(|t| t.children.first()) else { return info };
    info.time = trigger.first_child("StartBoundary").and_then(|b| {
        let text = b.collapsed_text();
        let (_, time) = text.split_once('T')?;
        Some((time.get(0..2)?.parse().ok()?, time.get(3..5)?.parse().ok()?))
    });
    if trigger.first_child("ScheduleByDay").is_some() {
        info.trigger = Trigger::Daily;
    } else if let Some(week) = trigger.first_child("ScheduleByWeek") {
        info.trigger = Trigger::Weekly;
        info.days_of_week = week.first_child("DaysOfWeek").map(|days| {
            WEEKDAYS
                .iter()
                .enumerate()
                .filter(|(_, name)| days.first_child(name).is_some())
                .fold(0, |mask, (i, _)| mask | 1 << i)
        });
    }
    info
}

/// Whether the task is the one these settings would produce.
pub fn is_in_sync(info: &TaskInfo, cli: &str, schedule: &Schedule) -> bool {
    let (trigger, days) = match schedule.frequency {
        Frequency::Daily => (Trigger::Daily, None),
        Frequency::Weekly(day) => (Trigger::Weekly, Some(1 << (day % 7))),
    };
    info.execute.trim_matches('"').to_lowercase() == cli.to_lowercase()
        && info.arguments.trim() == TASK_ARGUMENTS
        && info.trigger == trigger
        && info.time == Some((schedule.hour, schedule.minute))
        && info.days_of_week == days
}

/// Task Scheduler, or a stand-in in a test.
pub trait TaskStore: Send + Sync {
    /// `None` when there is no such task. Failing to look is an error, never "none".
    fn read(&self) -> Result<Option<TaskInfo>, String>;
    /// Creates the task, or replaces it.
    fn register(&self, xml: &str) -> Result<(), String>;
    fn delete(&self) -> Result<(), String>;
}

/// Why the task cannot be offered in this copy of the program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unsupported {
    /// A development build: its folder is not somewhere to point Windows at.
    Unpackaged,
    CliMissing,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TaskStatus {
    pub unsupported: Option<Unsupported>,
    pub exists: bool,
    /// `None` when there is no task to compare.
    pub in_sync: Option<bool>,
    pub next_run: Option<i64>,
    pub last_run: Option<i64>,
    pub last_task_result: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EnableError {
    Unsupported(Unsupported),
    /// The schedule is off, or only measures.
    NeedsSchedule,
    Windows(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reconciled {
    Nothing,
    Removed,
    Updated,
}

pub struct ScheduledTask<S: TaskStore> {
    store: S,
    /// The running program; the command line is looked for beside it, and nowhere else.
    exe: PathBuf,
    development: bool,
    user: Option<String>,
    presence: Mutex<Option<(Instant, bool)>>,
    /// Two changes at once run one after the other.
    changes: Mutex<()>,
}

impl<S: TaskStore> ScheduledTask<S> {
    pub fn new(store: S, exe: PathBuf, development: bool, user: Option<String>) -> ScheduledTask<S> {
        ScheduledTask { store, exe, development, user, presence: Mutex::new(None), changes: Mutex::new(()) }
    }

    fn folder(&self) -> &Path {
        self.exe.parent().unwrap_or(Path::new(""))
    }

    pub fn cli_path(&self) -> PathBuf {
        self.folder().join(CLI_NAME)
    }

    pub fn unsupported(&self) -> Option<Unsupported> {
        if self.development {
            Some(Unsupported::Unpackaged)
        } else if !self.cli_path().is_file() {
            Some(Unsupported::CliMissing)
        } else {
            None
        }
    }

    fn remember(&self, exists: Option<bool>) {
        *self.presence.lock().unwrap_or_else(|e| e.into_inner()) = exists.map(|e| (Instant::now(), e));
    }

    fn read(&self) -> Result<Option<TaskInfo>, String> {
        let info = self.store.read()?;
        self.remember(Some(info.is_some()));
        Ok(info)
    }

    /// Whether the task owns the schedule, so the app's own runner stands down.
    /// A Task Scheduler that cannot be read leaves the app's runner working.
    pub fn delegates(&self) -> bool {
        if self.unsupported().is_some() {
            return false;
        }
        let known = *self.presence.lock().unwrap_or_else(|e| e.into_inner());
        match known {
            Some((at, exists)) if at.elapsed() < PRESENCE_TTL => exists,
            _ => self.read().map_or_else(
                |_| {
                    self.remember(Some(false));
                    false
                },
                |info| info.is_some(),
            ),
        }
    }

    pub fn status(&self, schedule: Option<&Schedule>) -> Result<TaskStatus, String> {
        if let Some(reason) = self.unsupported() {
            return Ok(TaskStatus { unsupported: Some(reason), ..TaskStatus::default() });
        }
        let Some(info) = self.read()? else { return Ok(TaskStatus::default()) };
        let cli = self.cli_path().to_string_lossy().into_owned();
        Ok(TaskStatus {
            unsupported: None,
            exists: true,
            in_sync: Some(schedule.is_some_and(|s| is_in_sync(&info, &cli, s)) && !info.disabled),
            next_run: info.next_run.filter(|_| !info.disabled),
            last_run: info.last_run,
            last_task_result: info.last_task_result,
        })
    }

    fn write(&self, schedule: &Schedule, today: Civil) -> Result<(), String> {
        let cli = self.cli_path().to_string_lossy().into_owned();
        let folder = self.folder().to_string_lossy().into_owned();
        let xml = build_task_xml(&cli, &folder, self.user.as_deref(), schedule, today);
        let done = self.store.register(&xml);
        self.remember(None);
        done
    }

    fn remove(&self) -> Result<(), String> {
        let done = self.store.delete();
        self.remember(None);
        match done {
            // There being none to delete is what was wanted.
            Err(why) if self.read()?.is_some() => Err(why),
            _ => Ok(()),
        }
    }

    pub fn enable(&self, schedule: Option<&Schedule>, today: Civil) -> Result<TaskStatus, EnableError> {
        let _one = self.changes.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(reason) = self.unsupported() {
            return Err(EnableError::Unsupported(reason));
        }
        let schedule = schedule.ok_or(EnableError::NeedsSchedule)?;
        self.write(schedule, today).map_err(EnableError::Windows)?;
        self.status(Some(schedule)).map_err(EnableError::Windows)
    }

    pub fn disable(&self, schedule: Option<&Schedule>) -> Result<TaskStatus, String> {
        let _one = self.changes.lock().unwrap_or_else(|e| e.into_inner());
        if self.unsupported().is_none() {
            self.remove()?;
        }
        self.status(schedule)
    }

    /// Makes an existing task follow the settings. It never creates one.
    pub fn reconcile(&self, schedule: Option<&Schedule>, today: Civil) -> Result<Reconciled, String> {
        let _one = self.changes.lock().unwrap_or_else(|e| e.into_inner());
        if self.unsupported().is_some() {
            return Ok(Reconciled::Nothing);
        }
        let Some(info) = self.read()? else { return Ok(Reconciled::Nothing) };
        let Some(schedule) = schedule else {
            self.remove()?;
            return Ok(Reconciled::Removed);
        };
        if is_in_sync(&info, &self.cli_path().to_string_lossy(), schedule) && !info.disabled {
            return Ok(Reconciled::Nothing);
        }
        self.write(schedule, today)?;
        Ok(Reconciled::Updated)
    }
}

impl ScheduledTask<WindowsTasks> {
    /// The real one, for the running program.
    pub fn system() -> std::io::Result<ScheduledTask<WindowsTasks>> {
        let var = |name: &str| std::env::var(name).ok().filter(|v| !v.is_empty());
        let user = var("USERDOMAIN").zip(var("USERNAME")).map(|(domain, name)| format!(r"{domain}\{name}"));
        let exe = std::env::current_exe()?;
        let development = cfg!(debug_assertions) || is_build_output(&exe);
        Ok(ScheduledTask::new(WindowsTasks, exe, development, user))
    }
}

/// Whether `exe` stands in a compiler's output folder, which cargo marks with a
/// file of its own. Such a copy must never point an installed Prune's task at
/// itself (3.x asks Electron whether it is packaged).
pub fn is_build_output(exe: &Path) -> bool {
    exe.ancestors().skip(1).any(|dir| dir.join("CACHEDIR.TAG").is_file())
}

/// Task Scheduler's COM interface.
pub struct WindowsTasks;

#[cfg(windows)]
mod com {
    use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_PATH_NOT_FOUND};
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    };
    use windows::Win32::System::TaskScheduler::{
        ITaskFolder, ITaskService, TASK_CREATE_OR_UPDATE, TASK_LOGON_INTERACTIVE_TOKEN, TASK_STATE_DISABLED,
        TASK_VALIDATE_ONLY, TaskScheduler,
    };
    use windows::Win32::System::Variant::VARIANT;
    use windows::core::{BSTR, HRESULT};

    use super::{TASK_FOLDER, TASK_NAME, TaskInfo, read_task_xml};
    use crate::clean::schedule::{Civil, LocalZone, Zone};

    fn missing(code: HRESULT) -> bool {
        code == ERROR_FILE_NOT_FOUND.to_hresult() || code == ERROR_PATH_NOT_FOUND.to_hresult()
    }

    /// Runs `body` with a connected service on a COM-ready thread.
    fn with_service<T>(body: impl FnOnce(&ITaskService) -> windows::core::Result<T>) -> Result<T, String> {
        // SAFETY: balanced below; every interface is dropped before COM is left.
        unsafe {
            let initialized = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
            let done = (|| {
                let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
                let empty = VARIANT::default();
                service.Connect(&empty, &empty, &empty, &empty)?;
                body(&service)
            })()
            .map_err(|e| e.message());
            if initialized {
                CoUninitialize();
            }
            done
        }
    }

    fn folder(service: &ITaskService) -> windows::core::Result<ITaskFolder> {
        // SAFETY: a plain call on a connected service.
        unsafe { service.GetFolder(&BSTR::from(format!(r"\{TASK_FOLDER}"))) }
    }

    /// Task Scheduler's DATE (days since 1899-12-30, local time) as an instant.
    fn instant(date: f64) -> Option<i64> {
        if !date.is_finite() || date <= 0.0 {
            return None;
        }
        let epoch = Civil::new(1899, 12, 30, 0, 0).days();
        let minutes = (date * 1440.0).round() as i64;
        let of_day = (minutes % 1440) as u32;
        let civil = Civil::from_days(epoch + minutes / 1440, of_day / 60, of_day % 60);
        // A task that has never run says so with a date last century.
        (civil.year > 2000).then(|| LocalZone.utc_ms(civil))
    }

    pub fn read() -> Result<Option<TaskInfo>, String> {
        with_service(|service| {
            // SAFETY: interfaces used within this call only.
            unsafe {
                let task = match folder(service).and_then(|f| f.GetTask(&BSTR::from(TASK_NAME))) {
                    Ok(task) => task,
                    Err(e) if missing(e.code()) => return Ok(None),
                    Err(e) => return Err(e),
                };
                let mut info = read_task_xml(&task.Xml()?.to_string());
                info.disabled |= task.State().is_ok_and(|s| s == TASK_STATE_DISABLED);
                info.next_run = task.NextRunTime().ok().and_then(instant);
                info.last_run = task.LastRunTime().ok().and_then(instant);
                info.last_task_result = task.LastTaskResult().ok().map(|r| i64::from(r as u32));
                Ok(Some(info))
            }
        })
    }

    fn put(folder: &ITaskFolder, xml: &str, flags: i32) -> windows::core::Result<()> {
        let empty = VARIANT::default();
        // SAFETY: the strings outlive the call.
        unsafe {
            folder.RegisterTask(
                &BSTR::from(TASK_NAME),
                &BSTR::from(xml),
                flags,
                &empty,
                &empty,
                TASK_LOGON_INTERACTIVE_TOKEN,
                &empty,
            )?;
        }
        Ok(())
    }

    pub fn register(xml: &str) -> Result<(), String> {
        with_service(|service| {
            let own = match folder(service) {
                Ok(own) => own,
                Err(e) if missing(e.code()) => {
                    // SAFETY: plain calls on a connected service.
                    unsafe {
                        service
                            .GetFolder(&BSTR::from(r"\"))?
                            .CreateFolder(&BSTR::from(TASK_FOLDER), &VARIANT::default())?
                    }
                }
                Err(e) => return Err(e),
            };
            put(&own, xml, TASK_CREATE_OR_UPDATE.0)
        })
    }

    pub fn validate(xml: &str) -> Result<(), String> {
        with_service(|service| {
            // SAFETY: a plain call on a connected service.
            let root = unsafe { service.GetFolder(&BSTR::from(r"\"))? };
            match put(&root, xml, TASK_VALIDATE_ONLY.0) {
                // Nothing is registered, so no task comes back; the bindings
                // report that absence as a failure whose code is success.
                Err(e) if e.code().is_ok() => Ok(()),
                done => done,
            }
        })
    }

    pub fn delete() -> Result<(), String> {
        with_service(|service| {
            // SAFETY: a plain call on a folder of a connected service.
            unsafe { folder(service)?.DeleteTask(&BSTR::from(TASK_NAME), 0) }
        })
    }
}

impl WindowsTasks {
    /// Asks Task Scheduler whether it would accept this definition. Creates nothing.
    #[cfg(windows)]
    pub fn validate(&self, xml: &str) -> Result<(), String> {
        com::validate(xml)
    }
}

#[cfg(windows)]
impl TaskStore for WindowsTasks {
    fn read(&self) -> Result<Option<TaskInfo>, String> {
        com::read()
    }
    fn register(&self, xml: &str) -> Result<(), String> {
        com::register(xml)
    }
    fn delete(&self) -> Result<(), String> {
        com::delete()
    }
}

#[cfg(not(windows))]
impl TaskStore for WindowsTasks {
    fn read(&self) -> Result<Option<TaskInfo>, String> {
        Ok(None)
    }
    fn register(&self, _: &str) -> Result<(), String> {
        Err("Task Scheduler is only on Windows.".into())
    }
    fn delete(&self) -> Result<(), String> {
        Ok(())
    }
}
