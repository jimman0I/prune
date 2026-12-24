//! The "Free disk space" cleaner (`system.empty_space`; 3.x
//! `cleanerActions/wipeFreeSpace.js`).
//!
//! What it does, exactly: it writes filler files onto the chosen drive until
//! only a reserve is left, then deletes them: once for one pass (zeros), or three
//! times over for three passes (a fresh stream of random data each time). A file
//! deleted earlier leaves its data on the disk until something overwrites it;
//! this overwrites the space that is free, so those old files can no longer be
//! recovered.
//!
//! What it does not do: free any space (it ends with exactly the space it started
//! with), touch any of the person's files, or help on an SSD, where TRIM and wear
//! levelling mean writing to "free" space does not reliably reach the old data,
//! and where it costs real write wear. That is why it is off by default and asks
//! every time.
//!
//! Why it is careful. A drive filled to the last byte breaks the machine while it
//! runs: Windows cannot write its page file, the browser cannot write a cookie,
//! the person cannot save. So it keeps a reserve free throughout (the larger of
//! 2 GB and 2 % of the drive), reads the real free space again as it goes because
//! other programs keep writing, and removes the filler however it ends: done,
//! stopped, failed or panicked. If the process is killed outright, the next start
//! removes what was left ([`cleanup_all_leftovers`]).
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::clean::cancel::Cancel;
use crate::clean::guards::CleanGuards;
use crate::clean::local_drives::{FixedDrive, drive_of, drive_space, list_fixed_drives};
use crate::data_dirs::{wipe_dir, wipe_lock_file};
use crate::removal::shred::{fill_random, normalize_passes};

pub const FILLER_PREFIX: &str = "prune-wipe-";
/// The folder the filler lives in at the root of a drive that is not the
/// profile's: a folder of its own, so cleanup only ever deletes files Prune named
/// itself, in a place nothing else uses.
pub const DRIVE_WIPE_FOLDER: &str = "Prune-wipe";

const MIB: u64 = 1024 * 1024;
const GIB: u64 = 1024 * MIB;

#[derive(Debug)]
pub enum WipeError {
    /// The value is not a bare drive letter.
    NotADrive,
    /// The drive is not one of this PC's fixed disks.
    NotLocal,
    AlreadyRunning,
    /// The wipe folder is a junction or a link: writing through it would fill,
    /// and clean up, somewhere else.
    LinkedFolder,
    Io(io::Error),
}

impl std::fmt::Display for WipeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            WipeError::NotADrive => f.write_str("Choose a drive like D: -- not a folder or a network path."),
            WipeError::NotLocal => f.write_str("That is not a local drive."),
            WipeError::AlreadyRunning => f.write_str("A free-space wipe is already running."),
            WipeError::LinkedFolder => {
                f.write_str("The wipe folder is a link to somewhere else, so nothing was written.")
            }
            WipeError::Io(e) => e.fmt(f),
        }
    }
}

impl std::error::Error for WipeError {}

