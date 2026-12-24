//! Where Windows' own programs live. Prune runs elevated and is installed per
//! user, so a program started by bare name could be found in Prune's own
//! folder first (Windows searches the application's directory before
//! System32): every program Prune starts is given by its full path from here.

use std::path::PathBuf;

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
#[cfg(windows)]
pub fn open(file: &str, arguments: &str, folder: Option<&str>) -> Result<(), String> {
    use windows::Win32::UI::Shell::{SEE_MASK_FLAG_NO_UI, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
    use windows::core::{HSTRING, PCWSTR};

    let (file, arguments) = (HSTRING::from(file), HSTRING::from(arguments));
    let folder = folder.map(HSTRING::from);
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_FLAG_NO_UI,
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(arguments.as_ptr()),
        lpDirectory: folder.as_ref().map_or(PCWSTR::null(), |f| PCWSTR(f.as_ptr())),
        nShow: SW_SHOWNORMAL.0,
        ..Default::default()
    };
    // SAFETY: every string outlives the call.
    unsafe { ShellExecuteExW(&mut info) }.map_err(|e| e.message())
}

#[cfg(not(windows))]
pub fn open(_: &str, _: &str, _: Option<&str>) -> Result<(), String> {
    Err("Windows only".into())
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
