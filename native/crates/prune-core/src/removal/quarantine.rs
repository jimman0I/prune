//! Quarantine: Prune's undo (`quarantine.js`).
//!
//! A batch is a folder `<ms since 1970>-<program>` holding the moved files
//! (`file-<n>-<name>`, moved, never copied), a `.reg` export of every
//! registry key before it is deleted, and `manifest.json`. The format is
//! 3.x's exactly: a batch 4.0 makes is listed, restored and deleted by 3.2.
//!
//! One file or key that cannot be removed never stops the rest: it is
//! recorded in the manifest's failure lists, never dropped silently.
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::model::{Counts, FailedFile, MovedFile, RegistryTarget};
use super::regexe::{delete_key, delete_value, export_key, import_file};
use super::tally::{removal_counts, tally_path};
use crate::leftovers::registry::{canonical_key_path, is_protected_key};

/// `manifest.json`, field for field and in 3.x's order. Every field has a
/// default, so a manifest an older 3.x wrote (no counts) still reads.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Manifest {
    pub program_name: String,
    /// `None` in a manifest that lost it: an age nobody knows, which no
    /// limit treats as old (`quarantineRetention.expiredBatches`).
    pub created_at: Option<u64>,
    pub batch_dir: String,
    pub files: Vec<MovedFile>,
    pub failed_files: Vec<FailedFile>,
    pub scheduled_for_reboot: Vec<String>,
    pub registry_keys: Vec<RegistryTarget>,
    pub failed_registry_keys: Vec<RegistryTarget>,
    pub reg_files: Vec<String>,
    /// `null` in a batch whose size was never measured.
    pub total_size_bytes: Option<u64>,
    #[serde(flatten)]
    pub counts: Option<Counts>,
}

/// How a file is changed once its original is safe in a batch
/// ([`Store::quarantine_file_edit`]).
pub enum Edit<'a> {
    /// The whole new content. Written to a temp file in the **same folder** and
    /// swapped in with a rename, so a write that fails part-way (a full disk, a
    /// permissions error) can never leave the original truncated with nothing to
    /// roll back to: the file is the old content or the new, never half of either.
    NewContent(Vec<u8>),
    /// A change the caller makes to the real file itself (a database tool
    /// deleting rows). No atomic swap is possible here, but the original is
    /// already copied into the batch before the callback runs, so Undo can
    /// recover from a partial or failed change.
    Run(&'a mut dyn FnMut(&Path) -> io::Result<()>),
}

/// How locked files are treated.
#[derive(Debug, Clone, Copy)]
pub struct QuarantineOptions {
    /// Settings > "Delete locked files on restart".
    pub delete_locked_on_restart: bool,
    pub schedule: fn(&str) -> io::Result<()>,
}

impl Default for QuarantineOptions {
    fn default() -> Self {
        QuarantineOptions { delete_locked_on_restart: false, schedule: schedule_delete_on_reboot }
    }
}