impl From<io::Error> for WipeError {
    fn from(e: io::Error) -> Self {
        WipeError::Io(e)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pattern {
    Zeros,
    Random,
}

impl Pattern {
    fn of(passes: u32) -> Pattern {
        if passes == 3 { Pattern::Random } else { Pattern::Zeros }
    }
}

/// Why a wipe ended before it finished.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stopped {
    Aborted,
    /// The drive ran out of room before the reserve check noticed.
    Full,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Progress {
    /// Over all passes.
    pub bytes_written: u64,
    pub total_bytes: u64,
    pub elapsed_ms: u64,
    pub pass: u32,
    pub passes: u32,
    pub pattern: Pattern,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Wiped {
    pub drive: String,
    pub bytes_written: u64,
    pub total_bytes: u64,
    pub elapsed_ms: u64,
    /// `None` for a completed run.
    pub reason: Option<Stopped>,
    pub passes: u32,
    pub pattern: Pattern,
}

impl serde::Serialize for Wiped {
    /// 3.x's shape: `aborted` beside `reason`, and both words in lower case.
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use serde::ser::SerializeStruct;
        let mut s = serializer.serialize_struct("Wiped", 8)?;
        s.serialize_field("drive", &self.drive)?;
        s.serialize_field("bytesWritten", &self.bytes_written)?;
        s.serialize_field("totalBytes", &self.total_bytes)?;
        s.serialize_field("elapsedMs", &self.elapsed_ms)?;
        s.serialize_field("aborted", &(self.reason == Some(Stopped::Aborted)))?;
        let reason = self.reason.map(|r| match r {
            Stopped::Aborted => "aborted",
            Stopped::Full => "full",
        });
        s.serialize_field("reason", &reason)?;
        s.serialize_field("passes", &self.passes)?;
        let pattern = match self.pattern {
            Pattern::Zeros => "zeros",
            Pattern::Random => "random",
        };
        s.serialize_field("pattern", pattern)?;
        s.end()
    }
}

impl<'de> serde::Deserialize<'de> for Wiped {
    /// Reads back what [`Wiped`] writes: the elevated copy's answer.
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(serde::Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Raw {
            drive: String,
            bytes_written: u64,
            total_bytes: u64,
            elapsed_ms: u64,
            reason: Option<String>,
            passes: u32,
            pattern: String,
        }
        let raw = Raw::deserialize(deserializer)?;
        Ok(Wiped {
            drive: raw.drive,
            bytes_written: raw.bytes_written,
            total_bytes: raw.total_bytes,
            elapsed_ms: raw.elapsed_ms,
            reason: raw.reason.map(|r| if r == "full" { Stopped::Full } else { Stopped::Aborted }),
            passes: raw.passes,
            pattern: if raw.pattern == "random" { Pattern::Random } else { Pattern::Zeros },
        })
    }
}

/// What the wipe asks of the drive, so a test never fills one.
pub trait Disk {
    fn free_bytes(&mut self, dir: &Path) -> io::Result<u64> {
        Ok(drive_space(dir)?.0)
    }
    fn write(&mut self, _path: &Path, file: &mut File, chunk: &[u8]) -> io::Result<()> {
        file.write_all(chunk)
    }
    /// Pushes a filler file out of Windows's cache onto the disk. Without this,
    /// deleting it discards whatever had not been written yet.
    fn flush(&mut self, _path: &Path, file: &File) -> io::Result<()> {
        file.sync_all()
    }
}

/// The real drive.
pub struct RealDisk;
impl Disk for RealDisk {}

/// One wipe: where, how much to leave, and how it works through it.
#[derive(Debug, Clone)]
pub struct Run {
    pub dir: PathBuf,
    pub reserve_bytes: u64,
    pub passes: u32,
    pub lock_file: PathBuf,
    pub chunk_bytes: usize,
    pub file_max_bytes: u64,
    pub recheck_every_bytes: u64,
    pub progress_every: Duration,
}

impl Run {
    pub fn new(dir: PathBuf, reserve_bytes: u64, passes: u32) -> Run {
        Run {
            dir,
            reserve_bytes,
            passes,
            lock_file: wipe_lock_file(),
            chunk_bytes: 8 * 1024 * 1024,
            file_max_bytes: GIB,
            recheck_every_bytes: 256 * MIB,
            progress_every: Duration::from_millis(250),
        }
    }
}

/// `D:` for `d:` or `D:`, `None` for nothing. Anything else is an error: this
/// value ends up in a path that is created and filled, so it is only ever a bare
/// drive letter, never a path someone typed.
pub fn normalize_drive(value: Option<&str>) -> Result<Option<String>, WipeError> {
    let Some(value) = value.filter(|v| !v.is_empty()) else {
        return Ok(None);
    };
    let text = value.trim();
    match text.as_bytes() {
        [letter, b':'] if letter.is_ascii_alphabetic() => Ok(Some(text.to_ascii_uppercase())),
        _ => Err(WipeError::NotADrive),
    }
}

/// The filler folder for a drive: the profile's drive uses the folder beside the
/// settings, any other gets `<drive>\Prune-wipe`.
pub fn wipe_dir_for(drive: Option<&str>) -> Result<PathBuf, WipeError> {
    let own = wipe_dir();
    Ok(match normalize_drive(drive)? {
        Some(letter) if letter != drive_of(&own) => PathBuf::from(format!(r"{letter}\{DRIVE_WIPE_FOLDER}")),
        _ => own,
    })
}

/// The larger of 2 GB and 2 % of the drive's size.
pub fn default_reserve_bytes(total_bytes: u64) -> u64 {
    (total_bytes / 50).max(2 * GIB)
}

// ---------------------------------------------------------------- one at a time

/// Held while a wipe (or its estimate, or a sweep) is at work: a file opened with
/// no sharing, so it holds across processes and lets go if one is killed.
struct Lock(#[allow(dead_code)] File);

impl Lock {
    fn take(path: &Path) -> Result<Lock, WipeError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut options = OpenOptions::new();
        options.read(true).write(true).create(true).truncate(false);
        #[cfg(windows)]
        std::os::windows::fs::OpenOptionsExt::share_mode(&mut options, 0);
        match options.open(path) {
            Ok(file) => Ok(Lock(file)),
            // ERROR_SHARING_VIOLATION: someone else holds it.
            Err(e) if e.raw_os_error() == Some(32) => Err(WipeError::AlreadyRunning),
            Err(e) => Err(e.into()),
        }
    }
}

/// Whether a wipe holds the lock at `path`.
pub fn in_progress_at(path: &Path) -> bool {
    matches!(Lock::take(path), Err(WipeError::AlreadyRunning))
}

/// Whether a free-space wipe is running, in this process or another.
pub fn wipe_in_progress() -> bool {
    in_progress_at(&wipe_lock_file())
}

// -------------------------------------------------------------------- leftovers

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Removed {
    pub files: u64,
    pub bytes: u64,
}

fn is_link(path: &Path) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| m.file_type().is_symlink())
}

