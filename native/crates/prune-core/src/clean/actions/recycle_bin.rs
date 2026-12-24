//! The `recyclebin.empty` action: empties this account's Recycle Bin, the way
//! Explorer's own "Empty Recycle Bin" does (3.x `recycleBinEmpty.js`).
//!
//! It is not a `delete` over `$Recycle.Bin`: the built-in exclusions rightly
//! keep every rule out of that folder, so such a rule never took a single file.
//! Nor would lifting the exclusion do: an administrator's clean would empty every
//! other account's bin too, and moving a bin into Quarantine frees nothing.
//!
//! The removal setting is therefore not consulted (these files were already
//! deleted once), nor is "ignore the last N hours", which protects a file some
//! program is still writing. "Overwrite before deleting" is: the files are
//! destroyed here.
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::{ActionResult, Hooks};
use crate::clean::guards::{CleanGuards, Held};
use crate::removal::permanent::Candidate;

/// What is in the bin.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bin {
    pub size_bytes: u64,
    pub items: Vec<Candidate>,
}

/// This account's bin folder on each local drive (no network shares: a
/// disconnected one must not hold up a scan).
pub fn own_folders() -> Vec<PathBuf> {
    #[cfg(windows)]
    if let Some(sid) = crate::programs::accounts::current_user_sid() {
        return crate::clean::local_drives::list_local_drives()
            .into_iter()
            .map(|d| PathBuf::from(format!(r"{}\$Recycle.Bin\{sid}", d.disk.drive)))
            .collect();
    }
    Vec::new()
}

/// The bytes and files under `path`; a link counts as nothing and is not followed.
fn weigh(path: &Path) -> (u64, u64) {
    let Ok(meta) = fs::symlink_metadata(path) else { return (0, 0) };
    if meta.is_file() {
        return (meta.len(), 1);
    }
    if !meta.is_dir() {
        return (0, 0);
    }
    let Ok(entries) = fs::read_dir(path) else { return (0, 0) };
    entries.flatten().map(|e| weigh(&e.path())).fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1))
}

/// Counted as Explorer counts it. Windows keeps a deleted item as `$R...` (the
/// file or folder itself) beside a small `$I...` that says where it came from;
/// only the first is something a person deleted.
pub fn measure(folders: &[PathBuf]) -> Bin {
    let mut bin = Bin::default();
    for folder in folders {
        // Never used on that drive: nothing in it.
        let Ok(entries) = fs::read_dir(folder) else { continue };
        for entry in entries.flatten() {
            if !entry.file_name().to_string_lossy().to_uppercase().starts_with("$R") {
                continue;
            }
            let (size_bytes, file_count) = weigh(&entry.path());
            bin.size_bytes += size_bytes;
            bin.items.push(Candidate {
                path: entry.path().display().to_string(),
                size_bytes,
                is_directory: entry.file_type().is_ok_and(|t| t.is_dir()),
                file_count,
            });
        }
    }
    bin
}

/// Has Windows empty the bin on every drive, asking and showing nothing. Its
/// answer is an error for a bin that is already empty, so the caller measures
/// what is left rather than trusting it.
#[cfg(windows)]
pub fn empty() -> io::Result<()> {
    use windows::Win32::UI::Shell::{SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND, SHEmptyRecycleBinW};
    use windows::core::PCWSTR;
    // SAFETY: no window and no root are both allowed: every drive, silently.
    unsafe { SHEmptyRecycleBinW(None, PCWSTR::null(), SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND) }
        .map_err(io::Error::other)
}

#[cfg(not(windows))]
pub fn empty() -> io::Result<()> {
    Err(io::Error::from(io::ErrorKind::Unsupported))
}

/// Empties it for real, then says what went.
pub fn execute(guards: &CleanGuards, hooks: &Hooks) -> ActionResult {
    let folders = (hooks.bin_folders)();
    let before = measure(&folders);
    let mut result = ActionResult::default();
    if before.items.is_empty() {
        return result;
    }
    if guards.overwrite_passes > 0 {
        let (_, failed) = (hooks.remove)(&before.items, guards.overwrite_passes);
        if !failed.is_empty() {
            // Emptying now would delete them without the overwriting that was asked for.
            result.freed_bytes = before.size_bytes.saturating_sub(measure(&folders).size_bytes);
            result.skipped = failed.into_iter().map(|f| Held { path: f.path, reason: f.reason }).collect();
            return result;
        }
    }
    let answer = (hooks.empty_bin)();
    let after = measure(&folders);
    // What actually went, not what was asked for.
    result.freed_bytes = before.size_bytes.saturating_sub(after.size_bytes);
    let left = after.items.len();
    if left > 0 {
        let items = if left == 1 { "item" } else { "items" };
        let why = answer.err().map(|e| format!(": {e}")).unwrap_or_default();
        result.error = Some(format!("Windows left {left} {items} in the Recycle Bin{why}"));
    }
    result
}
