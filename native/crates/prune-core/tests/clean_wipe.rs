//! The free-space wipe (3.x `cleanerActions/wipeFreeSpace.js`, both test files).
//! **Nothing here fills a drive.** The wipe is given a tiny pretend drive whose
//! free space is computed from the files it has really written into a temp
//! folder, so a few hundred kilobytes stand in for a whole disk.
#![cfg(windows)]

use std::cell::Cell;
use std::fs::File;
use std::io::{self, Write as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use prune_core::clean::actions::wipe::{
    self, DRIVE_WIPE_FOLDER, Disk, Estimate, FILLER_PREFIX, Pattern, Progress, Run, Space, Stopped, WipeError, Wiped,
    default_reserve_bytes, job_for, normalize_drive, wipe_dir_for,
};
use prune_core::clean::cancel::Cancel;
use prune_core::clean::guards::CleanGuards;
use prune_core::clean::local_drives::{FixedDrive, list_fixed_drives, profile_drive};
use prune_core::data_dirs::wipe_dir;

const KB: u64 = 1024;
const GB: u64 = 1024 * 1024 * 1024;

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("PruneTest-{}-wipe-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Scratch(dir)
    }
    fn dir(&self) -> PathBuf {
        self.0.join("wipe")
    }
    fn lock(&self) -> PathBuf {
        self.0.join("wipe.lock")
    }
    /// A wipe small enough to watch: 16 KB chunks, 100 KB files.
    fn run(&self, reserve: u64, passes: u32) -> Run {
        Run {
            chunk_bytes: 16 * 1024,
            file_max_bytes: 100 * KB,
            recheck_every_bytes: 16 * KB,
            progress_every: Duration::ZERO,
            lock_file: self.lock(),
            ..Run::new(self.dir(), reserve, passes)
        }
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn fillers(dir: &Path) -> Vec<PathBuf> {
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .map(|entries| {
            entries
                .flatten()
                .filter(|e| e.file_name().to_string_lossy().starts_with(FILLER_PREFIX))
                .map(|e| e.path())
                .collect()
        })
        .unwrap_or_default();
    found.sort();
    found
}

fn used(dir: &Path) -> u64 {
    fillers(dir).iter().filter_map(|p| std::fs::metadata(p).ok()).map(|m| m.len()).sum()
}

/// A drive of `total` bytes with `other` already taken, whose free space shrinks
/// as filler files really grow.
struct Fake {
    dir: PathBuf,
    total: u64,
    other: u64,
    asked: u32,
    /// On this `free_bytes` call another program takes this much.
    taken_at: Option<(u32, u64)>,
    fails_after: Option<u32>,
    /// Writes past this many report a full disk.
    full_after: Option<u32>,
    written: u32,
    flushed: Vec<PathBuf>,
    current: Option<PathBuf>,
    files: Vec<PathBuf>,
}

impl Fake {
    fn new(sc: &Scratch, total: u64, other: u64) -> Fake {
        Fake {
            dir: sc.dir(),
            total,
            other,
            asked: 0,
            taken_at: None,
            fails_after: None,
            full_after: None,
            written: 0,
            flushed: Vec::new(),
            current: None,
            files: Vec::new(),
        }
    }
    fn free_now(&self) -> u64 {
        self.total.saturating_sub(self.other + used(&self.dir))
    }
}

impl Disk for Fake {
    fn free_bytes(&mut self, _dir: &Path) -> io::Result<u64> {
        self.asked += 1;
        if self.fails_after.is_some_and(|n| self.asked > n) {
            return Err(io::Error::other("disk vanished"));
        }
        if let Some((at, bytes)) = self.taken_at
            && self.asked == at
        {
            self.other += bytes;
        }
        Ok(self.free_now())
    }
    fn write(&mut self, path: &Path, file: &mut File, chunk: &[u8]) -> io::Result<()> {
        self.written += 1;
        if self.full_after.is_some_and(|n| self.written > n) {
            return Err(io::Error::from(io::ErrorKind::StorageFull));
        }
        self.current = Some(path.to_owned());
        if !self.files.contains(&path.to_owned()) {
            self.files.push(path.to_owned());
        }
        file.write_all(chunk)
    }
    fn flush(&mut self, path: &Path, file: &File) -> io::Result<()> {
        self.flushed.push(path.to_owned());
        file.sync_all()
    }
}

fn go(run: &Run, disk: &mut Fake) -> Wiped {
    wipe::run(run, disk, &Cancel::never(), &mut |_| {}).unwrap()
}

// ------------------------------------------------------------------ one pass

#[test]
fn writes_until_only_the_reserve_is_left_then_puts_every_byte_back() {
    let sc = Scratch::new("a1");
    let mut disk = Fake::new(&sc, 1000 * KB, 100 * KB);
    let start = disk.free_now();
    let dir = sc.dir();
    let mut lowest = u64::MAX;
    let r = wipe::run(&sc.run(200 * KB, 1), &mut disk, &Cancel::never(), &mut |_| {
        lowest = lowest.min(900 * KB - used(&dir));
    })
    .unwrap();
    assert_eq!(r.reason, None);
    assert_eq!(r.bytes_written, start - 200 * KB);
    assert!(lowest >= 200 * KB, "the reserve is kept the whole time: {lowest}");
    assert_eq!(disk.free_now(), start);
    assert!(!sc.dir().exists());
}

#[test]
fn writes_nothing_when_there_is_no_more_free_than_the_reserve() {
    let sc = Scratch::new("a2");
    let mut disk = Fake::new(&sc, 1000 * KB, 900 * KB);
    let r = go(&sc.run(200 * KB, 1), &mut disk);
    assert_eq!(r.bytes_written, 0);
    assert!(fillers(&sc.dir()).is_empty());
}

#[test]
fn stops_early_keeping_the_reserve_when_something_else_fills_the_drive() {
    let sc = Scratch::new("a3");
    let mut disk = Fake::new(&sc, 1000 * KB, 0);
    disk.taken_at = Some((6, 300 * KB));
    let r = go(&sc.run(200 * KB, 1), &mut disk);
    assert!(r.bytes_written <= 500 * KB + 16 * KB, "{}", r.bytes_written);
    assert_eq!(disk.free_now(), 700 * KB, "the filler is gone; the other 300 KB remains");
}

#[test]
fn splits_the_filler_into_recognisably_named_files_no_bigger_than_the_cap() {
    let sc = Scratch::new("a4");
    let mut disk = Fake::new(&sc, 1000 * KB, 0);
    let dir = sc.dir();
    let (mut most, mut biggest) = (0, 0);
    wipe::run(&sc.run(300 * KB, 1), &mut disk, &Cancel::never(), &mut |_| {
        let files = fillers(&dir);
        most = most.max(files.len());
        biggest = files.iter().filter_map(|f| std::fs::metadata(f).ok()).map(|m| m.len()).fold(biggest, u64::max);
    })
    .unwrap();
    assert!(most > 1);
    assert!(biggest <= 100 * KB);
}

#[test]
fn writes_zeros_on_one_pass() {
    let sc = Scratch::new("a5");
    let mut disk = Fake::new(&sc, 300 * KB, 0);
    let dir = sc.dir();
    let mut sample = Vec::new();
    wipe::run(&sc.run(100 * KB, 1), &mut disk, &Cancel::never(), &mut |_| {
        if sample.is_empty()
            && let Some(first) = fillers(&dir).first()
        {
            sample = std::fs::read(first).unwrap_or_default();
        }
    })
    .unwrap();
    assert!(!sample.is_empty() && sample.iter().all(|b| *b == 0));
}

#[test]
fn reports_bytes_written_the_total_it_aims_for_and_elapsed_time() {
    let sc = Scratch::new("a6");
    let mut disk = Fake::new(&sc, 500 * KB, 0);
    let mut seen: Vec<Progress> = Vec::new();
    wipe::run(&sc.run(100 * KB, 1), &mut disk, &Cancel::never(), &mut |p| seen.push(*p)).unwrap();
    let last = seen.last().unwrap();
    assert_eq!((last.bytes_written, last.total_bytes), (400 * KB, 400 * KB));
    assert!(seen.iter().any(|p| p.bytes_written > 0 && p.bytes_written < 400 * KB));
}

#[test]
fn stops_promptly_when_cancelled_and_deletes_what_it_wrote() {
    let sc = Scratch::new("a7");
    let mut disk = Fake::new(&sc, 1000 * KB, 0);
    let cancel = Cancel::new();
    let stop = cancel.clone();
    let r = wipe::run(&sc.run(100 * KB, 1), &mut disk, &cancel, &mut |p| {
        if p.bytes_written >= 64 * KB {
            stop.cancel();
        }
    })
    .unwrap();
    assert_eq!(r.reason, Some(Stopped::Aborted));
    assert!(r.bytes_written < 200 * KB);
    assert!(!sc.dir().exists());
    assert_eq!(disk.free_now(), 1000 * KB);
}

#[test]
fn does_nothing_at_all_when_already_cancelled() {
    let sc = Scratch::new("a8");
    let mut disk = Fake::new(&sc, 1000 * KB, 0);
    let cancel = Cancel::new();
    cancel.cancel();
    let r = wipe::run(&sc.run(1, 1), &mut disk, &cancel, &mut |_| {}).unwrap();
    assert_eq!((r.reason, r.bytes_written), (Some(Stopped::Aborted), 0));
    assert_eq!(disk.asked, 0);
    assert!(!sc.dir().exists());
}

#[test]
fn deletes_the_filler_even_when_something_fails_mid_run() {
    let sc = Scratch::new("a9");
    let mut disk = Fake::new(&sc, 1000 * KB, 0);
    disk.fails_after = Some(4);
    let r = wipe::run(&sc.run(100 * KB, 1), &mut disk, &Cancel::never(), &mut |_| {});
    assert!(matches!(&r, Err(WipeError::Io(e)) if e.to_string() == "disk vanished"), "{r:?}");
    assert!(!sc.dir().exists());
    assert!(!wipe::in_progress_at(&sc.lock()));
}

#[test]
fn deletes_the_filler_even_when_the_run_panics() {
    let sc = Scratch::new("a9b");
    let run = sc.run(100 * KB, 1);
    let mut disk = Fake::new(&sc, 1000 * KB, 0);
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        wipe::run(&run, &mut disk, &Cancel::never(), &mut |p| assert!(p.bytes_written < 64 * KB, "boom"))
    }));
    assert!(panicked.is_err());
    assert!(!sc.dir().exists());
    assert!(!wipe::in_progress_at(&sc.lock()));
}