/// Deletes filler files in `dir`, and only files carrying the filler prefix. A
/// missing folder is nothing to do; the folder itself goes once it is empty. A
/// folder that is a link is left alone.
pub fn cleanup_leftovers(dir: &Path) -> Removed {
    let mut removed = Removed::default();
    if is_link(dir) {
        return removed;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return removed;
    };
    for entry in entries.flatten() {
        if !entry.file_name().to_string_lossy().starts_with(FILLER_PREFIX) {
            continue;
        }
        let size = entry.metadata().map_or(0, |m| m.len());
        // Locked or already gone: the next start tries again.
        if fs::remove_file(entry.path()).is_ok() {
            removed.files += 1;
            removed.bytes += size;
        }
    }
    let _ = fs::remove_dir(dir); // only succeeds when empty
    removed
}

/// Sweeps every folder given, unless a wipe holds the lock: that filler is in use.
pub fn cleanup_folders(lock_file: &Path, folders: &[PathBuf]) -> Removed {
    let mut total = Removed::default();
    let Ok(_held) = Lock::take(lock_file) else {
        return total;
    };
    for folder in folders {
        let removed = cleanup_leftovers(folder);
        total.files += removed.files;
        total.bytes += removed.bytes;
    }
    total
}

/// The start-up sweep: the profile's folder and `Prune-wipe` on each fixed drive.
pub fn cleanup_all_leftovers() -> Removed {
    let mut folders = vec![wipe_dir()];
    for drive in list_fixed_drives() {
        if let Ok(dir) = wipe_dir_for(Some(&drive.drive))
            && !folders.contains(&dir)
        {
            folders.push(dir);
        }
    }
    // Nothing to take the lock for, and nothing created, when no folder is there.
    folders.retain(|f| f.exists());
    if folders.is_empty() {
        return Removed::default();
    }
    cleanup_folders(&wipe_lock_file(), &folders)
}

/// Removes the filler when it goes out of scope, however that happens.
struct Sweep<'a>(&'a Path);

impl Drop for Sweep<'_> {
    fn drop(&mut self) {
        cleanup_leftovers(self.0);
    }
}

