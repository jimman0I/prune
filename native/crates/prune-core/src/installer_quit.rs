//! Closing when Prune's installer asks (3.x `electron/installerQuit.cjs`).
//!
//! The installer runs without administrator rights, so Windows does not let it
//! close a Prune that has them. It leaves a file in Prune's folder instead, and
//! a running Prune that sees it closes itself. 3.x looked every second; here
//! Windows says when something in the folder changes, and nothing runs meanwhile.
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

pub const FLAG: &str = "installer-quit.flag";

/// The request, taken: whether one was made since `started`. One from before is
/// for a Prune that has already closed.
pub fn asked(dir: &Path, started: SystemTime) -> bool {
    let file = dir.join(FLAG);
    let Ok(made) = std::fs::metadata(&file).and_then(|m| m.modified()) else { return false };
    let _ = std::fs::remove_file(&file);
    made + Duration::from_secs(1) >= started
}

/// Calls `quit` once an installer asks. On a thread of its own, for as long as
/// Prune runs.
#[cfg(windows)]
pub fn watch(dir: PathBuf, quit: impl FnOnce() + Send + 'static) {
    use windows::Win32::Storage::FileSystem::{
        FILE_NOTIFY_CHANGE_FILE_NAME, FindCloseChangeNotification, FindFirstChangeNotificationW,
        FindNextChangeNotification,
    };
    use windows::Win32::System::Threading::{INFINITE, WaitForSingleObject};
    use windows::core::HSTRING;

    let started = SystemTime::now();
    let _ = std::fs::remove_file(dir.join(FLAG));
    let work = move || {
        let _ = std::fs::create_dir_all(&dir);
        // SAFETY: the path outlives the call; the handle is closed below.
        let Ok(changes) = (unsafe {
            FindFirstChangeNotificationW(&HSTRING::from(dir.as_os_str()), false, FILE_NOTIFY_CHANGE_FILE_NAME)
        }) else {
            return;
        };
        loop {
            // Looked at first: it can have come before the watch began.
            if asked(&dir, started) {
                quit();
                break;
            }
            // SAFETY: a live change handle.
            let next = unsafe {
                WaitForSingleObject(changes, INFINITE);
                FindNextChangeNotification(changes)
            };
            if next.is_err() {
                break;
            }
        }
        // SAFETY: opened above, closed once.
        let _ = unsafe { FindCloseChangeNotification(changes) };
    };
    let _ = std::thread::Builder::new().name("installer-quit".into()).spawn(work);
}

#[cfg(not(windows))]
pub fn watch(_: PathBuf, _: impl FnOnce() + Send + 'static) {}