#[test]
fn stops_cleanly_not_with_an_error_if_the_drive_really_runs_out_of_room() {
    let sc = Scratch::new("a10");
    let mut disk = Fake::new(&sc, 1000 * KB, 0);
    disk.full_after = Some(3);
    let r = go(&sc.run(100 * KB, 1), &mut disk);
    assert_eq!(r.reason, Some(Stopped::Full));
    assert_eq!(r.bytes_written, 48 * KB);
    assert!(!sc.dir().exists());
}

#[test]
fn every_filler_file_is_flushed_to_the_disk_before_it_is_deleted() {
    // Windows throws away what is still only in its cache when a file is deleted,
    // so an unflushed filler overwrites nothing.
    let sc = Scratch::new("a11");
    let mut disk = Fake::new(&sc, 1000 * KB, 0);
    go(&sc.run(300 * KB, 3), &mut disk);
    assert!(disk.files.len() >= 2);
    assert_eq!(disk.flushed.len(), 3 * disk.files.len(), "each file, each pass");
    assert!(disk.files.iter().all(|f| disk.flushed.contains(f)));
}

#[test]
fn a_second_wipe_is_refused_while_one_runs() {
    let sc = Scratch::new("a12");
    let run = sc.run(100 * KB, 1);
    let mut disk = Fake::new(&sc, 1000 * KB, 0);
    let mut inner = None;
    let lock = sc.lock();
    wipe::run(&run, &mut disk, &Cancel::never(), &mut |_| {
        if inner.is_none() {
            assert!(wipe::in_progress_at(&lock));
            let mut other = Fake::new(&sc, 1000 * KB, 0);
            inner = Some(wipe::run(&run, &mut other, &Cancel::never(), &mut |_| {}));
        }
    })
    .unwrap();
    assert!(matches!(inner, Some(Err(WipeError::AlreadyRunning))), "{inner:?}");
    assert!(!wipe::in_progress_at(&lock));
}