fn prepare_folder(dir: &Path) -> Result<(), WipeError> {
    fs::create_dir_all(dir)?;
    if is_link(dir) {
        return Err(WipeError::LinkedFolder);
    }
    Ok(())
}

// --------------------------------------------------------------------- the wipe

/// A filler file being written.
struct Filler {
    path: PathBuf,
    file: File,
    bytes: u64,
}

/// The next filler file, never an existing one: anything already there with that
/// name is not this run's to overwrite.
fn next_filler(dir: &Path, index: &mut u32) -> io::Result<Filler> {
    loop {
        *index += 1;
        let path = dir.join(format!("{FILLER_PREFIX}{index:04}.bin"));
        match OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(file) => return Ok(Filler { path, file, bytes: 0 }),
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
}

/// Writes filler until the reserve remains, once per pass. Both figures in the
/// result count all passes. An unexpected failure is an error; the filler is
/// deleted either way.
pub fn run(
    run: &Run,
    disk: &mut dyn Disk,
    cancel: &Cancel,
    on_progress: &mut dyn FnMut(&Progress),
) -> Result<Wiped, WipeError> {
    let passes = normalize_passes(run.passes);
    let pattern = Pattern::of(passes);
    let drive = drive_of(&run.dir);
    let started = Instant::now();
    let elapsed = |started: Instant| u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let mut wiped = Wiped { drive, bytes_written: 0, total_bytes: 0, elapsed_ms: 0, reason: None, passes, pattern };
    let _held = Lock::take(&run.lock_file)?;
    if cancel.is_cancelled() {
        wiped.reason = Some(Stopped::Aborted);
        return Ok(wiped);
    }
    // Before anything is written, so a link is refused without being swept.
    prepare_folder(&run.dir)?;
    // Declared before any open file, so it runs after they are closed.
    let _sweep = Sweep(&run.dir);
    let mut last_report: Option<Instant> = None;

    for pass in 1..=passes {
        let mut report = |wiped: &Wiped, force: bool| {
            if !force && last_report.is_some_and(|at| at.elapsed() < run.progress_every) {
                return;
            }
            last_report = Some(Instant::now());
            on_progress(&Progress {
                bytes_written: wiped.bytes_written,
                total_bytes: wiped.total_bytes,
                elapsed_ms: elapsed(started),
                pass,
                passes,
                pattern,
            });
        };
        prepare_folder(&run.dir)?;
        // A crashed run's filler, or the last pass's, would count as used space
        // and make this pass stop short.
        cleanup_leftovers(&run.dir);
        prepare_folder(&run.dir)?;

        let start_free = disk.free_bytes(&run.dir)?;
        let pass_total = start_free.saturating_sub(run.reserve_bytes);
        let before = wiped.bytes_written;
        let remaining = u64::from(passes - pass + 1);
        // Later passes are assumed to be the size of this one until the drive says otherwise.
        wiped.total_bytes = before + pass_total * remaining;
        if pass_total == 0 {
            report(&wiped, true);
            break;
        }

        let chunk = (run.chunk_bytes as u64).min(pass_total).max(1);
        let mut buffer = vec![0u8; chunk as usize];
        let mut free = start_free;
        let mut since_check = 0u64;
        let mut index = 0u32;
        let mut filler: Option<Filler> = None;

        while free > run.reserve_bytes {
            if cancel.is_cancelled() {
                wiped.reason = Some(Stopped::Aborted);
                break;
            }
            if filler.as_ref().is_none_or(|f| f.bytes >= run.file_max_bytes) {
                if let Some(full) = filler.take() {
                    disk.flush(&full.path, &full.file)?;
                }
                filler = Some(next_filler(&run.dir, &mut index)?);
            }
            let Some(current) = filler.as_mut() else { break };
            // Never past the reserve: the last chunk is shortened to fit.
            let length = (buffer.len() as u64).min(free - run.reserve_bytes).min(run.file_max_bytes - current.bytes);
            let slice = &mut buffer[..length as usize];
            // A fresh stream every chunk, so no two passes share a pattern.
            if pattern == Pattern::Random {
                fill_random(slice);
            }
            match disk.write(&current.path, &mut current.file, slice) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::StorageFull => {
                    wiped.reason = Some(Stopped::Full);
                    break;
                }
                Err(e) => return Err(e.into()),
            }
            wiped.bytes_written += length;
            current.bytes += length;
            free -= length;
            since_check += length;

            // Other programs are writing too: trust the drive over arithmetic.
            if since_check >= run.recheck_every_bytes {
                free = disk.free_bytes(&run.dir)?;
                since_check = 0;
                let this_pass = wiped.bytes_written - before + free.saturating_sub(run.reserve_bytes);
                wiped.total_bytes = wiped.bytes_written.max(before + this_pass * remaining);
            }
            report(&wiped, false);
        }

        // The pass is over. What it wrote reaches the disk, then the filler goes
        // so the drive has its space back. A stopped wipe skips the wait.
        if let Some(last) = filler.take()
            && wiped.reason != Some(Stopped::Aborted)
        {
            disk.flush(&last.path, &last.file)?;
        }
        if wiped.reason == Some(Stopped::Aborted) {
            break;
        }
        // Settled at what was actually written when it came in short.
        wiped.total_bytes = wiped.total_bytes.max(wiped.bytes_written);
        report(&wiped, true);
    }
    wiped.elapsed_ms = elapsed(started);
    Ok(wiped)
}

