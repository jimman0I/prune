//! Hunter: which program does that window belong to (3.x `hunter.js` and
//! `hunterMatch.js`).
//!
//! The crosshair itself is the app's (`prune-app/src/hunter_widget.rs`): a
//! small window the person drags and drops. When it is dropped the app reads
//! the pointer once and asks this module about that one point, which does
//! exactly three lookups for fixed coordinates: the window at the point
//! (`WindowFromPoint`), its top-level window (`GetAncestor`) and the process
//! that owns it (`GetWindowThreadProcessId`), then reads that process's
//! executable path.
//!
//! What it deliberately does not do, as in 3.x, because that is how a
//! keylogger or a click-stealer looks to antivirus: it never polls, never
//! reads the keyboard or the pointer, never installs a hook and never draws
//! an overlay. `tests/hunter_no_polling.rs` keeps it that way.
//!
//! Limits, stated as 3.x states them: a Store app's window belongs to
//! `ApplicationFrameHost`, so it names that host, and a window of an elevated
//! program may not be describable from a standard-rights process
//! (`Hunt::Unreadable`).
use super::model::{Program, Source};
use super::protection::{Env, footprints_of, os_component_refusal};

/// Screen coordinates are 32-bit, but no desktop is larger than this; the
/// bound only stops nonsense, it does not describe a real monitor layout.
pub const COORD_LIMIT: i32 = 100_000;

/// A point with both coordinates within bounds.
pub fn valid_point(x: i32, y: i32) -> bool {
    x.abs() <= COORD_LIMIT && y.abs() <= COORD_LIMIT
}

/// What is at a screen point.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Hunt {
    /// A window and the program file behind it.
    Picked(Picked),
    /// The desktop, the taskbar, no window.
    Nothing,
    /// A window whose program Windows would not describe, usually because it
    /// runs as administrator and Prune does not.
    Unreadable {
        pid: Option<u32>,
        name: Option<String>,
    },
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picked {
    pub pid: u32,
    pub exe_path: String,
    pub name: Option<String>,
    pub title: String,
}

/// The desktop and the taskbar belong to Explorer, which would answer
/// "Windows". They are not a program the person meant.
pub fn is_shell_surface(class: &str) -> bool {
    ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"].contains(&class)
}

/// The answer for one window, from what Windows said about it: a pick with no
/// executable path is unreadable, since there is no program to match, end or
/// open (3.x `parseHunterOutput`).
pub fn classify(class: &str, pid: u32, exe_path: Option<String>, name: Option<String>, title: String) -> Hunt {
    if is_shell_surface(class) {
        return Hunt::Nothing;
    }
    if pid == 0 {
        return Hunt::Failed("The window's process could not be found.".into());
    }
    match exe_path.filter(|p| !p.is_empty()) {
        Some(exe_path) => Hunt::Picked(Picked { pid, exe_path, name, title }),
        None => Hunt::Unreadable { pid: Some(pid), name },
    }
}

