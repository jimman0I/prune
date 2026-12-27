//! The local disks: the fixed ones for the free-space wipe's drive picker (3.x
//! `services/localDrives.js`), and those with memory sticks for the pickers that
//! only read (3.x `services/drives.js`).
//!
//! The wipe takes fixed disks only: not a memory stick that might be pulled mid-wipe, not a
//! network share whose free space is someone else's, not an optical drive. A
//! locked (`BitLocker`) drive reports no size and is left out: there is nothing to
//! wipe on it.
use std::path::Path;

/// `DRIVE_REMOVABLE` and `DRIVE_FIXED`.
const REMOVABLE: u32 = 2;
const FIXED: u32 = 3;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixedDrive {
    /// `C:`.
    pub drive: String,
    pub label: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

/// A disk that can be looked through: fixed, or a memory stick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalDrive {
    pub disk: FixedDrive,
    pub removable: bool,
    /// The one Windows is on.
    pub system: bool,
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

/// Every drive of these kinds with a size, in letter order, and its kind. An
/// empty card reader has no size and is left out.
#[cfg(windows)]
fn drives_of(kinds: &[u32]) -> Vec<(FixedDrive, u32)> {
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
            let kind = unsafe { GetDriveTypeW(&wide) };
            if !kinds.contains(&kind) {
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
            Some((FixedDrive { drive, label, total_bytes, free_bytes: free_bytes.min(total_bytes) }, kind))
        })
        .collect()
}

#[cfg(not(windows))]
fn drives_of(_kinds: &[u32]) -> Vec<(FixedDrive, u32)> {
    Vec::new()
}

/// Every fixed drive with a size, in letter order.
pub fn list_fixed_drives() -> Vec<FixedDrive> {
    drives_of(&[FIXED]).into_iter().map(|(disk, _)| disk).collect()
}

/// Every drive a scan can be pointed at: no network shares (somebody else's
/// disk) and no optical drives (reading one spins it up).
pub fn list_local_drives() -> Vec<LocalDrive> {
    let system = std::env::var("SystemDrive").unwrap_or_default();
    let system = if drive_of(Path::new(&system)).is_empty() { "C:".to_owned() } else { system.to_ascii_uppercase() };
    drives_of(&[REMOVABLE, FIXED])
        .into_iter()
        .map(|(disk, kind)| LocalDrive { removable: kind == REMOVABLE, system: disk.drive == system, disk })
        .collect()
}

/// The number of the physical disk the volume `letter:` is on, as Windows'
/// disk list counts them. Asked with no access, so it takes no administrator.
/// `None` where one number does not say it: a volume spread over several disks.
#[cfg(windows)]
pub fn disk_number(letter: char) -> Option<u32> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::Win32::System::IO::DeviceIoControl;
    use windows::core::HSTRING;

    const IOCTL_STORAGE_GET_DEVICE_NUMBER: u32 = 0x002D_1080;
    if !letter.is_ascii_alphabetic() {
        return None;
    }
    let path = HSTRING::from(format!(r"\\.\{letter}:"));
    let share = FILE_SHARE_READ | FILE_SHARE_WRITE;
    // STORAGE_DEVICE_NUMBER: the device's type, its number, the partition.
    let mut answer = [0u32; 3];
    let mut returned = 0u32;
    // SAFETY: the handle is closed here; the answer's true length goes with it.
    let asked = unsafe {
        let volume = CreateFileW(&path, 0, share, None, OPEN_EXISTING, FILE_FLAGS_AND_ATTRIBUTES(0), None).ok()?;
        let asked = DeviceIoControl(
            volume,
            IOCTL_STORAGE_GET_DEVICE_NUMBER,
            None,
            0,
            Some(answer.as_mut_ptr().cast()),
            size_of_val(&answer) as u32,
            Some(&raw mut returned),
            None,
        );
        let _ = CloseHandle(volume);
        asked
    };
    (asked.is_ok() && returned as usize == size_of_val(&answer)).then_some(answer[1])
}

#[cfg(not(windows))]
pub fn disk_number(_letter: char) -> Option<u32> {
    None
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
