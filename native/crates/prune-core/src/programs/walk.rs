//! Walking install folders (`measureFolder` in `installSize.js`,
//! `measureDirectory` in `leftoverWalk.js`, `holdsExecutable` in
//! `unregisteredFolders.js`).
//!
//! 3.x does a `readdir` and then a `stat` per file. `FindFirstFileExW` hands
//! back each entry's size with the name, so one pass over a directory is one
//! system call per few hundred entries: this is where most of the speed-up
//! for sizes comes from.

use std::ops::ControlFlow;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant};

use windows::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_NOACCESS, HANDLE};
use windows::Win32::Storage::FileSystem::{
    FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_HIDDEN, FILE_ATTRIBUTE_REPARSE_POINT, FIND_FIRST_EX_LARGE_FETCH,
    FindClose, FindExInfoBasic, FindExSearchNameMatch, FindFirstFileExW, FindNextFileW, WIN32_FIND_DATAW,
};
use windows::core::HSTRING;

use super::paths::is_inside;

/// `IO_REPARSE_TAG_SYMLINK` and `IO_REPARSE_TAG_MOUNT_POINT` (junctions).
/// Node reports both as links, not as files or directories, so 3.x never
/// follows them; other reparse points (OneDrive placeholders) are ordinary.
pub(crate) const TAG_SYMLINK: u32 = 0xA000_000C;
pub(crate) const TAG_MOUNT_POINT: u32 = 0xA000_0003;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub is_dir: bool,
    /// A symlink or junction: neither followed nor counted.
    pub is_link: bool,
    /// Hidden: PowerShell's `Get-ChildItem` without `-Force` leaves these
    /// out, which the Moderate leftover search reproduces.
    pub hidden: bool,
    pub size: u64,
    /// Last write time, milliseconds since 1970 (Node's `mtimeMs`): the
    /// "ignore anything touched in the last N hours" guard reads it, and it
    /// comes with the name for free.
    pub modified_ms: u64,
}

/// Why a directory could not be listed. Deep Clean has to tell these apart:
/// a folder Windows refuses to list (Prefetch, without administrator rights)
/// exists and is not empty, so it is reported as needing administrator and
/// never read as 0 bytes; a missing one is simply nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadDirError {
    /// Access denied: it is there, and this process may not look inside.
    Denied,
    /// Not there (or not a folder).
    Missing,
    /// Anything else (a sharing violation, a failing drive).
    Other,
}

/// A `FILETIME` (100 ns ticks since 1601) as milliseconds since 1970.
fn filetime_ms(low: u32, high: u32) -> u64 {
    let ticks = (u64::from(high) << 32) | u64::from(low);
    (ticks / 10_000).saturating_sub(11_644_473_600_000)
}

/// `\\?\` form, so a path past 260 characters still opens (Node does the
/// same on Windows).
pub(crate) fn extended(dir: &Path) -> String {
    let text = dir.to_string_lossy().replace('/', "\\");
    if text.starts_with(r"\\?\") {
        text
    } else if let Some(unc) = text.strip_prefix(r"\\") {
        format!(r"\\?\UNC\{unc}")
    } else {
        format!(r"\\?\{text}")
    }
}

/// The entries of one directory, or `None` when it cannot be opened
/// (missing or refused: neither is worth failing a measure over).
pub fn read_dir(dir: &Path) -> Option<Vec<Entry>> {
    read_dir_checked(dir).ok()
}

/// What [`list_tree`] tells its visitor: the folder, its depth, what is in it,
/// and where to put the folders to go into next.
pub type Visit<'a> =
    dyn FnMut(&str, usize, Result<Vec<Entry>, ReadDirError>, &mut Vec<(String, usize)>) -> ControlFlow<()> + 'a;

/// Lists a tree with several threads at once: waiting for the listings is most
/// of a walk, and a disk answers many at a time. `visit` runs on the calling
/// thread, one folder at a time, in no promised order.
pub fn list_tree(root: String, visit: &mut Visit) {
    list_trees(vec![root], visit);
}

/// More than eight at once made no walk faster.
pub(crate) fn walk_threads() -> usize {
    std::thread::available_parallelism().map_or(4, |n| n.get()).min(8)
}

/// Few enough to be looked into before any thread is started.
const FEW: usize = 8;

