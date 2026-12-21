//! Prune restarting itself as administrator, on request (3.x
//! `electron/relaunchAdmin.cjs`).
//!
//! Some things only an elevated Prune can do without a prompt each time: read a
//! drive's file table for a fast Disk Map scan, read a window that itself runs
//! as administrator (Hunter). Starting Prune elevated once makes those
//! prompt-free.
//!
//! Elevation is a decision, so this is only ever reached from a button the
//! person pressed, and it can ask for exactly one thing: a restart. It cannot
//! name a program, a path or an argument: what is launched is this program's own
//! executable, and the only argument is the old process id the new instance
//! waits on.
//!
//! Order matters. The elevated instance is started FIRST and the old one quits
//! only if that worked: a declined prompt (the most common outcome) must leave
//! the running app exactly as it was. Two instances cannot hold the
//! single-instance claim at once, so the new one waits for the old to exit
//! before it claims it (see [`wait_for_exit`]).
use std::time::{Duration, Instant};

/// The command-line flag the new instance is started with.
pub const RELAUNCH_FLAG: &str = "--prune-relaunch-after";

/// How the request to restart as administrator went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestartOutcome {
    /// The elevated copy is starting: the caller should quit.
    Started,
    /// The person declined the Windows prompt. Nothing changed.
    Declined,
    Failed(String),
}

/// `--prune-relaunch-after=<pid>`.
pub fn relaunch_argument(pid: u32) -> String {
    format!("{RELAUNCH_FLAG}={pid}")
}

/// The pid after `--prune-relaunch-after=`, or `None`. Only digits, a sane
/// length and non-zero: this comes from the command line, and what it feeds is
/// a liveness check, nothing more.
pub fn parse_relaunch_arg(args: &[String]) -> Option<u32> {
    let prefix = format!("{RELAUNCH_FLAG}=");
    for arg in args {
        let Some(rest) = arg.strip_prefix(prefix.as_str()) else { continue };
        if (1..=9).contains(&rest.len()) && rest.bytes().all(|b| b.is_ascii_digit()) {
            let pid: u32 = rest.parse().ok()?;
            return (pid > 0).then_some(pid);
        }
    }
    None
}

/// Waits until `is_alive(pid)` says no, up to `timeout`. `false` when it gave
/// up: a start-up that hangs for ever on a process that will not die is worse
/// than one that tries anyway.
pub fn wait_for_exit(pid: u32, timeout: Duration, interval: Duration, is_alive: impl Fn(u32) -> bool) -> bool {
    let deadline = Instant::now() + timeout;
    while is_alive(pid) {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(interval);
    }
    true
}

/// The wait a restarted Prune makes for the instance that started it.
pub fn wait_for_parent(pid: u32) -> bool {
    wait_for_exit(pid, Duration::from_secs(15), Duration::from_millis(150), process_is_alive)
}

/// Whether a process is still running. A process that exists but cannot be
/// opened (it belongs to someone this one may not touch) still counts as alive.
#[cfg(windows)]
pub fn process_is_alive(pid: u32) -> bool {
    use windows::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED, WAIT_TIMEOUT};
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject};
    // SAFETY: the handle is closed below.
    unsafe {
        match OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            Ok(handle) => {
                let alive = WaitForSingleObject(handle, 0) == WAIT_TIMEOUT;
                let _ = CloseHandle(handle);
                alive
            }
            Err(e) => e.code() == ERROR_ACCESS_DENIED.to_hresult(),
        }
    }
}

#[cfg(not(windows))]
pub fn process_is_alive(_: u32) -> bool {
    false
}

/// Starts this program again, elevated, through the Windows prompt. Blocks
/// until the person answers it, so it runs on a worker thread.
#[cfg(windows)]
pub fn restart_elevated(own_pid: u32) -> RestartOutcome {
    use windows::Win32::Foundation::ERROR_CANCELLED;
    use windows::Win32::UI::Shell::{SEE_MASK_FLAG_NO_UI, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{HSTRING, PCWSTR};

    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(e) => return RestartOutcome::Failed(e.to_string()),
    };
    let verb = HSTRING::from("runas");
    let file = HSTRING::from(exe.as_os_str());
    let params = HSTRING::from(relaunch_argument(own_pid));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(params.as_ptr()),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: every string outlives the call.
    match unsafe { ShellExecuteExW(&mut info) } {
        Ok(()) => RestartOutcome::Started,
        Err(e) if e.code() == ERROR_CANCELLED.to_hresult() => RestartOutcome::Declined,
        Err(e) => {
            let message = e.message();
            RestartOutcome::Failed(if message.trim().is_empty() {
                "Windows could not start Prune as administrator.".to_owned()
            } else {
                message.trim().to_owned()
            })
        }
    }
}

#[cfg(not(windows))]
pub fn restart_elevated(_: u32) -> RestartOutcome {
    RestartOutcome::Failed("Windows only".into())
}