#[test]
fn a_wipe_folder_that_is_a_link_is_refused() {
    let sc = Scratch::new("a13");
    let elsewhere = sc.0.join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    std::fs::write(elsewhere.join(format!("{FILLER_PREFIX}0001.bin")), "not ours to delete").unwrap();
    let ok =
        std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(sc.dir()).arg(&elsewhere).output().unwrap();
    assert!(ok.status.success());
    let mut disk = Fake::new(&sc, 1000 * KB, 0);
    let r = wipe::run(&sc.run(100 * KB, 1), &mut disk, &Cancel::never(), &mut |_| {});
    assert!(matches!(r, Err(WipeError::LinkedFolder)), "{r:?}");
    assert_eq!(std::fs::read_dir(&elsewhere).unwrap().count(), 1, "nothing written and nothing deleted");
}

// ------------------------------------------------------------- more passes

#[test]
fn fills_the_free_space_once_per_pass_handing_it_back_between_passes() {
    let sc = Scratch::new("b1");
    let mut disk = Fake::new(&sc, 1000 * KB, 100 * KB);
    let start = disk.free_now();
    let dir = sc.dir();
    let mut seen = Vec::new();
    let mut free_at_pass_start = Vec::new();
    let r = wipe::run(&sc.run(200 * KB, 3), &mut disk, &Cancel::never(), &mut |p| {
        if seen.last() != Some(&p.pass) {
            seen.push(p.pass);
            free_at_pass_start.push(900 * KB - used(&dir));
        }
    })
    .unwrap();
    assert_eq!(r.passes, 3);
    assert_eq!(r.bytes_written, 3 * (start - 200 * KB));
    assert_eq!(seen, [1, 2, 3]);
    assert!(free_at_pass_start[1..].iter().all(|f| *f > 600 * KB), "{free_at_pass_start:?}");
    assert_eq!(disk.free_now(), start);
    assert!(!sc.dir().exists());
}

