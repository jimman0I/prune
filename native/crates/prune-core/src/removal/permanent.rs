//! Deleting outright (3.x `removePermanently`): the one place in the app
//! that does. Uninstall's "Delete permanently" comes through here, and
//! Deep Clean's "Delete now" will (Phase 3), so there is a single
//! implementation of what "gone" means. Each caller decides what it may
//! hand over; this only removes, and reports a path it could not remove
//! (locked, permission) rather than failing.
use std::fs;

use super::model::{FailedFile, MovedFile};
use super::shred::shred_paths;

/// A path that passed the guards, measured before it goes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Candidate {
    pub path: String,
    pub size_bytes: u64,
    pub is_directory: bool,
    pub file_count: u64,
}

pub fn remove_permanently(candidates: &[Candidate], overwrite_passes: u32) -> (Vec<MovedFile>, Vec<FailedFile>) {
    let mut removed = Vec::new();
    let mut failed = Vec::new();
    for c in candidates {
        if overwrite_passes > 0 {
            // "Overwrite files before deleting" is on. A file that cannot be
            // overwritten is left in place and reported: quietly falling back
            // to a plain delete would be doing less than was asked for while
            // saying it was done.
            let result = shred_paths(std::slice::from_ref(&c.path), overwrite_passes);
            if !result.failed.is_empty() {
                failed.extend(result.failed);
                continue;
            }
        } else {
            let gone = match fs::symlink_metadata(&c.path) {
                Ok(m) if m.is_dir() => fs::remove_dir_all(&c.path),
                // A directory link needs remove_dir, a file remove_file: when
                // both fail the first one is the real reason (a lock), not
                // "the directory name is invalid" from trying it as a folder.
                Ok(_) => fs::remove_file(&c.path).or_else(|first| fs::remove_dir(&c.path).map_err(|_| first)),
                Err(e) => Err(e),
            };
            if let Err(e) = gone {
                failed.push(FailedFile { path: c.path.clone(), reason: e.to_string() });
                continue;
            }
        }
        removed.push(MovedFile {
            original_path: c.path.clone(),
            quarantined_path: String::new(),
            size_bytes: c.size_bytes,
            is_directory: c.is_directory,
            file_count: Some(c.file_count),
        });
    }
    (removed, failed)
}