/// What is at this screen point (physical pixels).
#[cfg(windows)]
pub fn hunt_at_point(x: i32, y: i32) -> Hunt {
    use windows::Win32::Foundation::{CloseHandle, HWND, POINT};
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
    use windows::Win32::UI::WindowsAndMessaging::{
        GA_ROOT, GetAncestor, GetClassNameW, GetWindowTextW, GetWindowThreadProcessId, WindowFromPoint,
    };
    use windows::core::PWSTR;

    if !valid_point(x, y) {
        return Hunt::Failed("A point needs whole-number coordinates within the screen.".into());
    }
    // SAFETY: plain lookups on a window handle the system just returned; the
    // buffers are the sizes given; the process handle is closed.
    unsafe {
        // The coordinates are physical pixels. Without this a scaled display
        // would read them as logical ones and land on the wrong window. It
        // changes how the point is read, nothing else.
        let _ = SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let window = WindowFromPoint(POINT { x, y });
        if window.0.is_null() {
            return Hunt::Nothing;
        }
        let mut root = GetAncestor(window, GA_ROOT);
        if root == HWND::default() {
            root = window;
        }
        let mut class = [0u16; 256];
        let n = GetClassNameW(root, &mut class).max(0) as usize;
        let class = String::from_utf16_lossy(&class[..n]);
        let mut title = [0u16; 512];
        let t = GetWindowTextW(root, &mut title).max(0) as usize;
        let title = String::from_utf16_lossy(&title[..t]);

        let mut pid = 0u32;
        GetWindowThreadProcessId(root, Some(&mut pid));
        let mut exe_path = None;
        if let Ok(process) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
            let mut buffer = vec![0u16; 32_768];
            let mut size = buffer.len() as u32;
            if QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut size).is_ok() {
                exe_path = Some(String::from_utf16_lossy(&buffer[..size as usize]));
            }
            let _ = CloseHandle(process);
        }
        let name = exe_path.as_deref().and_then(|p| p.rsplit(['\\', '/']).next()).map(str::to_owned);
        classify(&class, pid, exe_path, name, title)
    }
}

#[cfg(not(windows))]
pub fn hunt_at_point(_: i32, _: i32) -> Hunt {
    Hunt::Failed("Windows only".into())
}

// ------------------------------------------------------------------ matching

/// 3.x's `norm`: one separator, none trailing, lower case.
fn norm(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    let mut after_separator = false;
    for c in path.chars() {
        if c == '\\' || c == '/' {
            if !after_separator {
                out.push('\\');
            }
            after_separator = true;
        } else {
            out.extend(c.to_lowercase());
            after_separator = false;
        }
    }
    out.trim_end_matches('\\').to_owned()
}

fn is_under(path: &str, dir: &str) -> bool {
    let (p, d) = (norm(path), norm(dir));
    p == d || p.starts_with(&format!("{d}\\"))
}

/// A startup entry that launches an executable: what Hunter needs of one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StartupEntry {
    pub id: String,
    pub name: String,
    pub executable: Option<String>,
    pub enabled: bool,
}

impl From<crate::startup::model::Item> for StartupEntry {
    fn from(item: crate::startup::model::Item) -> Self {
        StartupEntry { id: item.id, name: item.name, executable: item.executable, enabled: item.enabled }
    }
}

/// Which installed program a window's executable belongs to, and which
/// startup entries launch it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Matched {
    /// Index into the programs given.
    pub program: Option<usize>,
    pub startup: Vec<StartupEntry>,
}

