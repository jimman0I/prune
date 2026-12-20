//! The monitor itself: one monitored install at a time, held in memory (3.x
//! `installMonitor.js`). The states, in order:
//!
//! `Snapshotting` -> `Installing` -> (`Exited`) -> `Analyzing` -> `Done` | `Failed`
//!
//! `Exited` is the installer having closed too fast to trust: a bootstrapper
//! that hands off to another process exits within seconds while the real
//! installation carries on, so a quick exit waits for the person to press
//! "Done installing" instead of snapshotting too early. An installer that ran
//! for [`MIN_AUTO_FINISH`] or more and exited cleanly finishes by itself.
//!
//! Every outside thing is injectable, so the state machine is tested without
//! running an installer or reading the machine.
use std::io;
use std::path::Path;
use std::sync::mpsc::{Receiver, RecvTimeoutError, channel};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use super::files::{FileDiff, FileSnapshot, Limits, capture_files, diff_files, monitor_file_roots};
use super::snapshot::{SystemState, capture_state, diff_state};
use super::traces::{Store, Trace, build_trace, new_trace_id};
use crate::programs::protection::Env;

/// An installer that ran this long and exited cleanly has done its work.
pub const MIN_AUTO_FINISH: Duration = Duration::from_secs(20);
/// How long to let the machine settle after the installer closes.
pub const DEFAULT_SETTLE: Duration = Duration::from_secs(3);
/// A monitor nobody finished is abandoned, and its snapshot freed.
pub const SESSION_TTL: Duration = Duration::from_secs(3 * 60 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Snapshotting,
    Installing,
    Exited,
    Analyzing,
    Done,
    Failed,
}

/// What a finished monitor made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceInfo {
    pub id: String,
    pub program_name: Option<String>,
    pub file_count: usize,
    pub registry_count: usize,
    pub task_count: usize,
    pub service_count: usize,
    pub partial: bool,
}

/// What the dialog polls: `state` is `None` when idle.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Status {
    pub state: Option<State>,
    pub installer_path: Option<String>,
    pub started_at: Option<u64>,
    pub error: Option<String>,
    pub trace: Option<TraceInfo>,
}

/// How the installer ended: `code` 3 with the reason is a declined UAC prompt
/// or a file that cannot be started.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launched {
    pub code: i32,
    pub error: Option<String>,
}

type Capture<T> = Arc<dyn Fn() -> T + Send + Sync>;
type Launch = Arc<dyn Fn(&str) -> Receiver<Launched> + Send + Sync>;
type Save = Arc<dyn Fn(&Trace) -> io::Result<()> + Send + Sync>;

/// Everything outside the state machine.
#[derive(Clone)]
pub struct Deps {
    pub capture_state: Capture<SystemState>,
    pub capture_files: Capture<FileSnapshot>,
    pub diff_files: Arc<dyn Fn(&FileSnapshot) -> FileDiff + Send + Sync>,
    /// Starts the installer; the receiver gets one answer when it exits.
    pub launch: Launch,
    pub save: Save,
    pub now: Arc<dyn Fn() -> u64 + Send + Sync>,
    pub settle: Duration,
    pub auto_finish: Duration,
    pub ttl: Duration,
}

impl Deps {
    /// The real machine, the real installer, the real trace folder.
    pub fn system() -> Deps {
        let roots = Arc::new(monitor_file_roots(&Env::from_env()));
        let (r1, r2) = (roots.clone(), roots);
        let store = Store::system();
        Deps {
            capture_state: Arc::new(capture_state),
            capture_files: Arc::new(move || capture_files(&r1, &Limits::default())),
            diff_files: Arc::new(move |before| diff_files(before, &r2, &Limits::default())),
            launch: Arc::new(launch_installer),
            save: Arc::new(move |t| store.save(t)),
            now: Arc::new(now_ms),
            settle: DEFAULT_SETTLE,
            auto_finish: MIN_AUTO_FINISH,
            ttl: SESSION_TTL,
        }
    }
}