#[test]
fn aims_at_the_whole_job_in_the_total_so_progress_runs_to_full_once() {
    let sc = Scratch::new("b2");
    let mut disk = Fake::new(&sc, 500 * KB, 0);
    let mut seen: Vec<Progress> = Vec::new();
    wipe::run(&sc.run(100 * KB, 3), &mut disk, &Cancel::never(), &mut |p| seen.push(*p)).unwrap();
    let last = seen.last().unwrap();
    assert_eq!((last.bytes_written, last.total_bytes), (1200 * KB, 1200 * KB));
    assert!(seen.iter().all(|p| p.bytes_written <= p.total_bytes));
}

#[test]
fn writes_random_data_on_three_passes_a_different_stream_each_time() {
    let sc = Scratch::new("b3");
    let mut disk = Fake::new(&sc, 300 * KB, 0);
    let dir = sc.dir();
    let mut firsts: Vec<(u32, Vec<u8>)> = Vec::new();
    wipe::run(&sc.run(100 * KB, 3), &mut disk, &Cancel::never(), &mut |p| {
        if firsts.iter().all(|(pass, _)| *pass != p.pass)
            && let Some(first) = fillers(&dir).first()
            && let Ok(bytes) = std::fs::read(first)
            && bytes.len() >= 4096
        {
            firsts.push((p.pass, bytes[..4096].to_vec()));
        }
    })
    .unwrap();
    assert_eq!(firsts.iter().map(|f| f.0).collect::<Vec<_>>(), [1, 2, 3]);
    assert!(firsts.iter().all(|(_, b)| b.iter().any(|x| *x != 0)));
    assert_ne!(firsts[0].1, firsts[1].1);
}

