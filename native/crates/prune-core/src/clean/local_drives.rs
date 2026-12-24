//! The local fixed disks, for the free-space wipe's drive picker (3.x
//! `services/localDrives.js`).
//!
//! Fixed disks only: not a memory stick that might be pulled mid-wipe, not a
//! network share whose free space is someone else's, not an optical drive. A
//! locked (`BitLocker`) drive reports no size and is left out: there is nothing to
//! wipe on it.
use std::path::Path;

/// `DRIVE_FIXED`.
const FIXED: u32 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedDrive {
    /// `C:`.
    pub drive: String,
    pub label: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

/// What is free (to this account) and what there is in all, on the drive holding
/// the existing folder `path`.
#[cfg(windows)]
pub fn drive_space(path: &Path) -> std::io::Result<(u64, u64)> {
    use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    use windows::core::HSTRING;
    let (mut free, mut total) = (0u64, 0u64);
    // SAFETY: both out parameters are valid for the call.
    unsafe { GetDiskFreeSpaceExW(&HSTRING::from(path), Some(&raw mut free), Some(&raw mut total), None) }
        .map_err(std::io::Error::other)?;
    Ok((free, total))
}

#[cfg(not(windows))]
pub fn drive_space(_path: &Path) -> std::io::Result<(u64, u64)> {
    Err(std::io::Error::from(std::io::ErrorKind::Unsupported))
}

/// Every fixed drive with a size, in letter order.
#[cfg(windows)]
pub fn list_fixed_drives() -> Vec<FixedDrive> {
    use windows::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW};
    use windows::core::HSTRING;
    // SAFETY: takes nothing and returns a bit per letter.
    let letters = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|i| letters & (1 << i) != 0)
        .filter_map(|i| {
            let drive = format!("{}:", char::from(b'A' + i));
            let root = format!(r"{drive}\");
            let wide = HSTRING::from(root.as_str());
            // SAFETY: a terminated string.
            if unsafe { GetDriveTypeW(&wide) } != FIXED {
                return None;
            }
            let (free_bytes, total_bytes) = drive_space(Path::new(&root)).ok()?;
            if total_bytes == 0 {
                return None;
            }
            let mut name = [0u16; 261];
            // SAFETY: the buffer's length goes with it; the other outputs are not asked for.
            let named = unsafe { GetVolumeInformationW(&wide, Some(&mut name), None, None, None, None) };
            let label = match named {
                Ok(()) => {
                    let end = name.iter().position(|c| *c == 0).unwrap_or(name.len());
                    String::from_utf16_lossy(&name[..end]).trim().to_owned()
                }
                Err(_) => String::new(),
            };
            Some(FixedDrive { drive, label, total_bytes, free_bytes: free_bytes.min(total_bytes) })
        })
        .collect()
}

#[cfg(not(windows))]
pub fn list_fixed_drives() -> Vec<FixedDrive> {
    Vec::new()
}

/// The drive letter and colon a path starts with, upper case; empty when it has none.
pub fn drive_of(path: &Path) -> String {
    let text = path.to_string_lossy();
    let bytes = text.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        text[..2].to_ascii_uppercase()
    } else {
        String::new()
    }
}

/// The drive Prune keeps its settings on: the one the wipe uses when none is
/// chosen, so nothing is ever created at the root of `C:`.
pub fn profile_drive() -> String {
    drive_of(&crate::settings::settings_path())
}