/// Windows deletes the file at the next start, before anything can hold it
/// (`MoveFileExW` with `MOVEFILE_DELAY_UNTIL_REBOOT` appends the same
/// `PendingFileRenameOperations` pair 3.x's `schedulePendingDelete` wrote).
/// Needs administrator rights; without them this fails and the file is
/// reported as not removed.
pub fn schedule_delete_on_reboot(path: &str) -> io::Result<()> {
    #[cfg(windows)]
    {
        use windows::Win32::Storage::FileSystem::{MOVEFILE_DELAY_UNTIL_REBOOT, MoveFileExW};
        use windows::core::{HSTRING, PCWSTR};
        // SAFETY: a NUL-terminated path, and no destination: delete.
        unsafe { MoveFileExW(&HSTRING::from(path), PCWSTR::null(), MOVEFILE_DELAY_UNTIL_REBOOT) }
            .map_err(io::Error::other)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err(io::Error::other("Windows only"))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeleteResult {
    pub deleted: bool,
    pub freed_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EmptyResult {
    pub deleted_count: u64,
    pub freed_bytes: u64,
}

/// A quarantine folder and the `stats.json` its permanent deletions count
/// into. `Store::system()` is the app's; a test makes its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Store {
    pub root: PathBuf,
    pub stats: PathBuf,
}

/// `[^a-zA-Z0-9._-]+` to `_`, at most 60 characters, `unknown` when empty.
pub(crate) fn safe_segment(text: &str) -> String {
    let mut out = String::new();
    let mut in_run = false;
    for c in text.chars() {
        if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
            out.push(c);
            in_run = false;
        } else if !in_run {
            out.push('_');
            in_run = true;
        }
    }
    let cut: String = out.chars().take(60).collect();
    if cut.is_empty() { "unknown".to_owned() } else { cut }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

fn basename(path: &str) -> String {
    Path::new(path.trim_end_matches(['\\', '/']))
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// What a batch has done so far.
#[derive(Default)]
struct Progress {
    moved: Vec<MovedFile>,
    failed_files: Vec<FailedFile>,
    scheduled: Vec<String>,
    exported: Vec<RegistryTarget>,
    failed_keys: Vec<RegistryTarget>,
    reg_files: Vec<String>,
}

/// Written beside the real one and renamed over it, so a reader never sees
/// half a file and a failed write leaves the last good one.
fn write_manifest(batch: &Path, manifest: &Manifest) -> io::Result<()> {
    let text = serde_json::to_string_pretty(manifest).map_err(io::Error::other)?;
    let tmp = batch.join("manifest.json.tmp");
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, batch.join("manifest.json"))
}

/// ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION, ERROR_LOCK_VIOLATION: the
/// file is there but something has it. Anything else (not the same device,
/// a bad name) will not change at the next restart.
fn is_held_open(err: &io::Error) -> bool {
    matches!(err.raw_os_error(), Some(5 | 32 | 33))
}

/// A batch folder removed with its manifest last: if something inside cannot
/// be deleted the batch is still listed, rather than left behind with no way
/// to find it.
fn remove_batch_dir(batch: &Path) -> io::Result<()> {
    for entry in std::fs::read_dir(batch)? {
        let entry = entry?;
        if entry.file_name() == "manifest.json" {
            continue;
        }
        if entry.file_type()?.is_dir() {
            std::fs::remove_dir_all(entry.path())?;
        } else {
            std::fs::remove_file(entry.path())?;
        }
    }
    match std::fs::remove_file(batch.join("manifest.json")) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    std::fs::remove_dir(batch)
}

/// Whether this was in a key that has been removed whole: gone with it, in its
/// backup, and like a file that is no longer there, nothing left to do.
fn went_with_a_key(entry: &RegistryTarget, removed: &[RegistryTarget]) -> bool {
    let path = canonical_key_path(entry.path());
    removed.iter().any(|r| match r {
        RegistryTarget::Key(above) => {
            path.strip_prefix(&canonical_key_path(above)).is_some_and(|rest| rest.is_empty() || rest.starts_with('\\'))
        }
        RegistryTarget::Value { .. } => false,
    })
}

/// Whether the key a backup was made of reads exactly as the backup does.
fn still_as_exported(reg: &Path) -> bool {
    let Ok(backup) = std::fs::read(reg) else { return false };
    let units: Vec<u16> = backup.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).collect();
    let text = String::from_utf16_lossy(&units);
    let key = text.lines().find_map(|l| l.trim_end().strip_prefix('[')?.strip_suffix(']').map(str::to_owned));
    let now = reg.with_extension("now");
    let same = key.is_some_and(|k| export_key(&k, &now).is_ok()) && std::fs::read(&now).is_ok_and(|n| n == backup);
    let _ = std::fs::remove_file(&now);
    same
}

impl Store {
    pub fn system() -> Self {
        Store { root: crate::data_dirs::quarantine_root(), stats: crate::data_dirs::stats_file() }
    }

    /// A new, empty batch folder named `<ms since 1970>-<program>` as every batch
    /// is, and the date it carries. When that name is already taken (two removals
    /// by the same rule in the same millisecond: the browser's file for each
    /// profile, in a loop) the date moves on by a millisecond until it is free,
    /// rather than sharing the folder. Sharing one would let the second backup's
    /// `file-0-...` replace the first's (Windows `rename` and `copy` overwrite),
    /// losing an original. 3.x names the folder the same way and has that bug.
    pub fn new_batch_dir(&self, created_at: u64, program_name: &str) -> (u64, PathBuf) {
        let _ = std::fs::create_dir_all(&self.root);
        let segment = safe_segment(program_name);
        let mut ms = created_at;
        // A bound only so a root that can never be written to cannot loop for ever.
        for _ in 0..10_000 {
            let dir = self.root.join(format!("{ms}-{segment}"));
            match std::fs::create_dir(&dir) {
                Ok(()) => return (ms, dir),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => ms += 1,
                // Cannot be made: the caller finds out when it writes the manifest.
                Err(_) => return (ms, dir),
            }
        }
        (ms, self.root.join(format!("{ms}-{segment}")))
    }

    /// Saves a file's original in a new batch, then changes the file in place
    /// (`quarantineFileEdit`). The opposite of [`Store::quarantine_and_delete`],
    /// which moves a file *out*: here the file stays where it is, with different
    /// content, and the original is *copied* into the batch.
    ///
    /// The batch is exactly the shape a deletion's is (`files: [{ originalPath,
    /// quarantinedPath, sizeBytes }]`, `totalSizeBytes`, the other lists empty),
    /// so [`Store::restore`] puts the original back over the edited file with no
    /// new restore code, and listing, deleting and 3.x's Quarantine screen work
    /// on it unchanged.
    ///
    /// What it guards against, on purpose:
    /// - A missing file is an error raised **before** any batch folder is made, so
    ///   a bad call cannot leave an orphaned, manifest-less folder behind.
    /// - A file that cannot even be copied (another program has it open) removes
    ///   its empty batch and fails.
    /// - The manifest is written **before** the edit and again after it, success
    ///   or failure, so a batch whose edit failed (or that was cut short by a
    ///   crash) is still listable and restorable. The edit's own error is then
    ///   returned.
    pub fn quarantine_file_edit(&self, program_name: &str, file_path: &Path, edit: Edit) -> io::Result<Manifest> {
        if !file_path.exists() {
            return Err(io::Error::new(
                io::ErrorKind::NotFound,
                format!("Cannot quarantine-edit {}: file does not exist", file_path.display()),
            ));
        }
        let (created_at, batch) = self.new_batch_dir(now_ms(), program_name);
        let original = file_path.display().to_string();
        let dest = batch.join(format!("file-0-{}", basename(&original)));
        let copied = std::fs::copy(file_path, &dest);
        let size_bytes = match copied {
            Ok(bytes) => bytes,
            Err(e) => {
                let _ = std::fs::remove_dir_all(&batch);
                return Err(e);
            }
        };

        let moved = vec![MovedFile {
            original_path: original,
            quarantined_path: dest.display().to_string(),
            size_bytes,
            is_directory: false,
            file_count: Some(1),
        }];
        let manifest = Manifest {
            program_name: program_name.to_owned(),
            created_at: Some(created_at),
            batch_dir: batch.display().to_string(),
            counts: Some(removal_counts(&moved, &[])),
            files: moved,
            total_size_bytes: Some(size_bytes),
            ..Manifest::default()
        };
        // Nothing is changed without a manifest to find the copy by.
        if let Err(e) = write_manifest(&batch, &manifest) {
            let _ = std::fs::remove_dir_all(&batch);
            return Err(io::Error::other(format!("The quarantine could not be written to: {e}")));
        }

        let outcome = match edit {
            Edit::NewContent(bytes) => {
                let temp = PathBuf::from(format!("{}.prune-tmp", file_path.display()));
                let swapped = std::fs::write(&temp, bytes).and_then(|()| std::fs::rename(&temp, file_path));
                if swapped.is_err() {
                    let _ = std::fs::remove_file(&temp);
                }
                swapped
            }
            Edit::Run(change) => change(file_path),
        };
        // Written whether the edit succeeded or not: see the comment above.
        let _ = write_manifest(&batch, &manifest);
        outcome.map(|()| manifest)
    }

    /// One batch: every file moved in, every key exported before it is
    /// deleted. A protected whole key is never touched, whatever asked.
    ///
    /// The manifest is written before the first thing moves and again after
    /// every step, so a run that is cut short (the window closed, a panic, a
    /// full disk) leaves a batch that Undo can still find. Written only at
    /// the end, as 3.x did, it left moved files in a folder nothing listed.
    pub fn quarantine_and_delete(
        &self,
        program_name: &str,
        files: &[String],
        keys: &[RegistryTarget],
        opts: &QuarantineOptions,
    ) -> Manifest {
        self.quarantine_and_delete_watched(program_name, files, keys, opts, &mut |_| {})
    }

    /// The same, saying after each of `files` how many it has been through.
    pub fn quarantine_and_delete_watched(
        &self,
        program_name: &str,
        files: &[String],
        keys: &[RegistryTarget],
        opts: &QuarantineOptions,
        through: &mut dyn FnMut(usize),
    ) -> Manifest {
        let (created_at, batch) = self.new_batch_dir(now_ms(), program_name);

        let mut st = Progress::default();
        let snapshot = |st: &Progress| Manifest {
            program_name: program_name.to_owned(),
            created_at: Some(created_at),
            batch_dir: batch.display().to_string(),
            total_size_bytes: Some(st.moved.iter().map(|f| f.size_bytes).sum()),
            files: st.moved.clone(),
            failed_files: st.failed_files.clone(),
            scheduled_for_reboot: st.scheduled.clone(),
            registry_keys: st.exported.clone(),
            failed_registry_keys: st.failed_keys.clone(),
            reg_files: st.reg_files.clone(),
            counts: Some(removal_counts(&st.moved, &st.exported)),
        };
        let save = |st: &Progress| write_manifest(&batch, &snapshot(st));

        // Nothing moves without a manifest to find it by.
        if let Err(e) = save(&st) {
            let reason = format!("The quarantine could not be written to: {e}");
            st.failed_files = files
                .iter()
                .filter(|p| Path::new(p).exists())
                .map(|p| FailedFile { path: p.clone(), reason: reason.clone() })
                .collect();
            st.failed_keys = keys.to_vec();
            return snapshot(&st);
        }

        for (i, path) in files.iter().enumerate() {
            through(i);
            if !Path::new(path).exists() {
                continue;
            }
            let attempt = || -> io::Result<MovedFile> {
                let meta = std::fs::metadata(path)?;
                let dest = batch.join(format!("file-{}-{}", st.moved.len(), basename(path)));
                std::fs::rename(path, &dest)?;
                let dest_text = dest.display().to_string();
                // Measured after the move: the moved tree is what was taken.
                let (bytes, count) = if meta.is_dir() {
                    tally_path(&dest_text).map(|t| (t.bytes, t.files)).unwrap_or((0, 0))
                } else {
                    (meta.len(), 1)
                };
                Ok(MovedFile {
                    original_path: path.clone(),
                    quarantined_path: dest_text,
                    size_bytes: bytes,
                    is_directory: meta.is_dir(),
                    file_count: Some(count),
                })
            };
            match attempt() {
                Ok(entry) => {
                    st.moved.push(entry);
                    let _ = save(&st);
                }
                // 3.x scheduled a delete for any failure to move. Only a file
                // something holds open can sensibly wait for a restart: a
                // move across volumes fails for good, and scheduling it would
                // delete the file at the next boot with no copy kept.
                Err(err) if opts.delete_locked_on_restart && is_held_open(&err) => match (opts.schedule)(path) {
                    Ok(()) => {
                        st.scheduled.push(path.clone());
                        let _ = save(&st);
                    }
                    Err(e) => st.failed_files.push(FailedFile { path: path.clone(), reason: e.to_string() }),
                },
                Err(err) => st.failed_files.push(FailedFile { path: path.clone(), reason: err.to_string() }),
            }
        }

        let mut backups = 0usize;
        for entry in keys {
            if went_with_a_key(entry, &st.exported) {
                continue;
            }
            if let RegistryTarget::Key(path) = entry
                && is_protected_key(path)
            {
                st.failed_keys.push(entry.clone());
                continue;
            }
            // Its own file name for every attempt: an earlier backup is never
            // overwritten, even when that key's delete only half worked.
            let file = batch.join(format!("registry-{backups}.reg"));
            backups += 1;
            if export_key(entry.path(), &file).is_err() {
                st.failed_keys.push(entry.clone());
                continue;
            }
            // The backup is in the manifest before anything is deleted, and
            // stays there if the delete fails part-way (importing it back
            // merges, so it cannot harm what is still there).
            st.reg_files.push(file.display().to_string());
            let _ = save(&st);
            let deleted = match entry {
                RegistryTarget::Key(path) => delete_key(path),
                RegistryTarget::Value { path, value_name } => delete_value(path, value_name),
            };
            match deleted {
                Ok(()) => st.exported.push(entry.clone()),
                Err(_) => st.failed_keys.push(entry.clone()),
            }
            let _ = save(&st);
        }

        let manifest = snapshot(&st);
        let _ = save(&st);
        manifest
    }

    /// One file or folder the person chose, moved in as a batch named after it
    /// (3.x `quarantinePath`). Unlike [`Store::quarantine_and_delete`] a failure
    /// leaves no batch behind: there is nothing in it to find.
    pub fn quarantine_one(&self, path: &str) -> io::Result<Manifest> {
        let is_directory = std::fs::symlink_metadata(path)?.is_dir();
        let name = basename(path);
        let (created_at, batch) = self.new_batch_dir(now_ms(), &format!("diskmap-{name}"));
        let dest = batch.join(format!("file-0-{name}"));
        let mut manifest = Manifest {
            program_name: name,
            created_at: Some(created_at),
            batch_dir: batch.display().to_string(),
            files: vec![MovedFile {
                original_path: path.to_owned(),
                quarantined_path: dest.display().to_string(),
                size_bytes: 0,
                is_directory,
                file_count: None,
            }],
            ..Manifest::default()
        };
        // The manifest first: a move cut short is still in the list.
        write_manifest(&batch, &manifest).and_then(|()| std::fs::rename(path, &dest)).inspect_err(|_| {
            let _ = std::fs::remove_file(batch.join("manifest.json"));
            let _ = std::fs::remove_dir(&batch);
        })?;
        let tally = tally_path(&manifest.files[0].quarantined_path).unwrap_or_default();
        manifest.files[0].size_bytes = tally.bytes;
        manifest.files[0].file_count = Some(tally.files);
        manifest.total_size_bytes = Some(tally.bytes);
        manifest.counts = Some(removal_counts(&manifest.files, &[]));
        let _ = write_manifest(&batch, &manifest);
        Ok(manifest)
    }

    /// Every batch, newest first (one with no date last). A manifest that
    /// does not parse is skipped: one corrupt file must not hide the others.
    pub fn list_batches(&self) -> Vec<Manifest> {
        self.try_list_batches().unwrap_or_default()
    }

    /// The same, but a folder that cannot be read is an error rather than an
    /// empty quarantine, so a limit never deletes on a guess. A quarantine
    /// that was never made is empty.
    pub fn try_list_batches(&self) -> io::Result<Vec<Manifest>> {
        let entries = match std::fs::read_dir(&self.root) {
            Ok(entries) => entries,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(e) => return Err(e),
        };
        let mut batches: Vec<Manifest> = entries
            .flatten()
            .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
            .filter_map(|e| serde_json::from_str(&std::fs::read_to_string(e.path().join("manifest.json")).ok()?).ok())
            .collect();
        batches.sort_by_key(|m| std::cmp::Reverse(m.created_at));
        Ok(batches)
    }

    /// Files back where they were, keys re-imported, the batch folder gone.
    ///
    /// Every key is tried: one that Windows refuses must not keep the ones
    /// after it from coming back. A refused key that still is what its backup
    /// says (it was never deleted) lacks nothing. If anything does, that is an
    /// error and the batch stays.
    pub fn restore(&self, batch_dir: &Path) -> io::Result<Manifest> {
        let manifest: Manifest = serde_json::from_str(&std::fs::read_to_string(batch_dir.join("manifest.json"))?)
            .map_err(io::Error::other)?;
        // Last moved, first put back: an item inside an earlier-moved folder
        // needs that folder in place first.
        for f in manifest.files.iter().rev() {
            if Path::new(&f.quarantined_path).exists() {
                std::fs::rename(&f.quarantined_path, &f.original_path)?;
            }
        }
        let mut refused = None;
        for reg in manifest.reg_files.iter().map(Path::new).filter(|reg| reg.exists()) {
            if let Err(e) = import_file(reg)
                && !still_as_exported(reg)
            {
                refused.get_or_insert(e);
            }
        }
        if let Some(e) = refused {
            return Err(e);
        }
        remove_batch_dir(batch_dir)?;
        Ok(manifest)
    }

    /// Permanently: nothing is left to restore. The space really comes back
    /// here, and only here, so this is where it is counted, once.
    pub fn delete_permanently(&self, batch_dir: &Path) -> DeleteResult {
        self.try_delete_permanently(batch_dir).unwrap_or(DeleteResult { deleted: false, freed_bytes: 0 })
    }

    /// The same, but a batch that is there and would not go says why.
    pub fn try_delete_permanently(&self, batch_dir: &Path) -> io::Result<DeleteResult> {
        let manifest_path = batch_dir.join("manifest.json");
        if !manifest_path.exists() {
            return Ok(DeleteResult { deleted: false, freed_bytes: 0 });
        }
        let freed_bytes = std::fs::read_to_string(&manifest_path)
            .ok()
            .and_then(|t| serde_json::from_str::<Manifest>(&t).ok())
            .and_then(|m| m.total_size_bytes)
            .unwrap_or(0);
        remove_batch_dir(batch_dir)?;
        crate::stats::record_freed_in(&self.stats, freed_bytes, now_ms());
        Ok(DeleteResult { deleted: true, freed_bytes })
    }

    /// Every batch, deleted permanently. A quarantine that was never made is
    /// an empty one.
    pub fn empty(&self) -> EmptyResult {
        let mut out = EmptyResult { deleted_count: 0, freed_bytes: 0 };
        let Ok(entries) = std::fs::read_dir(&self.root) else { return out };
        for entry in entries.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())) {
            let r = self.delete_permanently(&entry.path());
            if r.deleted {
                out.deleted_count += 1;
                out.freed_bytes += r.freed_bytes;
            }
        }
        out
    }

    /// A batch named by a full path or by its folder name, always under this
    /// quarantine folder (3.x's route took `basename` of what it was given).
    pub fn resolve_batch_dir(&self, raw: &str) -> Option<PathBuf> {
        let name = basename(raw);
        (!name.is_empty() && name != "." && name != "..").then(|| self.root.join(name))
    }
}

#[cfg(test)]
mod tests {
    use super::is_held_open;
    use std::io;

    #[test]
    fn only_a_held_open_file_waits_for_a_restart() {
        for code in [5, 32, 33] {
            assert!(is_held_open(&io::Error::from_raw_os_error(code)), "{code}");
        }
        // ERROR_NOT_SAME_DEVICE (a move across volumes), ERROR_FILE_NOT_FOUND,
        // ERROR_INVALID_NAME: a restart changes none of them.
        for code in [17, 2, 123] {
            assert!(!is_held_open(&io::Error::from_raw_os_error(code)), "{code}");
        }
        assert!(!is_held_open(&io::Error::other("no code")));
    }
}
