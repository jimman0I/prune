//! What a removed path held (`pathTally.js`).
//!
//! A folder's own size is 0 on Windows, so a folder is the sum of the files
//! inside it, at any depth. A link or junction counts as nothing and is
//! never followed: its target is not what a removal takes. A child that
//! cannot be read counts as nothing rather than failing the whole tally;
//! the path itself must exist.
use std::io;
use std::path::PathBuf;

use super::model::{Counts, MovedFile, RegistryTarget};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tally {
    pub bytes: u64,
    pub files: u64,
    pub is_directory: bool,
}

pub fn tally_path(path: &str) -> io::Result<Tally> {
    let meta = std::fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() {
        return Ok(Tally::default());
    }
    if !meta.is_dir() {
        return Ok(Tally { bytes: meta.len(), files: 1, is_directory: false });
    }
    let mut total = Tally { is_directory: true, ..Tally::default() };
    let mut stack = vec![PathBuf::from(path)];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            // `DirEntry::file_type` does not follow links, like Node's lstat.
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                stack.push(entry.path());
            } else if let Ok(m) = entry.metadata() {
                total.bytes += m.len();
                total.files += 1;
            }
        }
    }
    Ok(total)
}

/// The counts a removal reports, from what it removed (`removalCounts`).
pub fn removal_counts(files: &[MovedFile], registry: &[RegistryTarget]) -> Counts {
    let values = registry.iter().filter(|r| matches!(r, RegistryTarget::Value { .. })).count() as u64;
    Counts {
        folder_count: files.iter().filter(|f| f.is_directory).count() as u64,
        file_count: files
            .iter()
            .map(|f| if f.is_directory { f.file_count.unwrap_or(0) } else { f.file_count.unwrap_or(1) })
            .sum(),
        registry_key_count: registry.len() as u64 - values,
        registry_value_count: values,
    }
}
