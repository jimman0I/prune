//! The folder walk: opens every folder under a path (3.x `services/diskScan.js`).
//!
//! 3.x listed a folder and then asked about each file in turn. One call here
//! returns a few hundred entries with their size, their size on disk and the
//! file's own number, so a file with several names is counted once without
//! opening it. There is no time limit: the person has a Stop button, and what was
//! read until then is kept.
use std::collections::HashSet;
use std::time::{Duration, Instant};

use super::exclude::Exclusions;
use super::fold::{ExtTotals, KEEP_FILES_PER_FOLDER, ext_rows, fold_files};
use super::live::LiveTree;
use super::paths::join;
use super::{DEFAULT_MAX_DEPTH, Kind, Mark, Node, Tree, sort_by_size};
use crate::clean::cancel::Cancel;

const PROGRESS_EVERY: Duration = Duration::from_millis(200);
const PICTURE_EVERY: Duration = Duration::from_millis(1500);
/// Folders nest as deep as anyone likes, and the walk follows them.
const STACK_BYTES: usize = 256 * 1024 * 1024;

#[derive(Debug, Clone, Default)]
pub struct Progress {
    pub files: u64,
    pub bytes: u64,
    /// What has been found so far, now and then.
    pub picture: Option<Tree>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Walked {
    /// `truncated` when it was stopped.
    pub tree: Tree,
    pub files: u64,
    pub bytes: u64,
}

/// `floor(percent)` of what is in use, never 100 before it is done; `None` when
/// what is in use is not known (3.x `lib/scanPercent.js`).
pub fn percent(bytes: u64, in_use: Option<u64>) -> Option<u8> {
    let in_use = in_use.filter(|b| *b > 0)?;
    Some((u128::from(bytes) * 100 / u128::from(in_use)).min(99) as u8)
}

/// Scans `path`, telling `progress` how it is going. The error is for the person.
pub fn scan_folder(
    path: &str,
    exclusions: &Exclusions,
    cancel: &Cancel,
    progress: &mut (dyn FnMut(Progress) + Send),
) -> Result<Walked, String> {
    scan_folder_with(path, exclusions, cancel, progress, DEFAULT_MAX_DEPTH, KEEP_FILES_PER_FOLDER)
}

pub fn scan_folder_with(
    path: &str,
    exclusions: &Exclusions,
    cancel: &Cancel,
    progress: &mut (dyn FnMut(Progress) + Send),
    max_depth: usize,
    keep_files: usize,
) -> Result<Walked, String> {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .stack_size(STACK_BYTES)
            .spawn_scoped(scope, || walk(path, exclusions, cancel, progress, max_depth, keep_files))
            .map_err(|e| e.to_string())?
            .join()
            .unwrap_or_else(|_| Err("The scan stopped unexpectedly.".into()))
    })
}

struct Walk<'a> {
    exclusions: &'a Exclusions,
    cancel: &'a Cancel,
    progress: &'a mut (dyn FnMut(Progress) + Send),
    lister: list::Lister,
    keep: usize,
    /// Numbers of files already counted.
    seen: HashSet<u64>,
    exts: ExtTotals,
    live: LiveTree,
    /// Names from the scanned folder down to the one being read.
    folders: Vec<String>,
    files: u64,
    bytes: u64,
    told: Instant,
    pictured: Instant,
}

