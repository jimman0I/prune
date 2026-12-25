//! For the tests that make a folder refuse to be read.

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::{
    AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_BACKUP_NAME, TOKEN_ADJUST_PRIVILEGES,
    TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};

/// Turns the backup privilege off in this process. Where it is on, as it is for
/// what GitHub's runners start, Windows lets a folder be read whatever its
/// permissions say, and there is no such thing as a denied one.
pub fn by_permissions_alone() {
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token).unwrap();
        let mut off = TOKEN_PRIVILEGES { PrivilegeCount: 1, Privileges: [LUID_AND_ATTRIBUTES::default()] };
        LookupPrivilegeValueW(None, SE_BACKUP_NAME, &mut off.Privileges[0].Luid).unwrap();
        // Answers Ok also where the account has no such privilege to turn off.
        AdjustTokenPrivileges(token, false, Some(&off), 0, None, None).unwrap();
        let _ = CloseHandle(token);
    }
}
