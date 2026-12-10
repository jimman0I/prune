//! Bringing an uninstaller's own window to the front (3.x
//! `bringUninstallerToForeground`).
//!
//! A background process cannot hand focus to a window it starts, and the
//! grant `AllowSetForegroundWindow` gives is single-use: handed out before
//! the uninstaller even exists, it lost the race (3.x, SQLiteStudio's wizard
//! opened behind Prune's window). A self-relaunching uninstaller makes it
//! worse: the window that finally appears belongs to a different process.
//! So this polls: every 400 ms it walks the started process's current
//! descendants, looks for a visible, titled top-level window owned by any
//! of them, and grants and raises that exact window in the same breath.
//! It gives up after the timeout, or the moment the whole tree is gone.
//! Best effort: if it never finds a window, the uninstall goes on as it
//! would have without it.
use std::collections::HashSet;
use std::time::{Duration, Instant};

/// `root` and every process descended from it, from `(pid, parent)`
/// pairs. Empty when `root` itself is gone and has left no descendants.
pub fn descendants(pairs: &[(u32, u32)], root: u32) -> HashSet<u32> {
    let mut tree = HashSet::from([root]);
    let mut frontier = vec![root];
    while let Some(current) = frontier.pop() {
        for &(pid, parent) in pairs {
            if parent == current && pid != current && tree.insert(pid) {
                frontier.push(pid);
            }
        }
    }
    if pairs.iter().any(|&(pid, _)| tree.contains(&pid)) { tree } else { HashSet::new() }
}

/// The first `(window, visible, title length, owner)` that is visible,
/// titled and owned by the tree.
pub fn pick_window<W: Copy>(windows: &[(W, bool, i32, u32)], tree: &HashSet<u32>) -> Option<W> {
    windows.iter().find(|(_, visible, title, owner)| *visible && *title > 0 && tree.contains(owner)).map(|w| w.0)
}

#[cfg(windows)]
pub(crate) fn process_pairs() -> Vec<(u32, u32)> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    let mut pairs = Vec::new();
    // SAFETY: a snapshot walked and closed here.
    unsafe {
        let Ok(snapshot) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return pairs };
        let mut entry = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snapshot, &mut entry).is_ok();
        while more {
            pairs.push((entry.th32ProcessID, entry.th32ParentProcessID));
            more = Process32NextW(snapshot, &mut entry).is_ok();
        }
        let _ = CloseHandle(snapshot);
    }
    pairs
}

#[cfg(windows)]
fn top_windows() -> Vec<(windows::Win32::Foundation::HWND, bool, i32, u32)> {
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible,
    };
    use windows::core::BOOL;

    unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
        // SAFETY: lparam is the Vec handed to EnumWindows below.
        let found = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
        found.push(hwnd);
        BOOL(1)
    }
    let mut found: Vec<HWND> = Vec::new();
    // SAFETY: the callback only pushes into `found`, which outlives the call.
    unsafe {
        let _ = EnumWindows(Some(collect), LPARAM(&mut found as *mut Vec<HWND> as isize));
    }
    found
        .into_iter()
        .map(|hwnd| {
            let mut owner = 0u32;
            // SAFETY: plain queries on a window handle.
            unsafe {
                GetWindowThreadProcessId(hwnd, Some(&mut owner));
                (hwnd, IsWindowVisible(hwnd).as_bool(), GetWindowTextLengthW(hwnd), owner)
            }
        })
        .collect()
}

/// Polls for the tree's window and raises it. Returns when it did, when the
/// tree is gone, or after `timeout`.
#[cfg(windows)]
pub fn bring_to_front(root_pid: u32, timeout: Duration) {
    use windows::Win32::UI::WindowsAndMessaging::{
        ASFW_ANY, AllowSetForegroundWindow, SW_RESTORE, SetForegroundWindow, ShowWindow,
    };
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        let tree = descendants(&process_pairs(), root_pid);
        if tree.is_empty() {
            return;
        }
        if let Some(hwnd) = pick_window(&top_windows(), &tree) {
            // SAFETY: plain window calls on a handle just enumerated.
            unsafe {
                let _ = AllowSetForegroundWindow(ASFW_ANY);
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
            }
            return;
        }
        std::thread::sleep(Duration::from_millis(400));
    }
}

#[cfg(not(windows))]
pub fn bring_to_front(_root_pid: u32, _timeout: Duration) {}
