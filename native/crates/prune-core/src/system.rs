//! Where Windows' own programs live. Prune runs elevated and is installed per
//! user, so a program started by bare name could be found in Prune's own
//! folder first (Windows searches the application's directory before
//! System32): every program Prune starts is given by its full path from here.

use std::path::PathBuf;

use crate::uninstall::elevate::Elevation;

/// The System32 folder, as Windows reports it (`GetSystemDirectoryW`), never
/// from an environment variable the person's profile could change.
pub fn system_directory() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
        let mut dir = [0u16; 260];
        // SAFETY: the buffer is valid for its whole length for the call.
        let len = unsafe { GetSystemDirectoryW(Some(&mut dir)) } as usize;
        if len == 0 || len >= dir.len() {
            return None;
        }
        Some(PathBuf::from(std::ffi::OsString::from_wide(&dir[..len])))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// The Windows folder (`GetSystemWindowsDirectoryW`), where Explorer lives.
pub fn windows_directory() -> Option<PathBuf> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStringExt;
        use windows::Win32::System::SystemInformation::GetSystemWindowsDirectoryW;
        let mut dir = [0u16; 260];
        // SAFETY: the buffer is valid for its whole length for the call.
        let len = unsafe { GetSystemWindowsDirectoryW(Some(&mut dir)) } as usize;
        if len == 0 || len >= dir.len() {
            return None;
        }
        Some(PathBuf::from(std::ffi::OsString::from_wide(&dir[..len])))
    }
    #[cfg(not(windows))]
    {
        None
    }
}

/// Opens a program, a file or an address the way a double-click would.
pub fn open(file: &str, arguments: &str, folder: Option<&str>) -> Result<(), String> {
    launch(file, arguments, folder, false).map_err(|e| match e {
        Elevation::Cancelled => "The operation was canceled by the user.".into(),
        Elevation::Failed(why) => why,
    })
}

/// The same, as an administrator where `admin` says so. Answers once Windows has
/// started it, which is after its own prompt.
#[cfg(windows)]
pub fn launch(file: &str, arguments: &str, folder: Option<&str>, admin: bool) -> Result<(), Elevation> {
    use windows::Win32::Foundation::ERROR_CANCELLED;
    use windows::Win32::UI::Shell::{SEE_MASK_FLAG_NO_UI, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{HSTRING, PCWSTR};

    let (file, arguments) = (HSTRING::from(file), HSTRING::from(arguments));
    let folder = folder.map(HSTRING::from);
    let verb = admin.then(|| HSTRING::from("runas"));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI,
        lpVerb: verb.as_ref().map_or(PCWSTR::null(), |v| PCWSTR(v.as_ptr())),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(arguments.as_ptr()),
        lpDirectory: folder.as_ref().map_or(PCWSTR::null(), |f| PCWSTR(f.as_ptr())),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: every string outlives the call.
    unsafe { ShellExecuteExW(&mut info) }.map_err(|e| {
        if e.code() == ERROR_CANCELLED.to_hresult() { Elevation::Cancelled } else { Elevation::Failed(e.message()) }
    })
}

#[cfg(not(windows))]
pub fn launch(_: &str, _: &str, _: Option<&str>, _: bool) -> Result<(), Elevation> {
    Err(Elevation::Failed("Windows only".into()))
}

/// A program under System32 by its full path (`relative` as
/// `r"WindowsPowerShell\v1.0\powershell.exe"` or `"cmd.exe"`).
pub fn system_program(relative: &str) -> Option<PathBuf> {
    system_directory().map(|d| d.join(relative))
}

/// Windows PowerShell 5.1, the one every supported Windows ships.
pub fn powershell() -> Option<PathBuf> {
    system_program(r"WindowsPowerShell\v1.0\powershell.exe")
}

/// The PC's memory: `(free, total)` in bytes.
#[cfg(windows)]
pub fn memory() -> Option<(u64, u64)> {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: `status` is one MEMORYSTATUSEX that says how long it is.
    unsafe { GlobalMemoryStatusEx(&raw mut status) }.ok()?;
    Some((status.ullAvailPhys, status.ullTotalPhys))
}

#[cfg(not(windows))]
pub fn memory() -> Option<(u64, u64)> {
    None
}
