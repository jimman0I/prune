//! Registry backup, removal and restore, as Quarantine does them.
//!
//! Export and import go through Windows' own `reg.exe`: 3.2 restores a
//! batch with `reg import`, so the backup must be the `.reg` text `reg
//! export` writes, and Windows has no API that writes that format. Removal
//! goes through the registry API directly, the same thing `reg delete /f`
//! does, in the 64-bit view.
use std::io;
use std::path::Path;

/// `HKCU:\Software\X` (PowerShell's spelling) -> `HKCU\Software\X`
/// (reg.exe's); every other spelling reg.exe already accepts.
pub fn to_reg_exe_path(key: &str) -> String {
    for (ps, plain) in [("HKCU:", "HKCU"), ("HKLM:", "HKLM")] {
        if key.len() >= 5 && key[..5].eq_ignore_ascii_case(ps) {
            return format!(r"{plain}\{}", key[5..].trim_start_matches('\\'));
        }
    }
    key.to_owned()
}

#[cfg(windows)]
fn reg_exe(args: &[&str]) -> io::Result<()> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    let exe = crate::system::system_program("reg.exe").ok_or_else(|| io::Error::other("reg.exe was not found"))?;
    let out = std::process::Command::new(exe).args(args).creation_flags(CREATE_NO_WINDOW).output()?;
    if out.status.success() {
        Ok(())
    } else {
        let text = String::from_utf8_lossy(&out.stderr).trim().to_owned();
        Err(io::Error::other(if text.is_empty() { format!("reg {} failed", args[0]) } else { text }))
    }
}

/// `reg export <key> <file> /y`: the whole key, even when only one value of
/// it is being removed (there is no per-value export, and importing the key
/// back merges, so it cannot clobber a value added since).
///
/// Tried up to three times. `reg.exe` now and then reports "Unable to write to
/// the file" for a backup it is creating in a folder made milliseconds before
/// (seen about one run in ten under test, never with the same file written a
/// moment later): a transient file-system hiccup, and the export is
/// idempotent (`/y` overwrites). A backup that fails to write means the key is
/// kept and the failure reported, which is safe but needlessly loses a removal,
/// so a retry is cheap insurance. A key that is not there is not retried: it
/// will not appear.
#[cfg(windows)]
pub fn export_key(key: &str, file: &Path) -> io::Result<()> {
    let (key, file) = (to_reg_exe_path(key), file.to_string_lossy().into_owned());
    let mut last = None;
    for attempt in 0..3u64 {
        match reg_exe(&["export", &key, &file, "/y"]) {
            Ok(()) => return Ok(()),
            Err(e) if e.to_string().to_lowercase().contains("unable to find") => return Err(e),
            Err(e) => {
                last = Some(e);
                std::thread::sleep(std::time::Duration::from_millis(50 * (attempt + 1)));
            }
        }
    }
    Err(last.unwrap_or_else(|| io::Error::other("reg export failed")))
}

#[cfg(windows)]
pub fn import_file(file: &Path) -> io::Result<()> {
    reg_exe(&["import", &file.to_string_lossy()])
}

/// The hive and the rest of a key path, the rest exactly as written. A key
/// name may hold `/` and any letters; the delete has to reach the very key
/// that was exported, so only the hive's own spelling is normalised.
pub fn split_hive(key: &str) -> Option<(&'static str, String)> {
    let key = key.trim();
    let (hive, rest) = key.split_once('\\')?;
    let hive = match hive.trim_end_matches(':').to_ascii_uppercase().as_str() {
        "HKLM" | "HKEY_LOCAL_MACHINE" => "HKLM",
        "HKCU" | "HKEY_CURRENT_USER" => "HKCU",
        "HKU" | "HKEY_USERS" => "HKU",
        _ => return None,
    };
    let rest = rest.trim_matches('\\');
    (!rest.is_empty()).then(|| (hive, rest.to_owned()))
}