#[test]
fn says_what_it_wrote_zeros_for_one_pass_random_data_for_three() {
    let sc = Scratch::new("b4");
    assert_eq!(go(&sc.run(100 * KB, 1), &mut Fake::new(&sc, 300 * KB, 0)).pattern, Pattern::Zeros);
    assert_eq!(go(&sc.run(100 * KB, 3), &mut Fake::new(&sc, 300 * KB, 0)).pattern, Pattern::Random);
}

#[test]
fn treats_any_passes_value_other_than_3_as_one_zero_pass() {
    let sc = Scratch::new("b5");
    let r = go(&sc.run(100 * KB, 2), &mut Fake::new(&sc, 300 * KB, 0));
    assert_eq!((r.passes, r.pattern), (1, Pattern::Zeros));
}

#[test]
fn stops_in_the_middle_of_a_later_pass_when_cancelled() {
    let sc = Scratch::new("b6");
    let mut disk = Fake::new(&sc, 500 * KB, 0);
    let cancel = Cancel::new();
    let stop = cancel.clone();
    let r = wipe::run(&sc.run(100 * KB, 3), &mut disk, &cancel, &mut |p| {
        if p.pass == 2 && p.bytes_written > 432 * KB {
            stop.cancel();
        }
    })
    .unwrap();
    assert_eq!(r.reason, Some(Stopped::Aborted));
    assert!(r.bytes_written > 400 * KB && r.bytes_written < 1200 * KB);
    assert!(!sc.dir().exists());
    assert_eq!(disk.free_now(), 500 * KB);
}

// ---------------------------------------------------------------- leftovers

fn filler(dir: &Path, n: u32, bytes: u64) {
    std::fs::create_dir_all(dir).unwrap();
    std::fs::write(dir.join(format!("{FILLER_PREFIX}{n:04}.bin")), vec![0u8; bytes as usize]).unwrap();
}

#[test]
fn cleanup_after_a_simulated_kill_removes_only_prune_named_files() {
    let sc = Scratch::new("l1");
    filler(&sc.dir(), 1, 8 * KB);
    filler(&sc.dir(), 2, 8 * KB);
    std::fs::write(sc.dir().join("notes.txt"), "mine").unwrap();
    let removed = wipe::cleanup_leftovers(&sc.dir());
    assert_eq!((removed.files, removed.bytes), (2, 16 * KB));
    let left: Vec<_> = std::fs::read_dir(sc.dir()).unwrap().flatten().map(|e| e.file_name()).collect();
    assert_eq!(left, ["notes.txt"]);
}

#[test]
fn cleanup_is_nothing_when_there_is_no_folder_and_removes_an_emptied_one() {
    let sc = Scratch::new("l2");
    let removed = wipe::cleanup_leftovers(&sc.dir());
    assert_eq!((removed.files, removed.bytes), (0, 0));
    filler(&sc.dir(), 1, KB);
    wipe::cleanup_leftovers(&sc.dir());
    assert!(!sc.dir().exists());
}