fn walk(
    path: &str,
    exclusions: &Exclusions,
    cancel: &Cancel,
    progress: &mut (dyn FnMut(Progress) + Send),
    max_depth: usize,
    keep: usize,
) -> Result<Walked, String> {
    let trimmed = path.trim().trim_end_matches(['\\', '/']);
    // A drive needs its backslash: `C:` alone means "where that drive is now".
    let start = if trimmed.ends_with(':') { format!(r"{trimmed}\") } else { trimmed.to_owned() };
    let name = trimmed.rsplit(['\\', '/']).next().unwrap_or(trimmed);
    let unreadable = || format!("Could not read \"{path}\" -- it may not exist or may not be accessible.");
    let meta = std::fs::metadata(&start).map_err(|_| unreadable())?;
    if !meta.is_dir() {
        return Err(unreadable());
    }
    let now = Instant::now();
    let mut w = Walk {
        exclusions,
        cancel,
        progress,
        lister: list::Lister::new(&start),
        keep,
        seen: HashSet::new(),
        exts: ExtTotals::new(),
        live: LiveTree::new(name),
        folders: Vec::new(),
        files: 0,
        bytes: 0,
        told: now,
        pictured: now,
    };
    let modified =
        meta.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as i64);
    let mut root = Node { name: name.into(), modified, ..Node::default() };
    w.folder(&mut root, &start, max_depth);
    if root.mark == Mark::Unreadable {
        return Err(unreadable());
    }
    let truncated = cancel.is_cancelled();
    Ok(Walked { tree: Tree { root, folded_exts: ext_rows(w.exts), truncated }, files: w.files, bytes: w.bytes })
}

impl Walk<'_> {
    /// Reads the folder at `path` into `node`, which has its name and date.
    fn folder(&mut self, node: &mut Node, path: &str, depth: usize) {
        let Some(entries) = self.lister.list(path) else {
            // Windows' "Documents and Settings" is the everyday one: there, and
            // not ours to look into. Saying "0 items" would be a claim.
            node.mark = Mark::Unreadable;
            node.children = Some(Vec::new());
            return;
        };
        let watch = !self.exclusions.is_empty();
        let (mut children, mut files) = (Vec::new(), Vec::new());
        let (mut size, mut allocated) = (0, 0);
        for e in entries {
            let excluded = watch && self.exclusions.matches(&join(path, &e.name));
            if excluded || (e.is_link && e.is_dir) {
                // A junction leads somewhere that is counted where it really is.
                children.push(Node {
                    name: e.name.into(),
                    kind: if e.is_dir { Kind::Folder } else { Kind::File },
                    mark: if excluded { Mark::Excluded } else { Mark::Unreadable },
                    children: e.is_dir.then(Vec::new),
                    ..Node::default()
                });
                continue;
            }
            if e.is_dir {
                let mut child = Node { name: e.name.as_str().into(), modified: e.modified, ..Node::default() };
                if self.cancel.is_cancelled() {
                    // Kept and marked: a stopped scan that dropped these would
                    // report the rest as the whole drive.
                    child.mark = Mark::Unscanned;
                } else {
                    let inside = join(path, &e.name);
                    self.folders.push(e.name);
                    self.folder(&mut child, &inside, depth.saturating_sub(1));
                    self.folders.pop();
                    size += child.size;
                    allocated += child.allocated.unwrap_or(0);
                }
                children.push(child);
                continue;
            }
            self.files += 1;
            let again = e.id.is_some_and(|id| !self.seen.insert(id));
            let (bytes, on_disk) = if again { (0, 0) } else { (e.size, e.allocated) };
            size += bytes;
            allocated += on_disk;
            self.bytes += bytes;
            self.live.add(&self.folders, &e.name, bytes, on_disk);
            if self.files.is_multiple_of(4096) {
                self.tell();
            }
            if depth > 0 {
                files.push(Node {
                    name: e.name.into(),
                    kind: Kind::File,
                    size: bytes,
                    allocated: (on_disk > 0).then_some(on_disk),
                    modified: e.modified.filter(|_| !again),
                    mark: if again { Mark::HardLink } else { Mark::None },
                    ..Node::default()
                });
            }
        }
        node.size = size;
        node.allocated = Some(allocated);
        if depth > 0 {
            node.folded = fold_files(&mut files, self.keep, &mut self.exts);
            children.append(&mut files);
            sort_by_size(&mut children);
            children.shrink_to_fit();
            node.children = Some(children);
        }
        self.tell();
    }

    fn tell(&mut self) {
        if self.told.elapsed() < PROGRESS_EVERY {
            return;
        }
        self.told = Instant::now();
        let picture = (self.pictured.elapsed() >= PICTURE_EVERY && self.bytes > 0).then(|| {
            self.pictured = Instant::now();
            self.live.snapshot()
        });
        (self.progress)(Progress { files: self.files, bytes: self.bytes, picture });
    }
}