/// [`list_tree`] for several trees in one walk: a Temp folder can hold tens of
/// thousands of folders, and a set of threads for each is most of the time.
pub fn list_trees(roots: Vec<String>, visit: &mut Visit) {
    let mut next = Vec::new();
    if roots.len() <= FEW {
        for root in roots {
            let listing = read_dir_checked(Path::new(&root));
            if visit(&root, 0, listing, &mut next).is_break() {
                return;
            }
        }
    } else {
        next.extend(roots.into_iter().map(|root| (root, 0)));
    }
    // Folders with nothing under them need no threads.
    if next.is_empty() {
        return;
    }
    let threads = walk_threads();
    let (jobs, queue) = mpsc::channel::<(String, usize)>();
    let (done, listings) = mpsc::channel();
    let queue = Mutex::new(queue);
    let stop = AtomicBool::new(false);
    std::thread::scope(|scope| {
        for _ in 0..threads {
            let done = done.clone();
            let (queue, stop) = (&queue, &stop);
            scope.spawn(move || {
                loop {
                    let job = queue.lock().unwrap_or_else(PoisonError::into_inner).recv();
                    let Ok((dir, depth)) = job else { break };
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let listing = read_dir_checked(Path::new(&dir));
                    if done.send((dir, depth, listing)).is_err() {
                        break;
                    }
                }
            });
        }
        drop(done);
        // Held here, so a panic in `visit` closes it and the threads end.
        let jobs = jobs;
        let mut waiting = 0usize;
        loop {
            for job in next.drain(..) {
                waiting += usize::from(jobs.send(job).is_ok());
            }
            if waiting == 0 {
                break;
            }
            let Ok((dir, depth, listing)) = listings.recv() else { break };
            waiting -= 1;
            if visit(&dir, depth, listing, &mut next).is_break() {
                break;
            }
        }
        stop.store(true, Ordering::Relaxed);
    });
}

/// [`read_dir`], saying why when it cannot be read.
pub fn read_dir_checked(dir: &Path) -> Result<Vec<Entry>, ReadDirError> {
    let pattern = HSTRING::from(format!(r"{}\*", extended(dir).trim_end_matches('\\')));
    let mut data = WIN32_FIND_DATAW::default();
    // SAFETY: `data` is a valid WIN32_FIND_DATAW for the call, and the handle is closed below.
    let handle: HANDLE = unsafe {
        FindFirstFileExW(
            &pattern,
            FindExInfoBasic,
            (&raw mut data).cast(),
            FindExSearchNameMatch,
            None,
            FIND_FIRST_EX_LARGE_FETCH,
        )
    }
    .map_err(|e| {
        let code = e.code();
        if code == ERROR_ACCESS_DENIED.to_hresult() || code == ERROR_NOACCESS.to_hresult() {
            ReadDirError::Denied
        } else if code == windows::Win32::Foundation::ERROR_FILE_NOT_FOUND.to_hresult()
            || code == windows::Win32::Foundation::ERROR_PATH_NOT_FOUND.to_hresult()
            || code == windows::Win32::Foundation::ERROR_DIRECTORY.to_hresult()
        {
            ReadDirError::Missing
        } else {
            ReadDirError::Other
        }
    })?;
    let mut entries = Vec::new();
    loop {
        let end = data.cFileName.iter().position(|c| *c == 0).unwrap_or(data.cFileName.len());
        let name = String::from_utf16_lossy(&data.cFileName[..end]);
        if name != "." && name != ".." {
            let attrs = data.dwFileAttributes;
            let link = attrs & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0
                && matches!(data.dwReserved0, TAG_SYMLINK | TAG_MOUNT_POINT);
            entries.push(Entry {
                name,
                is_dir: attrs & FILE_ATTRIBUTE_DIRECTORY.0 != 0 && !link,
                is_link: link,
                hidden: attrs & FILE_ATTRIBUTE_HIDDEN.0 != 0,
                size: (u64::from(data.nFileSizeHigh) << 32) | u64::from(data.nFileSizeLow),
                modified_ms: filetime_ms(data.ftLastWriteTime.dwLowDateTime, data.ftLastWriteTime.dwHighDateTime),
            });
        }
        // SAFETY: as above.
        match unsafe { FindNextFileW(handle, &mut data) } {
            Ok(()) => {}
            // ERROR_NO_MORE_FILES is the end; any other failure ends the listing too.
            Err(_) => break,
        }
    }
    // SAFETY: the handle came from FindFirstFileExW.
    unsafe {
        let _ = FindClose(handle);
    }
    Ok(entries)
}