// ------------------------------------------------------------- what the rule does

/// The space on `drive`, from the list or, for one that is not on it, asked directly.
fn space_of(drives: &[FixedDrive], drive: &str) -> io::Result<Space> {
    if let Some(d) = drives.iter().find(|d| d.drive == drive) {
        return Ok(Space { free_bytes: d.free_bytes, total_bytes: d.total_bytes });
    }
    let (free_bytes, total_bytes) = drive_space(Path::new(&format!(r"{drive}\")))?;
    Ok(Space { free_bytes, total_bytes })
}

/// The wipe the settings ask for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub drive: String,
    pub dir: PathBuf,
    pub passes: u32,
    pub reserve_bytes: u64,
}

/// Turns the settings into a job. A chosen drive must be one of `drives` (this
/// PC's fixed disks): the value was saved earlier and the machine may have changed.
/// `profile_total` is the size of the profile's drive.
pub fn job_for(guards: &CleanGuards, drives: &[FixedDrive], profile_total: u64) -> Result<Job, WipeError> {
    let chosen = normalize_drive(guards.wipe_drive.as_deref())?;
    let own = drive_of(&wipe_dir());
    let total = match &chosen {
        Some(letter) => drives.iter().find(|d| &d.drive == letter).ok_or(WipeError::NotLocal)?.total_bytes,
        None => profile_total,
    };
    Ok(Job {
        dir: wipe_dir_for(chosen.as_deref())?,
        drive: chosen.unwrap_or(own),
        passes: normalize_passes(guards.wipe_passes),
        reserve_bytes: default_reserve_bytes(total),
    })
}

/// Runs the wipe the settings choose.
pub fn execute(
    guards: &CleanGuards,
    cancel: &Cancel,
    on_progress: &mut dyn FnMut(&Progress),
) -> Result<Wiped, WipeError> {
    let drives = list_fixed_drives();
    let profile_total = space_of(&drives, &drive_of(&wipe_dir())).map_or(0, |s| s.total_bytes);
    let job = job_for(guards, &drives, profile_total)?;
    let mut wiped = run(&Run::new(job.dir, job.reserve_bytes, job.passes), &mut RealDisk, cancel, on_progress)?;
    wiped.drive = job.drive;
    Ok(wiped)
}

// ---------------------------------------------------------------------- estimate

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Space {
    pub free_bytes: u64,
    pub total_bytes: u64,
}

/// An estimate to make: [`estimate`] fills this in for the real machine.
#[derive(Debug, Clone)]
pub struct Estimate {
    pub drive: String,
    pub dir: PathBuf,
    pub lock_file: PathBuf,
    pub passes: u32,
    pub space: Space,
    /// `None` for the default.
    pub reserve_bytes: Option<u64>,
    /// How long the write test lasts.
    pub sample: Duration,
    pub chunk_bytes: usize,
}

/// What a wipe would do, for the confirm dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WipeEstimate {
    pub drive: String,
    pub free_bytes: u64,
    pub total_bytes: u64,
    pub reserve_bytes: u64,
    pub passes: u32,
    pub pattern: Pattern,
    /// In one pass.
    pub bytes_to_write: u64,
    pub total_bytes_to_write: u64,
    pub bytes_per_second: u64,
    /// A rough time, never a promise: a drive slows as it fills. 0 with nothing to write.
    pub seconds: u64,
}

/// Writes a sample for up to the time given, and never more than the wipe itself
/// would, then times it to the disk. Returns bytes a second.
fn measure(request: &Estimate, bytes_to_write: u64) -> Result<u64, WipeError> {
    if bytes_to_write == 0 {
        return Ok(0);
    }
    prepare_folder(&request.dir)?;
    let _sweep = Sweep(&request.dir);
    let path = request.dir.join(format!("{FILLER_PREFIX}sample.bin"));
    let _ = fs::remove_file(&path);
    let mut file = OpenOptions::new().write(true).create_new(true).open(&path)?;
    let mut data = vec![0u8; (request.chunk_bytes as u64).min(bytes_to_write) as usize];
    let random = normalize_passes(request.passes) == 3;
    let started = Instant::now();
    let mut written = 0u64;
    loop {
        // Generating the random data is part of the speed.
        if random {
            fill_random(&mut data);
        }
        file.write_all(&data)?;
        written += data.len() as u64;
        if started.elapsed() >= request.sample || written + data.len() as u64 > bytes_to_write {
            break;
        }
    }
    // Flushed before timing, so the figure is the drive's and not the cache's.
    file.sync_all()?;
    let seconds = started.elapsed().as_secs_f64().max(0.001);
    drop(file);
    Ok((written as f64 / seconds).round().max(1.0) as u64)
}

pub fn estimate_with(request: &Estimate) -> Result<WipeEstimate, WipeError> {
    let _held = Lock::take(&request.lock_file)?;
    let passes = normalize_passes(request.passes);
    let reserve = request.reserve_bytes.unwrap_or_else(|| default_reserve_bytes(request.space.total_bytes));
    let bytes_to_write = request.space.free_bytes.saturating_sub(reserve);
    let total = bytes_to_write * u64::from(passes);
    let speed = measure(request, bytes_to_write)?;
    Ok(WipeEstimate {
        drive: request.drive.clone(),
        free_bytes: request.space.free_bytes,
        total_bytes: request.space.total_bytes,
        reserve_bytes: reserve,
        passes,
        pattern: Pattern::of(passes),
        bytes_to_write,
        total_bytes_to_write: total,
        bytes_per_second: speed,
        seconds: if speed == 0 { 0 } else { total.div_ceil(speed) },
    })
}

/// The estimate for this machine: about a second of real writing, then nothing
/// left behind.
pub fn estimate(drive: Option<&str>, passes: u32) -> Result<WipeEstimate, WipeError> {
    let chosen = normalize_drive(drive)?;
    let letter = chosen.clone().unwrap_or_else(|| drive_of(&wipe_dir()));
    let drives = list_fixed_drives();
    // A drive someone picked must be on the list; the profile's own is used as is.
    if chosen.is_some() && !drives.iter().any(|d| d.drive == letter) {
        return Err(WipeError::NotLocal);
    }
    let space = space_of(&drives, &letter)?;
    estimate_with(&Estimate {
        drive: letter,
        dir: wipe_dir_for(chosen.as_deref())?,
        lock_file: wipe_lock_file(),
        passes,
        space,
        reserve_bytes: None,
        sample: Duration::from_secs(1),
        chunk_bytes: 8 * 1024 * 1024,
    })
}