#[test]
fn leftovers_go_before_a_new_wipe_so_a_crashed_run_cannot_make_it_start_short() {
    let sc = Scratch::new("l3");
    let mut disk = Fake::new(&sc, 300 * KB, 0);
    filler(&sc.dir(), 99, 50 * KB);
    let r = go(&sc.run(100 * KB, 1), &mut disk);
    assert_eq!(r.bytes_written, 200 * KB);
}

#[test]
fn the_start_up_sweep_covers_every_folder_it_is_given() {
    let sc = Scratch::new("l4");
    let other = sc.0.join("other-drive").join(DRIVE_WIPE_FOLDER);
    filler(&sc.dir(), 1, KB);
    filler(&other, 1, KB);
    let removed = wipe::cleanup_folders(&sc.lock(), &[sc.dir(), other.clone(), sc.0.join("missing")]);
    assert_eq!((removed.files, removed.bytes), (2, 2 * KB));
    assert!(!sc.dir().exists() && !other.exists());
}

#[test]
fn the_start_up_sweep_leaves_a_wipe_that_is_running_alone() {
    // A scheduled clean in another process may be wiping while the app starts.
    let sc = Scratch::new("l5");
    let mut disk = Fake::new(&sc, 500 * KB, 0);
    let (lock, dir) = (sc.lock(), sc.dir());
    let swept = Cell::new(None);
    wipe::run(&sc.run(100 * KB, 1), &mut disk, &Cancel::never(), &mut |_| {
        if swept.get().is_none() {
            swept.set(Some(wipe::cleanup_folders(&lock, std::slice::from_ref(&dir)).files));
        }
    })
    .unwrap();
    assert_eq!(swept.get(), Some(0));
}

// ------------------------------------------------------------------ estimate

fn estimate(sc: &Scratch, drive: &str, free: u64, reserve: u64, passes: u32) -> Estimate {
    Estimate {
        drive: drive.to_owned(),
        dir: sc.dir(),
        lock_file: sc.lock(),
        passes,
        space: Space { free_bytes: free, total_bytes: 1000 * KB },
        reserve_bytes: Some(reserve),
        sample: Duration::from_millis(20),
        chunk_bytes: 16 * 1024,
    }
}

#[test]
fn an_estimate_reads_the_drive_the_reserve_what_would_be_written_and_a_measured_speed() {
    let sc = Scratch::new("e1");
    let e = wipe::estimate_with(&estimate(&sc, "C:", 600 * KB, 100 * KB, 1)).unwrap();
    assert_eq!((e.free_bytes, e.reserve_bytes, e.bytes_to_write), (600 * KB, 100 * KB, 500 * KB));
    assert!(e.bytes_per_second > 0 && e.seconds > 0);
    assert!(fillers(&sc.dir()).is_empty() && !sc.dir().exists(), "the sample is gone");
}

#[test]
fn an_estimate_says_zero_to_write_at_or_under_the_reserve_and_writes_no_sample() {
    let sc = Scratch::new("e2");
    let e = wipe::estimate_with(&estimate(&sc, "C:", 100 * KB, 500 * KB, 1)).unwrap();
    assert_eq!((e.bytes_to_write, e.seconds, e.bytes_per_second), (0, 0, 0));
}

#[test]
fn an_estimate_scales_the_time_by_the_passes() {
    let sc = Scratch::new("e3");
    let e = wipe::estimate_with(&estimate(&sc, "D:", 600 * KB, 100 * KB, 3)).unwrap();
    assert_eq!((e.drive.as_str(), e.passes, e.pattern), ("D:", 3, Pattern::Random));
    assert_eq!((e.bytes_to_write, e.total_bytes_to_write), (500 * KB, 1500 * KB));
    assert_eq!(e.seconds, (1500 * KB).div_ceil(e.bytes_per_second));
}

// ---------------------------------------------------- drives and the job

#[test]
fn keeps_the_larger_of_2_gb_and_2_percent_of_the_drive_free() {
    assert_eq!(default_reserve_bytes(100 * GB), 2 * GB);
    assert_eq!(default_reserve_bytes(1000 * GB), 20 * GB);
    assert_eq!(default_reserve_bytes(0), 2 * GB);
}

