//! Where startup entries live.
use std::path::PathBuf;

/// One registry key Windows starts programs from, as 3.x spells it (its
/// PowerShell path travels into Quarantine's manifest).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunKey {
    pub path: &'static str,
    pub location: &'static str,
}

impl RunKey {
    pub fn machine(&self) -> bool {
        self.path.starts_with("HKLM")
    }
}

const fn key(path: &'static str, location: &'static str) -> RunKey {
    RunKey { path, location }
}

pub const RUN_KEYS: [RunKey; 8] = [
    key(r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run", "Run"),
    key(r"HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Run", "Run (32-bit)"),
    key(r"HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Run", "Run"),
    key(r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce", "RunOnce"),
    key(r"HKLM:\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\RunOnce", "RunOnce (32-bit)"),
    key(r"HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\RunOnce", "RunOnce"),
    key(r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer\Run", "Run (policy)"),
    key(r"HKCU:\SOFTWARE\Microsoft\Windows\CurrentVersion\Policies\Explorer\Run", "Run (policy)"),
];

/// Store apps' own startup tasks: `<package family>\<task>`, with a `State`.
pub const APPX_ROOT: &str =
    r"SOFTWARE\Classes\Local Settings\Software\Microsoft\Windows\CurrentVersion\AppModel\SystemAppData";

/// The Startup folder, for this user or for everyone.
#[cfg(windows)]
pub fn startup_folder(machine: bool) -> Option<PathBuf> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_CommonStartup, FOLDERID_Startup, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
    let id = if machine { &FOLDERID_CommonStartup } else { &FOLDERID_Startup };
    // SAFETY: Windows allocates the string; it is copied, then freed once.
    unsafe {
        let raw = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let path = raw.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(raw.as_ptr().cast()));
        path
    }
}

#[cfg(not(windows))]
pub fn startup_folder(_: bool) -> Option<PathBuf> {
    None
}