pub fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// Why this cannot be run as an installer, or `None`.
pub fn validate_installer(path: &str) -> Option<&'static str> {
    if !super::traces::is_local_absolute(path) && !Path::new(path).is_absolute() {
        return Some("Choose an installer by its full path.");
    }
    let ext = Path::new(path).extension().map(|e| e.to_string_lossy().to_lowercase());
    if !matches!(ext.as_deref(), Some("exe" | "msi")) {
        return Some("Only .exe and .msi installers can be monitored.");
    }
    match std::fs::metadata(path) {
        Ok(m) if m.is_file() => None,
        Ok(_) => Some("That is not a file."),
        Err(_) => Some("That file does not exist."),
    }
}

struct Session {
    generation: u64,
    state: State,
    installer_path: String,
    started_at: u64,
    error: Option<String>,
    trace: Option<TraceInfo>,
    before_state: Option<SystemState>,
    before_files: Option<FileSnapshot>,
}

#[derive(Default)]
struct Inner {
    generation: u64,
    session: Option<Session>,
}

#[derive(Clone)]
pub struct Monitor {
    inner: Arc<Mutex<Inner>>,
    deps: Deps,
}

impl Monitor {
    pub fn new(deps: Deps) -> Monitor {
        Monitor { inner: Arc::default(), deps }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn status(&self) -> Status {
        match &self.lock().session {
            None => Status::default(),
            Some(s) => Status {
                state: Some(s.state),
                installer_path: Some(s.installer_path.clone()),
                started_at: Some(s.started_at),
                error: s.error.clone(),
                trace: s.trace.clone(),
            },
        }
    }

    /// Takes the "before" snapshot, then starts the installer. Returns once
    /// the installer is running. `Err`, leaving the monitor idle, if the
    /// installer is not valid or the snapshot fails.
    pub fn start(&self, installer_path: &str) -> Result<(), String> {
        {
            let inner = self.lock();
            if let Some(s) = &inner.session
                && matches!(s.state, State::Snapshotting | State::Installing | State::Exited | State::Analyzing)
            {
                return Err("A monitored install is already in progress.".into());
            }
        }
        if let Some(problem) = validate_installer(installer_path) {
            return Err(problem.into());
        }
        let generation = {
            let mut inner = self.lock();
            inner.generation += 1;
            let generation = inner.generation;
            inner.session = Some(Session {
                generation,
                state: State::Snapshotting,
                installer_path: installer_path.to_owned(),
                started_at: (self.deps.now)(),
                error: None,
                trace: None,
                before_state: None,
                before_files: None,
            });
            generation
        };
        // The snapshots take a while and run on this thread, outside the lock.
        let before_state = (self.deps.capture_state)();
        let before_files = (self.deps.capture_files)();
        {
            let mut inner = self.lock();
            match inner.session.as_mut() {
                Some(s) if s.generation == generation => {
                    s.before_state = Some(before_state);
                    s.before_files = Some(before_files);
                    s.started_at = (self.deps.now)();
                    s.state = State::Installing;
                }
                // Cancelled while it was snapshotting.
                _ => return Ok(()),
            }
        }
        let launched = (self.deps.launch)(installer_path);
        let me = self.clone();
        std::thread::spawn(move || me.watch(generation, launched));
        Ok(())
    }

    /// Waits for the installer to exit and decides what that means.
    fn watch(&self, generation: u64, launched: Receiver<Launched>) {
        let result = match launched.recv_timeout(self.deps.ttl) {
            Ok(r) => r,
            Err(RecvTimeoutError::Timeout) => {
                // Nobody finished it: abandoned, its snapshot freed.
                let mut inner = self.lock();
                if inner.session.as_ref().is_some_and(|s| s.generation == generation) {
                    inner.generation += 1;
                    inner.session = None;
                }
                return;
            }
            Err(RecvTimeoutError::Disconnected) => {
                Launched { code: 1, error: Some("The installer could not be watched.".into()) }
            }
        };
        let ran_long_enough = {
            let mut inner = self.lock();
            let Some(s) = inner.session.as_mut().filter(|s| s.generation == generation && s.state == State::Installing)
            else {
                return;
            };
            if result.code != 0 || result.error.is_some() {
                s.before_files = None;
                s.state = State::Failed;
                s.error =
                    Some(result.error.unwrap_or_else(|| format!("The installer exited with code {}.", result.code)));
                return;
            }
            let ran = (self.deps.now)().saturating_sub(s.started_at);
            let long = ran >= self.deps.auto_finish.as_millis() as u64;
            if !long {
                s.state = State::Exited;
            }
            long
        };
        if ran_long_enough {
            self.analyze(generation);
        }
    }

    /// "Done installing": take the "after" snapshot now.
    pub fn finish(&self) {
        let generation = {
            let inner = self.lock();
            match &inner.session {
                Some(s) if matches!(s.state, State::Installing | State::Exited) => s.generation,
                _ => return,
            }
        };
        self.analyze(generation);
    }

    fn analyze(&self, generation: u64) {
        let (installer, started_at, before_state, before_files) = {
            let mut inner = self.lock();
            let Some(s) = inner.session.as_mut().filter(|s| s.generation == generation) else { return };
            if !matches!(s.state, State::Installing | State::Exited) {
                return;
            }
            s.state = State::Analyzing;
            (s.installer_path.clone(), s.started_at, s.before_state.take(), s.before_files.take())
        };
        if !self.deps.settle.is_zero() {
            std::thread::sleep(self.deps.settle);
        }
        let (Some(before_state), Some(before_files)) = (before_state, before_files) else {
            self.fail(generation, "no \"before\" picture was kept".into());
            return;
        };
        let after = (self.deps.capture_state)();
        let file_diff = (self.deps.diff_files)(&before_files);
        let state_diff = diff_state(&before_state, &after);
        let now = (self.deps.now)();
        let trace =
            build_trace(new_trace_id(), &installer, now, now.saturating_sub(started_at), &state_diff, &file_diff);
        if let Err(e) = (self.deps.save)(&trace) {
            self.fail(generation, e.to_string());
            return;
        }
        let mut inner = self.lock();
        if let Some(s) = inner.session.as_mut().filter(|s| s.generation == generation) {
            s.trace = Some(TraceInfo {
                id: trace.id.clone(),
                program_name: trace.program.as_ref().map(|p| p.name.clone()),
                file_count: trace.files.len(),
                registry_count: trace.registry.len(),
                task_count: trace.tasks.len(),
                service_count: trace.services.len(),
                partial: trace.partial,
            });
            s.state = State::Done;
        }
    }

    fn fail(&self, generation: u64, why: String) {
        let mut inner = self.lock();
        if let Some(s) = inner.session.as_mut().filter(|s| s.generation == generation) {
            s.before_files = None;
            s.state = State::Failed;
            s.error = Some(format!("The install could not be compared: {why}"));
        }
    }

    /// Abandons the monitor, whatever state it is in. Nothing is recorded.
    pub fn cancel(&self) {
        let mut inner = self.lock();
        inner.generation += 1;
        inner.session = None;
    }
}

/// Runs the installer through the shell, so a UAC prompt works, and answers
/// when it exits. A declined prompt or a file that cannot be started is code 3
/// with the reason. (3.x went through `Start-Process -Wait`.)
#[cfg(windows)]
pub fn launch_installer(path: &str) -> Receiver<Launched> {
    use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED};
    use windows::Win32::System::Threading::{INFINITE, WaitForSingleObject};
    use windows::Win32::UI::Shell::{SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{HSTRING, PCWSTR};

    let (tx, rx) = channel();
    let path = path.to_owned();
    std::thread::spawn(move || {
        let file = HSTRING::from(path.as_str());
        let mut info = SHELLEXECUTEINFOW {
            cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
            fMask: SEE_MASK_NOCLOSEPROCESS,
            lpFile: PCWSTR(file.as_ptr()),
            nShow: SW_SHOWNORMAL.0,
            ..Default::default()
        };
        // SAFETY: the string outlives the call; the process handle is closed.
        let answer = unsafe {
            match ShellExecuteExW(&mut info) {
                Err(e) => Launched {
                    code: 3,
                    error: Some(if e.code() == ERROR_CANCELLED.to_hresult() {
                        "The operation was canceled by the user.".to_owned()
                    } else {
                        e.message()
                    }),
                },
                Ok(()) => {
                    if !info.hProcess.is_invalid() {
                        WaitForSingleObject(info.hProcess, INFINITE);
                        let _ = CloseHandle(info.hProcess);
                    }
                    Launched { code: 0, error: None }
                }
            }
        };
        let _ = tx.send(answer);
    });
    rx
}

#[cfg(not(windows))]
pub fn launch_installer(_: &str) -> Receiver<Launched> {
    let (tx, rx) = channel();
    let _ = tx.send(Launched { code: 3, error: Some("Windows only".into()) });
    rx
}
