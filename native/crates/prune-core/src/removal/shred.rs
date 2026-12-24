//! Overwriting a file before it is deleted (3.x `lib/shredFile.js`).
//!
//! What it does: writes over every byte the file occupies (zeros for one
//! pass, random data for three), flushes each pass to the drive, cuts the
//! file to nothing, renames it to a random name so the old name is not left
//! in the directory entry's history, and only then unlinks it.
//!
//! What it cannot promise, and the UI says so: overwriting in place reaches
//! the old data only on a drive that writes in place. An SSD remaps a
//! rewrite to a fresh cell and leaves the old one for later; a
//! copy-on-write or journaling filesystem, a file-history or backup copy, a
//! cloud-synced folder and a volume shadow copy each keep a copy this never
//! touches. So this is best effort, off by default, and described as such.
//!
//! What may be shredded at all is the caller's to say ([`ShredWatch::refuse`]);
//! the Shred tool's rules are in `clean::shred_tool`.
use std::fs;
use std::io::{self, Seek, SeekFrom, Write};
use std::path::Path;
use std::time::{Duration, Instant};

use super::model::FailedFile;
use crate::clean::cancel::Cancel;
use crate::clean::guards::Held;

const MIB: usize = 1024 * 1024;
/// How often a file still being written is named again.
const TELL_EVERY: Duration = Duration::from_millis(200);

/// Where a file is in its shredding, for tests.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Pass,
    Chunk,
    /// Every pass written, before the file is cut to nothing.
    Overwritten,
    /// The path is now the random name.
    Renamed,
}

/// 1 or 3; anything else is 1, the cheap one: a setting that silently
/// turns into a multi-hour job is worse than one that quietly does less.
pub fn normalize_passes(value: u32) -> u32 {
    if value == 3 { 3 } else { 1 }
}

pub(crate) fn fill_random(buf: &mut [u8]) {
    #[cfg(windows)]
    {
        use windows::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};
        // SAFETY: a plain buffer fill.
        if unsafe { BCryptGenRandom(None, buf, BCRYPT_USE_SYSTEM_PREFERRED_RNG) }.is_ok() {
            return;
        }
    }
    // Never reached on Windows in practice: still not a pattern.
    let mut x =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(1)
            | 1;
    for b in buf {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        *b = x as u8;
    }
}