/// Listing one folder with everything the walk needs in one go.
pub(crate) mod list {
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_COMPRESSED, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_HIDDEN,
        FILE_ATTRIBUTE_OFFLINE, FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS, FILE_ATTRIBUTE_REPARSE_POINT,
        FILE_ATTRIBUTE_SPARSE_FILE, FILE_ATTRIBUTE_SYSTEM, FILE_FLAG_BACKUP_SEMANTICS, FILE_ID_BOTH_DIR_INFO,
        FILE_LIST_DIRECTORY, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, FileIdBothDirectoryInfo,
        GetCompressedFileSizeW, GetFileAttributesExW, GetFileExInfoStandard, GetFileInformationByHandleEx,
        GetVolumeInformationW, GetVolumePathNameW, OPEN_EXISTING, WIN32_FILE_ATTRIBUTE_DATA,
    };
    use windows::core::{HSTRING, PCWSTR};

    use crate::programs::walk::{TAG_MOUNT_POINT, TAG_SYMLINK, extended};

    pub struct Found {
        pub name: String,
        pub is_dir: bool,
        pub is_link: bool,
        /// Hidden, or Windows' own.
        pub hidden: bool,
        /// Reading it would download it.
        pub in_cloud: bool,
        pub size: u64,
        pub allocated: u64,
        /// The file's number on its volume, where that can be trusted.
        pub id: Option<u64>,
        pub modified: Option<i64>,
    }

    pub struct Lister {
        /// 64 KB, eight-byte aligned as the entries have to be.
        buffer: Vec<u64>,
        /// Only NTFS promises that two different files never share a number.
        ids: bool,
    }

    impl Lister {
        pub fn new(path: &str) -> Lister {
            Lister { buffer: vec![0; 8192], ids: file_system(path).as_deref() == Some("NTFS") }
        }

        /// `None` when the folder cannot be read.
        pub fn list(&mut self, path: &str) -> Option<Vec<Found>> {
            let wide = HSTRING::from(extended(Path::new(path)));
            // SAFETY: a terminated string; the handle is closed below.
            let handle = unsafe {
                CreateFileW(
                    &wide,
                    FILE_LIST_DIRECTORY.0,
                    FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                    None,
                    OPEN_EXISTING,
                    FILE_FLAG_BACKUP_SEMANTICS,
                    None,
                )
            }
            .ok()?;
            let mut entries = Vec::new();
            while self.next_batch(handle) {
                self.read_batch(path, &mut entries);
            }
            // SAFETY: opened above.
            unsafe {
                let _ = CloseHandle(handle);
            }
            Some(entries)
        }

        fn next_batch(&mut self, handle: HANDLE) -> bool {
            let bytes = (self.buffer.len() * 8) as u32;
            // SAFETY: the buffer and its length go together.
            unsafe {
                GetFileInformationByHandleEx(handle, FileIdBothDirectoryInfo, self.buffer.as_mut_ptr().cast(), bytes)
            }
            .is_ok()
        }

        fn read_batch(&self, folder: &str, out: &mut Vec<Found>) {
            let (base, len) = (self.buffer.as_ptr().cast::<u8>(), self.buffer.len() * 8);
            let mut at = 0;
            loop {
                // SAFETY: Windows filled the buffer with aligned entries, each at the
                // offset the one before gave.
                let info = unsafe { &*base.add(at).cast::<FILE_ID_BOTH_DIR_INFO>() };
                let start = at + std::mem::offset_of!(FILE_ID_BOTH_DIR_INFO, FileName);
                let units = info.FileNameLength as usize / 2;
                if start + units * 2 > len {
                    return;
                }
                // SAFETY: inside the buffer, as just checked, and two-byte aligned.
                let name = unsafe { std::slice::from_raw_parts(base.add(start).cast::<u16>(), units) };
                let name = String::from_utf16_lossy(name);
                if name != "." && name != ".." {
                    out.push(self.entry(folder, name, info));
                }
                if info.NextEntryOffset == 0 {
                    return;
                }
                at += info.NextEntryOffset as usize;
            }
        }

        fn entry(&self, folder: &str, name: String, info: &FILE_ID_BOTH_DIR_INFO) -> Found {
            let has = |flag: u32| info.FileAttributes & flag != 0;
            let is_dir = has(FILE_ATTRIBUTE_DIRECTORY.0);
            // For a reparse point Windows puts its tag in the EA size.
            let is_link = has(FILE_ATTRIBUTE_REPARSE_POINT.0) && matches!(info.EaSize, TAG_SYMLINK | TAG_MOUNT_POINT);
            let in_cloud = has(FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS.0 | FILE_ATTRIBUTE_OFFLINE.0);
            let mut size = info.EndOfFile.max(0).cast_unsigned();
            let mut allocated = info.AllocationSize.max(0).cast_unsigned();
            // The folder's listing keeps the size a file had when it was last
            // closed: nothing at all for one still being written for the first
            // time. The file itself knows.
            if size == 0 && !is_dir && !is_link && !in_cloud {
                let path = super::join(folder, &name);
                size = length(&path).unwrap_or(0);
                if size > 0 {
                    allocated = compressed_size(&path).unwrap_or(size).next_multiple_of(4096);
                }
            }
            if !is_dir && has(FILE_ATTRIBUTE_COMPRESSED.0 | FILE_ATTRIBUTE_SPARSE_FILE.0) {
                allocated = compressed_size(&super::join(folder, &name)).unwrap_or(allocated);
            }
            let modified = info.LastWriteTime / 10_000 - 11_644_473_600_000;
            Found {
                name,
                is_dir,
                is_link,
                hidden: has(FILE_ATTRIBUTE_HIDDEN.0 | FILE_ATTRIBUTE_SYSTEM.0),
                in_cloud,
                size,
                // Whole 512-byte blocks, as 3.x has it: a file inside its own
                // record takes none.
                allocated: allocated / 512 * 512,
                id: (self.ids && !is_dir && info.FileId != 0).then_some(info.FileId.cast_unsigned()),
                modified: (modified > 0).then_some(modified),
            }
        }
    }

    /// A file's length, by its own account.
    fn length(path: &str) -> Option<u64> {
        let wide = HSTRING::from(extended(Path::new(path)));
        let mut data = WIN32_FILE_ATTRIBUTE_DATA::default();
        // SAFETY: a terminated string and an out parameter of the type asked for.
        unsafe { GetFileAttributesExW(&wide, GetFileExInfoStandard, (&raw mut data).cast()) }.ok()?;
        Some((u64::from(data.nFileSizeHigh) << 32) | u64::from(data.nFileSizeLow))
    }

    fn compressed_size(path: &str) -> Option<u64> {
        use windows::Win32::Foundation::{GetLastError, NO_ERROR, SetLastError};
        let wide = HSTRING::from(extended(Path::new(path)));
        let mut high = 0u32;
        // SAFETY: a terminated string and a valid out parameter.
        let low = unsafe {
            SetLastError(NO_ERROR);
            GetCompressedFileSizeW(&wide, Some(&raw mut high))
        };
        // SAFETY: reads this thread's last error.
        if low == u32::MAX && unsafe { GetLastError() } != NO_ERROR {
            return None;
        }
        Some((u64::from(high) << 32) | u64::from(low))
    }

    /// `NTFS`, `exFAT`, ... of the volume a path is on.
    pub fn file_system(path: &str) -> Option<String> {
        let wide: Vec<u16> = std::ffi::OsStr::new(path).encode_wide().chain([0]).collect();
        let (mut root, mut name) = ([0u16; 261], [0u16; 32]);
        // SAFETY: terminated strings and buffers whose lengths go with them.
        unsafe {
            GetVolumePathNameW(PCWSTR(wide.as_ptr()), &mut root).ok()?;
            GetVolumeInformationW(PCWSTR(root.as_ptr()), None, None, None, None, Some(&mut name)).ok()?;
        }
        let end = name.iter().position(|c| *c == 0).unwrap_or(name.len());
        Some(String::from_utf16_lossy(&name[..end]))
    }
}

pub use list::file_system;
