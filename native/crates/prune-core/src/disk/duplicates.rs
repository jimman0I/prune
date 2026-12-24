//! Files that are exactly the same (3.x `services/duplicateScan.js`,
//! `duplicateGroups.js`).
//!
//! Same length, then the same first 64 KB, then the same SHA-256 of the whole
//! file: each step only looks at what the one before could not tell apart. A name
//! or a date never decides anything.
//!
//! Three things 3.x did not do: two names of one file (hard links) are not copies
//! of it, a file that is only in the cloud is not downloaded to be read, and
//! there is no two-minute limit, since there is a Stop button.
use std::cmp::Reverse;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::Path;

use super::exclude::Exclusions;
use super::paths::join;
use super::walk::list::Lister;
use crate::clean::cancel::Cancel;
use crate::clean::path_guard::PathGuard;

const SAMPLE_BYTES: u64 = 64 * 1024;
pub const MAX_FILES: usize = 200_000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Copy {
    pub path: String,
    pub size: u64,
    pub modified: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub digest: String,
    pub size: u64,
    pub files: Vec<Copy>,
}

impl Group {
    /// What keeping one copy would free.
    pub fn wasted(&self) -> u64 {
        self.size * (self.files.len() as u64 - 1)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Found {
    /// The most wasteful first.
    pub groups: Vec<Group>,
    pub scanned: usize,
    /// Stopped, or more files than are looked at in one go.
    pub truncated: bool,
}

impl Found {
    pub fn wasted(&self) -> u64 {
        self.groups.iter().map(Group::wasted).sum()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Listing {
        files: usize,
    },
    /// Reading the beginnings, then the whole files.
    Reading {
        done: usize,
        of: usize,
    },
}

/// The error is for the person.
pub fn find_duplicates(
    root: &str,
    guard: &PathGuard,
    exclusions: &Exclusions,
    max_files: usize,
    cancel: &Cancel,
    progress: &mut dyn FnMut(Phase),
) -> Result<Found, String> {
    let root = root.trim();
    if let Some(reason) = guard.reason(root) {
        return Err(reason.into());
    }
    if !Path::new(root).is_dir() {
        return Err("That folder is no longer on disk.".into());
    }
    let files = list_files(root, exclusions, max_files, cancel, progress);
    let scanned = files.len();

    let mut by_size: HashMap<u64, Vec<Copy>> = HashMap::new();
    for file in files.into_iter().filter(|f| f.size > 0) {
        by_size.entry(file.size).or_default().push(file);
    }
    by_size.retain(|_, group| group.len() > 1);
    let candidates: Vec<Copy> = by_size.into_values().flatten().collect();

    let sampled = digests(candidates, Some(SAMPLE_BYTES), cancel, progress);
    // A file no longer than the sample has been read whole already.
    let (small, large): (Vec<Group>, Vec<Group>) = sampled.into_iter().partition(|g| g.size <= SAMPLE_BYTES);
    let mut groups = digests(large.into_iter().flat_map(|g| g.files).collect(), None, cancel, progress);
    groups.extend(small);
    for group in &mut groups {
        group.files.sort_by(|a, b| a.path.cmp(&b.path));
    }
    groups.sort_by(|a, b| Reverse(a.wasted()).cmp(&Reverse(b.wasted())).then_with(|| a.digest.cmp(&b.digest)));
    Ok(Found { groups, scanned, truncated: cancel.is_cancelled() || scanned >= max_files })
}

fn list_files(
    root: &str,
    exclusions: &Exclusions,
    max_files: usize,
    cancel: &Cancel,
    progress: &mut dyn FnMut(Phase),
) -> Vec<Copy> {
    let (mut files, mut seen) = (Vec::new(), HashSet::new());
    let mut lister = Lister::new(root);
    let mut stack = vec![root.to_owned()];
    while let Some(dir) = stack.pop() {
        for e in lister.list(&dir).unwrap_or_default() {
            if cancel.is_cancelled() || files.len() >= max_files {
                return files;
            }
            let path = join(&dir, &e.name);
            if e.is_link || (!exclusions.is_empty() && exclusions.matches(&path)) {
                continue;
            }
            if e.is_dir {
                stack.push(path);
            } else if !e.in_cloud && e.id.is_none_or(|id| seen.insert(id)) {
                files.push(Copy { path, size: e.size, modified: e.modified });
                if files.len().is_multiple_of(500) {
                    progress(Phase::Listing { files: files.len() });
                }
            }
        }
    }
    files
}

/// Files with the same length and digest, in groups of two or more. A file that
/// cannot be read is in none: nothing is known about it.
fn digests(files: Vec<Copy>, limit: Option<u64>, cancel: &Cancel, progress: &mut dyn FnMut(Phase)) -> Vec<Group> {
    let of = files.len();
    let mut groups: HashMap<(u64, String), Vec<Copy>> = HashMap::new();
    for (i, file) in files.into_iter().enumerate() {
        if cancel.is_cancelled() {
            break;
        }
        if i.is_multiple_of(50) {
            progress(Phase::Reading { done: i, of });
        }
        if let Some(digest) = sha256(&file.path, limit, cancel) {
            groups.entry((file.size, digest)).or_default().push(file);
        }
    }
    groups
        .into_iter()
        .filter(|(_, files)| files.len() > 1)
        .map(|((size, digest), files)| Group { digest, size, files })
        .collect()
}

/// Of the first `limit` bytes, or of all of it.
fn sha256(path: &str, limit: Option<u64>, cancel: &Cancel) -> Option<String> {
    use windows::Win32::Security::Cryptography::{
        BCRYPT_HASH_HANDLE, BCRYPT_SHA256_ALG_HANDLE, BCryptCreateHash, BCryptDestroyHash, BCryptFinishHash,
        BCryptHashData,
    };
    struct Hash(BCRYPT_HASH_HANDLE);
    impl Drop for Hash {
        fn drop(&mut self) {
            // SAFETY: made below, dropped once.
            let _ = unsafe { BCryptDestroyHash(self.0) };
        }
    }
    let file = std::fs::File::open(crate::programs::walk::extended(Path::new(path))).ok()?;
    let mut file = file.take(limit.unwrap_or(u64::MAX));
    let mut hash = Hash(BCRYPT_HASH_HANDLE::default());
    // SAFETY: the pseudo-handle needs no closing; Windows allocates the object.
    unsafe { BCryptCreateHash(BCRYPT_SHA256_ALG_HANDLE, &raw mut hash.0, None, None, 0) }.ok().ok()?;
    let mut buffer = vec![0u8; limit.map_or(1 << 20, |l| l as usize)];
    loop {
        if cancel.is_cancelled() {
            return None;
        }
        let n = file.read(&mut buffer).ok()?;
        if n == 0 {
            break;
        }
        // SAFETY: a live hash and a slice of what was read.
        unsafe { BCryptHashData(hash.0, &buffer[..n], 0) }.ok().ok()?;
    }
    let mut out = [0u8; 32];
    // SAFETY: SHA-256 is 32 bytes.
    unsafe { BCryptFinishHash(hash.0, &mut out, 0) }.ok().ok()?;
    Some(out.iter().map(|b| format!("{b:02x}")).collect())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Keep {
    Oldest,
    Newest,
}

/// Every copy but the one to keep, sorted.
pub fn select_for_removal(groups: &[Group], keep: Keep) -> Vec<String> {
    let mut out = Vec::new();
    for group in groups.iter().filter(|g| g.files.len() > 1) {
        let mut files: Vec<&Copy> = group.files.iter().collect();
        files.sort_by_key(|f| (f.modified.unwrap_or(0), &f.path));
        let keeper = if keep == Keep::Newest { files.len() - 1 } else { 0 };
        files.remove(keeper);
        out.extend(files.into_iter().map(|f| f.path.clone()));
    }
    out.sort();
    out
}