#[test]
fn uses_the_folder_beside_settings_for_the_profile_drive_and_its_own_folder_elsewhere() {
    let own = profile_drive();
    assert_eq!(wipe_dir_for(None).unwrap(), wipe_dir());
    assert_eq!(wipe_dir_for(Some(&own)).unwrap(), wipe_dir());
    let other = if own == "Z:" { "Y:" } else { "Z:" };
    let want = PathBuf::from(format!(r"{other}\{DRIVE_WIPE_FOLDER}"));
    assert_eq!(wipe_dir_for(Some(other)).unwrap(), want);
    assert_eq!(wipe_dir_for(Some(&other.to_lowercase())).unwrap(), want);
}

#[test]
fn refuses_anything_that_is_not_a_bare_drive_letter() {
    for bad in [r"C:\Windows", "C", r"\\server\share", "..", r"C:\..", "/", "CD:", "1:"] {
        assert!(matches!(normalize_drive(Some(bad)), Err(WipeError::NotADrive)), "{bad}");
        assert!(wipe_dir_for(Some(bad)).is_err(), "{bad}");
    }
    assert_eq!(normalize_drive(None).unwrap(), None);
    assert_eq!(normalize_drive(Some("")).unwrap(), None);
    assert_eq!(normalize_drive(Some(" d: ")).unwrap().as_deref(), Some("D:"));
}

fn fixed(drive: &str, total: u64) -> FixedDrive {
    FixedDrive { drive: drive.to_owned(), label: String::new(), total_bytes: total, free_bytes: total / 2 }
}

fn guards(drive: Option<&str>, passes: u32) -> CleanGuards {
    CleanGuards { wipe_drive: drive.map(str::to_owned), wipe_passes: passes, ..CleanGuards::default() }
}

#[test]
fn the_job_takes_the_drive_and_passes_from_the_settings_with_that_drives_reserve() {
    let other = if profile_drive() == "Z:" { "Y:" } else { "Z:" };
    let job = job_for(&guards(Some(other), 3), &[fixed(other, 1000 * GB)], 100 * GB).unwrap();
    assert_eq!((job.drive.as_str(), job.passes, job.reserve_bytes), (other, 3, 20 * GB));
    assert_eq!(job.dir, PathBuf::from(format!(r"{other}\{DRIVE_WIPE_FOLDER}")));
}

#[test]
fn the_job_defaults_to_the_profile_drive_and_one_pass() {
    let job = job_for(&guards(None, 1), &[], 500 * GB).unwrap();
    assert_eq!((job.drive.clone(), job.passes, job.reserve_bytes), (profile_drive(), 1, 10 * GB));
    assert_eq!(job.dir, wipe_dir());
}

#[test]
fn an_unlisted_drive_is_refused() {
    // A memory stick saved as the wipe's drive, a network share, a drive that is gone.
    let other = if profile_drive() == "Z:" { "Y:" } else { "Z:" };
    let r = job_for(&guards(Some(other), 1), &[fixed(&profile_drive(), 100 * GB)], 100 * GB);
    assert!(matches!(r, Err(WipeError::NotLocal)), "{r:?}");
    let r = job_for(&guards(Some(r"C:\Windows"), 1), &[fixed("C:", 100 * GB)], 100 * GB);
    assert!(matches!(r, Err(WipeError::NotADrive)), "{r:?}");
}

#[test]
fn lists_this_machines_fixed_drives_in_letter_order() {
    let drives = list_fixed_drives();
    assert!(drives.iter().any(|d| d.drive == profile_drive()), "{drives:?}");
    assert!(drives.windows(2).all(|w| w[0].drive < w[1].drive));
    assert!(drives.iter().all(|d| d.total_bytes > 0 && d.free_bytes <= d.total_bytes && d.drive.len() == 2));
}
