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
#[cfg(windows)]
pub fn export_key(key: &str, file: &Path) -> io::Result<()> {
    reg_exe(&["export", &to_reg_exe_path(key), &file.to_string_lossy(), "/y"])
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