/// A program owns an executable when it sits in a folder the program says is
/// its own (InstallLocation, or the folders of its icon and uninstaller: see
/// `footprints_of`). When programs nest, the deepest folder wins. A Store app
/// is matched by its package folder. Anything in Windows is never matched to
/// a program, however it is registered.
pub fn match_hunted(exe: &str, programs: &[Program], startup: &[StartupEntry], env: &Env) -> Matched {
    let bytes = exe.as_bytes();
    let drive_path =
        bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && matches!(bytes[2], b'\\' | b'/');
    if !drive_path {
        return Matched::default();
    }
    let startup: Vec<StartupEntry> =
        startup.iter().filter(|s| s.executable.as_deref().is_some_and(|e| norm(e) == norm(exe))).cloned().collect();
    if env.system_root.as_deref().is_some_and(|root| is_under(exe, root)) {
        return Matched { program: None, startup };
    }
    // The deepest folder wins. On a tie, the better claim wins:
    //   2  the program's own InstallLocation is that folder;
    //   1  the program is named for the folder (or for the file being matched):
    //      Steam, in the "Steam" folder, for steam.exe;
    //   0  it only has its icon or uninstaller there.
    // Every Steam game's uninstall command is `steam.exe steam://uninstall/<id>`
    // and Steam registers no InstallLocation of its own, so every game "owned"
    // Steam's folder as much as Steam did and the first in the list won the
    // tie: dropping steam.exe on Prune offered to uninstall Warframe.
    let compact = |text: &str| -> String { text.to_lowercase().chars().filter(char::is_ascii_alphanumeric).collect() };
    let related = |a: &str, b: &str| a.len() >= 3 && b.len() >= 3 && (a.contains(b) || b.contains(a));
    let file = exe.rsplit(['\\', '/']).next().unwrap_or(exe);
    let stem = compact(file.rsplit_once('.').map_or(file, |(s, _)| s));
    let mut best: Option<usize> = None;
    let mut best_length = 0usize;
    let mut best_rank = 0u8;
    let mut found = false;
    for (i, program) in programs.iter().enumerate() {
        let dirs = match (&program.source, &program.install_location) {
            (Source::Store, Some(location)) => vec![location.clone()],
            _ => footprints_of(program, env),
        };
        let location =
            program.install_location.as_deref().map(|l| norm(l.trim().trim_matches('"'))).unwrap_or_default();
        let name = compact(&program.name);
        for dir in dirs {
            if !is_under(exe, &dir) {
                continue;
            }
            let length = norm(&dir).len();
            let leaf = compact(dir.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or(""));
            let rank = if !location.is_empty() && norm(&dir) == location {
                2
            } else if related(&name, &leaf) || related(&name, &stem) {
                1
            } else {
                0
            };
            if !found || length > best_length || (length == best_length && rank > best_rank) {
                best = Some(i);
                best_length = length;
                best_rank = rank;
                found = true;
            }
        }
    }
    Matched { program: best, startup }
}

// ---------------------------------------------------------------- end process

/// Prune's own identity, for the refusal.
#[derive(Debug, Clone)]
pub struct SelfInfo {
    pub pid: u32,
    pub parent: Option<u32>,
    pub exe: String,
}

impl SelfInfo {
    pub fn current() -> SelfInfo {
        SelfInfo {
            pid: std::process::id(),
            parent: parent_pid(std::process::id()),
            exe: std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default(),
        }
    }
}

#[cfg(windows)]
fn parent_pid(pid: u32) -> Option<u32> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
    };
    // SAFETY: the snapshot is closed; the entry's size is set before use.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0).ok()?;
        let mut entry = PROCESSENTRY32W { dwSize: std::mem::size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut found = None;
        if Process32FirstW(snapshot, &mut entry).is_ok() {
            loop {
                if entry.th32ProcessID == pid {
                    found = Some(entry.th32ParentProcessID);
                    break;
                }
                if Process32NextW(snapshot, &mut entry).is_err() {
                    break;
                }
            }
        }
        let _ = CloseHandle(snapshot);
        found
    }
}

#[cfg(not(windows))]
fn parent_pid(_: u32) -> Option<u32> {
    None
}

/// Why this process must not be ended from Hunter, or `None`. Prune's own
/// processes, Windows' processes, and anything whose path is unknown; System,
/// Idle and pid 0/4 are included by the last rule.
pub fn end_process_refusal(pid: u32, exe: &str, me: &SelfInfo, env: &Env) -> Option<&'static str> {
    if pid <= 4 {
        return Some("That process cannot be ended.");
    }
    if pid == me.pid || Some(pid) == me.parent {
        return Some("That is Prune itself.");
    }
    let bytes = exe.as_bytes();
    if !(bytes.len() >= 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && matches!(bytes[2], b'\\' | b'/')) {
        return Some("Its program file could not be identified.");
    }
    if norm(exe) == norm(&me.exe) || norm(exe).ends_with("\\prune.exe") {
        return Some("That is Prune itself.");
    }
    if env.system_root.as_deref().is_some_and(|root| is_under(exe, root)) {
        return Some("That is part of Windows.");
    }
    if os_component_refusal(exe, env).is_some() {
        return Some("That is part of Windows.");
    }
    None
}