fn random_name() -> String {
    let mut bytes = [0u8; 8];
    fill_random(&mut bytes);
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn set_read_only(path: &Path, on: bool) -> io::Result<()> {
    let mut perms = fs::metadata(path)?.permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    perms.set_readonly(on);
    fs::set_permissions(path, perms)
}

/// A link is removed as a link: never followed, so what it points at is not
/// overwritten. A directory link (a junction) goes through `remove_dir`.
fn remove_link(path: &Path) -> io::Result<()> {
    fs::remove_file(path).or_else(|_| fs::remove_dir(path))
}

/// Why a file was not shredded.
enum Halt {
    /// Stop was pressed. What was written so far stays written.
    Stopped,
    Failed(io::Error),
}

impl From<io::Error> for Halt {
    fn from(e: io::Error) -> Halt {
        Halt::Failed(e)
    }
}

/// Overwrites `passes` times, then removes the file. Answers the bytes it
/// destroyed. A file that cannot be opened is left where it was, with its
/// read-only flag put back.
pub fn shred_file(path: &str, passes: u32, on_stage: &dyn Fn(Stage, &Path)) -> io::Result<u64> {
    match destroy(Path::new(path), passes, &Cancel::never(), &mut |stage, at| on_stage(stage, at)) {
        Ok(bytes) => Ok(bytes),
        Err(Halt::Failed(e)) => Err(e),
        // Nobody holds the other end of that flag.
        Err(Halt::Stopped) => Err(io::Error::from(io::ErrorKind::Interrupted)),
    }
}

fn destroy(path: &Path, passes: u32, cancel: &Cancel, on_stage: &mut dyn FnMut(Stage, &Path)) -> Result<u64, Halt> {
    let info = fs::symlink_metadata(path)?;
    if info.file_type().is_symlink() {
        remove_link(path)?;
        return Ok(0);
    }
    if info.is_dir() {
        return Err(io::Error::other(format!("{} is a folder, not a file", path.display())).into());
    }
    let count = normalize_passes(passes);
    let size = info.len();
    // Windows' read-only attribute stops a write.
    let read_only = info.permissions().readonly();
    if read_only {
        set_read_only(path, false)?;
    }

    let mut overwrite = || -> Result<(), Halt> {
        if size == 0 {
            return Ok(());
        }
        let mut handle = fs::OpenOptions::new().write(true).open(path)?;
        let mut buffer = vec![0u8; MIB.min(size as usize)];
        // One pass is zeros; three are random data, so no pass is a pattern
        // the others could be mistaken for.
        let random = count == 3;
        for _ in 0..count {
            on_stage(Stage::Pass, path);
            handle.seek(SeekFrom::Start(0))?;
            let mut position = 0u64;
            while position < size {
                if cancel.is_cancelled() {
                    return Err(Halt::Stopped);
                }
                let length = buffer.len().min((size - position) as usize);
                if random {
                    fill_random(&mut buffer[..length]);
                }
                handle.write_all(&buffer[..length])?;
                position += length as u64;
                on_stage(Stage::Chunk, path);
            }
            handle.sync_all()?;
        }
        on_stage(Stage::Overwritten, path);
        handle.set_len(0)?;
        Ok(())
    };
    if let Err(err) = overwrite() {
        if read_only {
            let _ = set_read_only(path, true);
        }
        return Err(err);
    }

    // The name goes before the entry does. If the rename fails the file is
    // simply removed under the name it has.
    let mut final_path = path.to_path_buf();
    if let Some(dir) = path.parent() {
        let renamed = dir.join(random_name());
        if fs::rename(path, &renamed).is_ok() {
            on_stage(Stage::Renamed, &renamed);
            final_path = renamed;
        }
    }
    if let Err(err) = fs::remove_file(&final_path) {
        // Contents are already gone; put the name back so the report points
        // at the file the user chose.
        if final_path != path {
            let _ = fs::rename(&final_path, path);
        }
        return Err(err.into());
    }
    Ok(size)
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shredded {
    pub path: String,
    pub bytes: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShredOutcome {
    pub shredded: Vec<Shredded>,
    pub failed: Vec<FailedFile>,
    /// Left alone because the caller refused them: nothing went wrong.
    pub held: Vec<Held>,
    pub bytes: u64,
    /// Stopped before the end. What is in `shredded` is gone all the same.
    pub stopped: bool,
}

/// Where a shred has got to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShredProgress {
    /// Destroyed so far.
    pub files: u64,
    pub bytes: u64,
    /// The file just finished, or the one being written.
    pub path: String,
}

/// What a caller sees of a shred, and what it decides.
pub struct ShredWatch<'a> {
    pub cancel: &'a Cancel,
    /// Why a file or folder must be left alone. Asked about every one of them
    /// before it is so much as opened.
    pub refuse: &'a dyn Fn(&str) -> Option<String>,
    /// Told after every file, and now and then inside a large one.
    pub on_progress: &'a mut dyn FnMut(ShredProgress),
    pub on_stage: &'a mut dyn FnMut(Stage, &Path),
}

struct Shredding<'a, 'w> {
    passes: u32,
    watch: &'a mut ShredWatch<'w>,
    out: ShredOutcome,
    told: Option<Instant>,
}

impl Shredding<'_, '_> {
    fn fail(&mut self, path: &str, e: &io::Error) {
        self.out.failed.push(FailedFile { path: path.to_owned(), reason: e.to_string() });
    }

    fn one(&mut self, path: &Path, text: &str) -> bool {
        if self.watch.cancel.is_cancelled() {
            self.out.stopped = true;
            return false;
        }
        let Shredding { passes, watch, out, told } = self;
        let ShredWatch { cancel, on_progress, on_stage, .. } = &mut **watch;
        let (files, bytes) = (out.shredded.len() as u64, out.bytes);
        let result = destroy(path, *passes, cancel, &mut |stage, at| {
            on_stage(stage, at);
            if stage == Stage::Chunk && told.is_none_or(|t| t.elapsed() >= TELL_EVERY) {
                *told = Some(Instant::now());
                on_progress(ShredProgress { files, bytes, path: text.to_owned() });
            }
        });
        match result {
            Ok(destroyed) => {
                out.shredded.push(Shredded { path: text.to_owned(), bytes: destroyed });
                out.bytes += destroyed;
                on_progress(ShredProgress { files: files + 1, bytes: out.bytes, path: text.to_owned() });
                true
            }
            Err(Halt::Stopped) => {
                out.stopped = true;
                false
            }
            Err(Halt::Failed(e)) => {
                self.fail(text, &e);
                false
            }
        }
    }

    /// Whether everything at and below `path` is gone.
    fn tree(&mut self, path: &Path) -> bool {
        let text = path.display().to_string();
        // Held, not failed: it was never going to be touched. The folder above
        // it stays, because it is not empty.
        if let Some(reason) = (self.watch.refuse)(&text) {
            self.out.held.push(Held { path: text, reason });
            return false;
        }
        let info = match fs::symlink_metadata(path) {
            Ok(i) => i,
            Err(e) => {
                self.fail(&text, &e);
                return false;
            }
        };
        if info.file_type().is_symlink() || !info.is_dir() {
            return self.one(path, &text);
        }
        let entries = match fs::read_dir(path) {
            Ok(e) => e,
            Err(e) => {
                self.fail(&text, &e);
                return false;
            }
        };
        let mut clean = true;
        for entry in entries {
            if self.out.stopped {
                return false;
            }
            match entry {
                Ok(entry) => clean &= self.tree(&entry.path()),
                Err(e) => {
                    self.fail(&text, &e);
                    clean = false;
                }
            }
        }
        if !clean || self.out.stopped {
            return false;
        }
        match fs::remove_dir(path) {
            Ok(()) => true,
            Err(e) => {
                self.fail(&text, &e);
                false
            }
        }
    }
}

/// Files and whole folders. Folders are walked without following links,
/// every file in them is shredded, and a folder is removed once it is
/// empty. One file that will not shred is recorded and the rest carry on;
/// its folder is kept because it is not empty.
pub fn shred_paths(paths: &[String], passes: u32) -> ShredOutcome {
    shred_paths_with(
        paths,
        passes,
        &mut ShredWatch {
            cancel: &Cancel::never(),
            refuse: &|_| None,
            on_progress: &mut |_| {},
            on_stage: &mut |_, _| {},
        },
    )
}

/// [`shred_paths`], watched: it can be stopped, refused a path, and followed.
pub fn shred_paths_with(paths: &[String], passes: u32, watch: &mut ShredWatch) -> ShredOutcome {
    let mut run = Shredding { passes, watch, out: ShredOutcome::default(), told: None };
    for path in paths {
        if run.out.stopped || run.watch.cancel.is_cancelled() {
            run.out.stopped = true;
            break;
        }
        run.tree(Path::new(path));
    }
    run.out
}