/// Total bytes of every file under `folder`, leaving out any directory in
/// `exclude`. Exclusions exist because install folders nest: Ubisoft
/// Connect's folder held a 54 GB game that has its own row, and counting it
/// twice made the column add up to more than the drive holds. Unreadable
/// directories contribute nothing.
pub fn measure_folder(folder: &str, exclude: &[String]) -> u64 {
    let mut total = 0;
    let mut stack = vec![folder.to_owned()];
    while let Some(current) = stack.pop() {
        if exclude.iter().any(|e| is_inside(&current, e)) {
            continue;
        }
        let Some(entries) = read_dir(Path::new(&current)) else { continue };
        for entry in entries {
            if entry.is_dir {
                stack.push(format!(r"{}\{}", current.trim_end_matches('\\'), entry.name));
            } else if !entry.is_link {
                total += entry.size;
            }
        }
    }
    total
}

/// Bytes under a path for the size shown next to a leftover or a "Not
/// registered" folder: bounded by entries and by time, stopping with what
/// it has counted (`measureDirectory`). Links are not followed.
pub fn measure_directory(path: &str, max_entries: usize, budget: Duration) -> u64 {
    // 3.x starts with an lstat on the root: a link counts nothing, a file is its own size.
    match std::fs::symlink_metadata(path) {
        Err(_) => return 0,
        Ok(meta) if meta.file_type().is_symlink() => return 0,
        Ok(meta) if !meta.is_dir() => return meta.len(),
        Ok(_) => {}
    }
    let started = Instant::now();
    let (mut total, mut seen) = (0u64, 0usize);
    let mut stack = vec![path.to_owned()];
    // 3.x checks the budget before every path it takes off its stack, files
    // included, so it stops after `max_entries` files even inside one folder.
    let over = |seen: usize| seen >= max_entries || started.elapsed() > budget;
    'walk: while let Some(current) = stack.pop() {
        if over(seen) {
            break;
        }
        let Some(entries) = read_dir(Path::new(&current)) else { continue };
        for entry in entries {
            if entry.is_dir {
                stack.push(format!(r"{}\{}", current.trim_end_matches('\\'), entry.name));
            } else if !entry.is_link {
                if over(seen) {
                    break 'walk;
                }
                total += entry.size;
                seen += 1;
            }
        }
    }
    total
}

/// Whether a folder holds an executable anywhere, looking at no more than
/// `budget` entries: a folder of data files is not a program.
pub fn holds_executable(dir: &str, budget: usize) -> bool {
    let mut queue = std::collections::VecDeque::from([dir.to_owned()]);
    let mut seen = 0;
    while let Some(current) = queue.pop_front() {
        if seen >= budget {
            break;
        }
        let Some(entries) = read_dir(Path::new(&current)) else { continue };
        for entry in entries {
            seen += 1;
            let lower = entry.name.to_lowercase();
            if !entry.is_dir && !entry.is_link && [".exe", ".com", ".bat", ".cmd"].iter().any(|e| lower.ends_with(e)) {
                return true;
            }
            if entry.is_dir {
                queue.push_back(format!(r"{}\{}", current.trim_end_matches('\\'), entry.name));
            }
        }
    }
    false
}

/// Measures several folders on four threads: they are independent, and the
/// walk is bound by metadata reads, so this is a clear win over 3.x's one at
/// a time. Each job is a folder and the nested folders to leave out; the
/// answers come back in the same order.
pub fn measure_many(jobs: &[(String, Vec<String>)]) -> Vec<u64> {
    use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
    let next = AtomicUsize::new(0);
    let results: Vec<AtomicU64> = jobs.iter().map(|_| AtomicU64::new(0)).collect();
    std::thread::scope(|scope| {
        for _ in 0..jobs.len().clamp(1, 4) {
            scope.spawn(|| {
                while let Some(i) = Some(next.fetch_add(1, Ordering::Relaxed)).filter(|i| *i < jobs.len()) {
                    results[i].store(measure_folder(&jobs[i].0, &jobs[i].1), Ordering::Relaxed);
                }
            });
        }
    });
    results.iter().map(|r| r.load(Ordering::Relaxed)).collect()
}