/// Ends one process Hunter named. The pid alone is not trusted: it is looked
/// up again and must still be running the same executable, because a pid is
/// reused the moment its process exits.
pub fn end_hunted_process_with(
    pid: u32,
    exe: &str,
    me: &SelfInfo,
    env: &Env,
    lookup: &dyn Fn(u32) -> Option<String>,
    kill: &dyn Fn(u32) -> Result<(), String>,
) -> Result<(), String> {
    if let Some(why) = end_process_refusal(pid, exe, me, env) {
        return Err(why.into());
    }
    let Some(current) = lookup(pid) else { return Err("That process is no longer running.".into()) };
    if current.to_lowercase() != exe.to_lowercase() {
        return Err("That process is no longer the same program.".into());
    }
    kill(pid).map_err(|e| format!("Windows would not end it: {e}"))
}

pub fn end_hunted_process(pid: u32, exe: &str) -> Result<(), String> {
    end_hunted_process_with(pid, exe, &SelfInfo::current(), &Env::from_env(), &process_path, &kill_tree)
}

/// A process's executable path, or `None` if it is gone or unreadable.
#[cfg(windows)]
pub fn process_path(pid: u32) -> Option<String> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{
        OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
    };
    use windows::core::PWSTR;
    // SAFETY: the handle is closed; the buffer is the size given.
    unsafe {
        let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buffer = vec![0u16; 32_768];
        let mut size = buffer.len() as u32;
        let ok = QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut size).is_ok();
        let _ = CloseHandle(process);
        ok.then(|| String::from_utf16_lossy(&buffer[..size as usize]))
    }
}

#[cfg(not(windows))]
pub fn process_path(_: u32) -> Option<String> {
    None
}

/// `/T` ends the program's own child processes too; `/F` because a program
/// that is asked politely and refuses is what the person is hunting.
fn kill_tree(pid: u32) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let exe = crate::system::system_program("taskkill.exe").ok_or("taskkill.exe was not found")?;
        let out = std::process::Command::new(exe)
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .creation_flags(0x0800_0000)
            .output()
            .map_err(|e| e.to_string())?;
        if out.status.success() {
            Ok(())
        } else {
            let text = String::from_utf8_lossy(&out.stderr).trim().to_owned();
            Err(if text.is_empty() { format!("exit code {:?}", out.status.code()) } else { text })
        }
    }
    #[cfg(not(windows))]
    {
        let _ = pid;
        Err("Windows only".into())
    }
}

/// Windows' own Properties sheet for a file: version, company, signatures,
/// compatibility. Asynchronous: the shell shows it on its own thread.
#[cfg(windows)]
pub fn show_file_properties(path: &str) -> Result<(), String> {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::Shell::{SHOP_FILEPATH, SHObjectProperties};
    use windows::core::HSTRING;
    // SAFETY: the strings outlive the call.
    let ok = unsafe { SHObjectProperties(Some(HWND::default()), SHOP_FILEPATH, &HSTRING::from(path), None) };
    if ok.as_bool() { Ok(()) } else { Err("Windows would not open it.".into()) }
}

#[cfg(not(windows))]
pub fn show_file_properties(_: &str) -> Result<(), String> {
    Err("Windows only".into())
}

/// Explorer, with this file selected (3.x `revealInExplorer`).
#[cfg(windows)]
pub fn reveal_in_explorer(path: &str) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    let explorer = crate::system::system_directory()
        .map(|d| d.join("..").join("explorer.exe"))
        .ok_or("explorer.exe was not found")?;
    // `/select,"path"`: one argument Explorer reads itself, quotes and all.
    std::process::Command::new(explorer)
        .raw_arg(format!(r#"/select,"{path}""#))
        .spawn()
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[cfg(not(windows))]
pub fn reveal_in_explorer(_: &str) -> Result<(), String> {
    Err("Windows only".into())
}
