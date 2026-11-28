//! Install dates for the programs whose registry entry never declared one
//! (`services/installDates.js`): 72 of 132 here, so the column read as mostly
//! empty. Taken from the uninstall key's own last-write time, which Windows
//! records for every key. It is an approximation, and the row says so (a
//! muted date): an update that rewrites DisplayVersion rewrites the key too.

use std::collections::HashMap;

use super::model::Program;

/// Ticks of 100 ns between 1601-01-01 (FILETIME) and 1970-01-01.
const EPOCH_DIFF_TICKS: u64 = 116_444_736_000_000_000;

/// Earliest date an entry could plausibly describe. A key with no
/// meaningful write time reads back as 1601, and various APIs substitute
/// 1899 or 1970. None of those is an install.
const EARLIEST: &str = "1990-01-01";

/// `YYYY-MM-DD` out of whatever date text arrived, or `None` (`normalizeKeyDate`).
pub fn normalize_key_date(value: &str) -> Option<String> {
    let value = value.trim();
    let date = value.get(..10)?;
    let b = date.as_bytes();
    let shaped = b.iter().enumerate().all(|(i, c)| if i == 4 || i == 7 { *c == b'-' } else { c.is_ascii_digit() });
    let boundary_ok = value.len() == 10 || matches!(value.as_bytes()[10], b'T' | b' ');
    (shaped && boundary_ok && date >= EARLIEST).then(|| date.to_owned())
}

/// A FILETIME as the local calendar date, the way .NET's
/// `DateTime.FromFileTime(...).ToString('yyyy-MM-dd')` writes it: through
/// the time zone's rules for that date, DST included.
#[cfg(windows)]
pub fn filetime_to_local_date(ticks: u64) -> Option<String> {
    use windows::Win32::Foundation::{FILETIME, SYSTEMTIME};
    use windows::Win32::System::Time::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
    let ft = FILETIME { dwLowDateTime: ticks as u32, dwHighDateTime: (ticks >> 32) as u32 };
    let mut utc = SYSTEMTIME::default();
    let mut local = SYSTEMTIME::default();
    // SAFETY: both out parameters are valid SYSTEMTIMEs.
    unsafe {
        FileTimeToSystemTime(&ft, &mut utc).ok()?;
        SystemTimeToTzSpecificLocalTime(None, &utc, &mut local).ok()?;
    }
    normalize_key_date(&format!("{:04}-{:02}-{:02}", local.wYear, local.wMonth, local.wDay))
}

#[cfg(not(windows))]
pub fn filetime_to_local_date(_: u64) -> Option<String> {
    None
}

/// A `SystemTime` (a folder's creation time) as a FILETIME tick count.
pub fn system_time_to_ticks(time: std::time::SystemTime) -> Option<u64> {
    let since_unix = time.duration_since(std::time::UNIX_EPOCH).ok()?;
    Some(EPOCH_DIFF_TICKS + (since_unix.as_nanos() / 100) as u64)
}

/// The key's last-write time for a `HKLM:\...` / `HKCU:\...` path.
#[cfg(windows)]
fn key_date(registry_key: &str) -> Option<String> {
    use crate::winreg::{Key, Root};
    let (root, rest) = if let Some(r) = registry_key.strip_prefix(r"HKLM:\") {
        (Root::LocalMachine, r)
    } else {
        (Root::CurrentUser, registry_key.strip_prefix(r"HKCU:\")?)
    };
    filetime_to_local_date(Key::open(root, rest)?.last_write()?)
}

#[cfg(not(windows))]
fn key_date(_: &str) -> Option<String> {
    None
}

/// `{ programId: date }` for the programs with no declared InstallDate.
pub fn resolve_install_dates(programs: &[Program]) -> HashMap<String, String> {
    programs
        .iter()
        .filter(|p| p.install_date.is_none())
        .filter_map(|p| Some((p.id.clone(), key_date(p.registry_key.as_deref()?)?)))
        .collect()
}