#[cfg(windows)]
fn root_and_sub(key: &str) -> io::Result<(windows::Win32::System::Registry::HKEY, String)> {
    use windows::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, HKEY_USERS};
    let (hive, rest) = split_hive(key).ok_or_else(|| io::Error::other("not a hive Prune removes from"))?;
    let root = match hive {
        "HKLM" => HKEY_LOCAL_MACHINE,
        "HKCU" => HKEY_CURRENT_USER,
        _ => HKEY_USERS,
    };
    Ok((root, rest))
}

#[cfg(windows)]
fn status(code: windows::Win32::Foundation::WIN32_ERROR) -> io::Result<()> {
    if code.is_ok() { Ok(()) } else { Err(io::Error::from_raw_os_error(code.0 as i32)) }
}

/// Whether a registry key (or, with `value`, one value inside it) is there:
/// read through the registry API in the 64-bit view, the same view the delete
/// uses, with nothing spawned. A key that cannot be opened for any reason
/// (missing, access denied, not a hive Prune reads) reads as absent, which is
/// what `reg query` gave 3.x. Value names are case-insensitive, as the registry is.
#[cfg(windows)]
pub fn key_has_value(key: &str, value: Option<&str>) -> bool {
    use windows::Win32::System::Registry::{
        HKEY, KEY_READ, KEY_WOW64_64KEY, RegCloseKey, RegOpenKeyExW, RegQueryValueExW,
    };
    use windows::core::HSTRING;
    let Ok((root, sub)) = root_and_sub(key) else { return false };
    let mut handle = HKEY::default();
    // SAFETY: a predefined root handle, a NUL-terminated subkey, and a handle closed below.
    unsafe {
        if RegOpenKeyExW(root, &HSTRING::from(sub), None, KEY_READ | KEY_WOW64_64KEY, &mut handle).is_err() {
            return false;
        }
        let found = match value {
            None => true,
            Some(name) => RegQueryValueExW(handle, &HSTRING::from(name), None, None, None, None).is_ok(),
        };
        let _ = RegCloseKey(handle);
        found
    }
}

/// The key and everything under it.
#[cfg(windows)]
pub fn delete_key(key: &str) -> io::Result<()> {
    use windows::Win32::System::Registry::{KEY_WOW64_64KEY, RegDeleteKeyExW, RegDeleteTreeW};
    use windows::core::HSTRING;
    let (root, sub) = root_and_sub(key)?;
    let sub = HSTRING::from(sub);
    // SAFETY: a predefined root handle and a NUL-terminated subkey path.
    unsafe {
        status(RegDeleteTreeW(root, &sub))?;
        let last = RegDeleteKeyExW(root, &sub, KEY_WOW64_64KEY.0, None);
        // RegDeleteTree may already have removed the key itself.
        if last.is_err() && last != windows::Win32::Foundation::ERROR_FILE_NOT_FOUND {
            return status(last);
        }
    }
    Ok(())
}

/// One value, leaving the key and its other values.
#[cfg(windows)]
pub fn delete_value(key: &str, value: &str) -> io::Result<()> {
    use windows::Win32::System::Registry::RegDeleteKeyValueW;
    use windows::core::HSTRING;
    let (root, sub) = root_and_sub(key)?;
    // SAFETY: a predefined root handle and NUL-terminated strings.
    unsafe { status(RegDeleteKeyValueW(root, &HSTRING::from(sub), &HSTRING::from(value))) }
}

#[cfg(not(windows))]
pub fn export_key(_: &str, _: &Path) -> io::Result<()> {
    Err(io::Error::other("Windows only"))
}
#[cfg(not(windows))]
pub fn import_file(_: &Path) -> io::Result<()> {
    Err(io::Error::other("Windows only"))
}
#[cfg(not(windows))]
pub fn delete_key(_: &str) -> io::Result<()> {
    Err(io::Error::other("Windows only"))
}
#[cfg(not(windows))]
pub fn delete_value(_: &str, _: &str) -> io::Result<()> {
    Err(io::Error::other("Windows only"))
}
#[cfg(not(windows))]
pub fn key_has_value(_: &str, _: Option<&str>) -> bool {
    false
}
