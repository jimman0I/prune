//! The Organizer: sorts the files at the top of one folder into folders inside
//! it, by type, by month or by what the person corrected before. Nothing is
//! replaced or deleted, and every batch is written to a journal first, so it
//! can be put back in one.

use std::collections::{BTreeMap, BTreeSet};
use std::io;
use std::path::{Component, Path, PathBuf};
use std::time::UNIX_EPOCH;

use serde::{Deserialize, Serialize};

/// The most one run plans: a preview longer than this is not one anybody reads.
pub const MOST: usize = 200;
/// The batches the journal keeps.
const BATCHES: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum By {
    #[default]
    Type,
    Month,
}

/// What a file is, and so the folder it is offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Folder {
    Pictures,
    Screenshots,
    Videos,
    Music,
    Documents,
    Invoices,
    Archives,
    Installers,
}

impl Folder {
    pub const ALL: [Folder; 8] = [
        Folder::Pictures,
        Folder::Screenshots,
        Folder::Videos,
        Folder::Music,
        Folder::Documents,
        Folder::Invoices,
        Folder::Archives,
        Folder::Installers,
    ];
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub name: String,
    pub size: u64,
    /// Seconds since 1970.
    pub modified: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Move {
    pub name: String,
    /// One folder inside the sorted one.
    pub folder: String,
}

/// Why a folder is left alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NotAFolder,
    /// Windows, programs, app data, or a folder that holds them.
    System,
    /// Synced to the cloud: a move there is a move everywhere.
    Cloud,
    /// Picked as a cloud folder, and no service keeps it in step.
    NotCloud,
    /// A service sorting has not been tried on.
    Untried,
    /// Moving files would break a program project.
    Project,
}

/// The folders nothing is sorted in: these and all they hold, and those only
/// themselves. A folder that holds any of them is refused too.
#[derive(Debug, Clone, Default)]
pub struct Places {
    pub inside: Vec<PathBuf>,
    pub exactly: Vec<PathBuf>,
    /// What a cloud service keeps in step, beside the folders known by name.
    pub cloud: Vec<PathBuf>,
}

impl Places {
    /// This PC's.
    pub fn system() -> Places {
        let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
        let inside = ["ProgramFiles", "ProgramFiles(x86)", "ProgramData", "APPDATA", "LOCALAPPDATA"];
        let mut inside: Vec<PathBuf> = inside.iter().filter_map(|n| var(n)).collect();
        inside.extend(crate::system::windows_directory());
        // Windows and the services say where their folders are, whatever they
        // were called.
        let cloud = crate::cloud::places().into_iter().map(|p| p.path).collect();
        Places { inside, exactly: var("USERPROFILE").into_iter().collect(), cloud }
    }
}

/// Lower case, without the `\\?\` a resolved path starts with.
fn plain(path: &Path) -> String {
    let text = path.to_string_lossy().to_lowercase();
    text.strip_prefix(r"\\?\").unwrap_or(&text).trim_end_matches(['\\', '/']).to_owned()
}

fn resolved(path: &Path) -> String {
    plain(&std::fs::canonicalize(path).unwrap_or_else(|_| path.to_owned()))
}

fn within(path: &str, folder: &str) -> bool {
    path.strip_prefix(folder).is_some_and(|rest| rest.is_empty() || rest.starts_with(['\\', '/']))
}

pub fn refusal(root: &Path, places: &Places) -> Option<Refusal> {
    refused(root, places, false)
}

/// The same for a folder the person picked as a cloud folder: being in the
/// cloud is no reason, being the service's own hidden folder is.
pub fn refusal_picked(root: &Path, places: &Places) -> Option<Refusal> {
    refused(root, places, true)
}

fn refused(root: &Path, places: &Places, picked: bool) -> Option<Refusal> {
    if root.parent().is_none() {
        return Some(Refusal::System);
    }
    if !std::fs::symlink_metadata(root).is_ok_and(|m| m.is_dir()) {
        return Some(Refusal::NotAFolder);
    }
    let real = std::fs::canonicalize(root).unwrap_or_else(|_| root.to_owned());
    let text = plain(&real);
    let system = places.inside.iter().any(|p| {
        let p = resolved(p);
        within(&text, &p) || within(&p, &text)
    }) || places.exactly.iter().any(|p| {
        let p = resolved(p);
        p == text || within(&p, &text)
    });
    // A drive's root resolves to "c:".
    if system || text.len() <= 2 {
        return Some(Refusal::System);
    }
    let synced =
        |c: Component| matches!(c, Component::Normal(n) if crate::cloud::service_named(&n.to_string_lossy()).is_some());
    let known = places.cloud.iter().map(|p| resolved(p)).find(|p| within(&text, p));
    if known.is_some() || real.components().any(synced) {
        if !picked {
            return Some(Refusal::Cloud);
        }
        // A service keeps its cache and settings in folders that start with a dot.
        let inside = match &known {
            Some(root) => text[root.len()..].to_owned(),
            None => {
                let after = real.components().skip_while(|c| !synced(*c)).skip(1);
                after.map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("\\")
            }
        };
        if inside.split(['\\', '/']).any(|part| part.starts_with('.')) {
            return Some(Refusal::System);
        }
    }
    let marked = |name: &str| root.join(name).exists();
    // Up to the home folder and no further: a home kept in git does not make
    // Downloads a project.
    let home = |a: &Path| places.exactly.iter().any(|p| resolved(p) == plain(a));
    let in_git = real.ancestors().take_while(|a| !home(a)).any(|a| a.join(".git").exists());
    if in_git || marked("package.json") || marked("Cargo.toml") {
        return Some(Refusal::Project);
    }
    None
}

/// Half-downloaded files, shortcuts and Windows' own are not looked at.
pub(crate) fn left_out(name: &str) -> bool {
    let lower = name.to_lowercase();
    let ext = extension(&lower);
    ["crdownload", "part", "partial", "tmp", "download", "lnk", "url"].contains(&ext.as_str())
        || lower == "desktop.ini"
        || lower == "thumbs.db"
        || lower.starts_with("~$")
}

/// The files directly in `root`: not folders, links, hidden or system files,
/// nor files that are only in the cloud.
pub fn scan(root: &Path, places: &Places) -> Result<Vec<Found>, Refusal> {
    match refusal(root, places) {
        Some(why) => Err(why),
        None => files_in(root, false),
    }
}

/// The same for a picked cloud folder, where a file that is only in the cloud
/// counts too: moving it downloads nothing.
pub fn scan_picked(root: &Path, places: &Places) -> Result<Vec<Found>, Refusal> {
    match refusal_picked(root, places) {
        Some(why) => Err(why),
        None => files_in(root, true),
    }
}

fn files_in(root: &Path, cloud: bool) -> Result<Vec<Found>, Refusal> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(root).map_err(|_| Refusal::NotAFolder)?.flatten() {
        let (Ok(name), Ok(meta)) = (entry.file_name().into_string(), entry.metadata()) else { continue };
        let kept = if cloud { left_alone(&meta) } else { kept_by_windows(&meta) };
        if !meta.is_file() || left_out(&name) || kept {
            continue;
        }
        let modified = meta.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok());
        out.push(Found { name, size: meta.len(), modified: modified.map_or(0, |d| d.as_secs()) });
    }
    out.sort_by_key(|f| f.name.to_lowercase());
    Ok(out)
}

/// The folders directly in `root` that files can go into: not links, hidden or
/// system ones.
pub fn folders(root: &Path, places: &Places) -> Result<Vec<String>, Refusal> {
    match refusal(root, places) {
        Some(why) => Err(why),
        None => folders_in(root, false),
    }
}

pub fn folders_picked(root: &Path, places: &Places) -> Result<Vec<String>, Refusal> {
    match refusal_picked(root, places) {
        Some(why) => Err(why),
        None => folders_in(root, true),
    }
}

fn folders_in(root: &Path, cloud: bool) -> Result<Vec<String>, Refusal> {
    let entries = std::fs::read_dir(root).map_err(|_| Refusal::NotAFolder)?.flatten();
    let mut out: Vec<String> = entries
        .filter(|e| e.metadata().is_ok_and(|m| m.is_dir() && !if cloud { left_alone(&m) } else { kept_by_windows(&m) }))
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| !name.starts_with('.'))
        .collect();
    out.sort_by_key(|n| n.to_lowercase());
    Ok(out)
}

#[cfg(windows)]
fn kept_by_windows(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    // Hidden, system, a link, offline, or fetched only when opened.
    const KEPT: u32 = 0x2 | 0x4 | 0x400 | 0x1000 | 0x0040_0000;
    meta.file_attributes() & KEPT != 0
}

#[cfg(not(windows))]
fn kept_by_windows(_: &std::fs::Metadata) -> bool {
    false
}

/// A junction or link, or hidden, or Windows' own. A file or folder that is
/// only in the cloud is none of these.
#[cfg(windows)]
fn left_alone(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_type().is_symlink() || meta.file_attributes() & (0x2 | 0x4) != 0
}

#[cfg(not(windows))]
fn left_alone(meta: &std::fs::Metadata) -> bool {
    meta.file_type().is_symlink()
}

pub fn extension(name: &str) -> String {
    Path::new(name).extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

/// What the type says, then what the name adds to it. `None` for a type this
/// does not know.
pub fn kind(name: &str) -> Option<Folder> {
    let lower = name.to_lowercase();
    let found = match extension(&lower).as_str() {
        "jpg" | "jpeg" | "png" | "gif" | "webp" | "bmp" | "tif" | "tiff" | "heic" | "avif" | "svg" | "raw" | "cr2"
        | "nef" => Folder::Pictures,
        "mp4" | "mkv" | "mov" | "avi" | "wmv" | "webm" | "m4v" | "flv" => Folder::Videos,
        "mp3" | "flac" | "wav" | "m4a" | "aac" | "ogg" | "opus" | "wma" => Folder::Music,
        "pdf" | "doc" | "docx" | "odt" | "rtf" | "txt" | "md" | "xls" | "xlsx" | "ods" | "csv" | "ppt" | "pptx"
        | "odp" | "epub" => Folder::Documents,
        "zip" | "rar" | "7z" | "tar" | "gz" | "bz2" | "xz" | "iso" => Folder::Archives,
        "exe" | "msi" | "msix" | "appx" | "msixbundle" | "appxbundle" => Folder::Installers,
        _ => return None,
    };
    let says = |words: &[&str]| words.iter().any(|w| lower.contains(w));
    Some(match found {
        Folder::Pictures if says(&["screenshot", "screen shot"]) => Folder::Screenshots,
        Folder::Documents if says(&["invoice", "receipt", "facture", "rechnung", "factura", "τιμολόγ", "τιμολογ"]) => {
            Folder::Invoices
        }
        other => other,
    })
}

/// `yyyy-mm`, in UTC.
pub(crate) fn month(seconds: u64) -> String {
    // Civil-from-days (Howard Hinnant).
    let z = (seconds / 86_400) as i64 + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}")
}

/// What a correction is remembered for: what the name says when it says
/// something, else the type.
pub fn learn_key(name: &str) -> String {
    match kind(name) {
        Some(Folder::Screenshots) => "screenshots".into(),
        Some(Folder::Invoices) => "invoices".into(),
        _ => extension(name),
    }
}

/// Where each file of a known type would go. `learned` is by `learn_key`.
pub fn plan(
    files: &[Found],
    by: By,
    names: &dyn Fn(Folder) -> String,
    learned: &BTreeMap<String, String>,
) -> Vec<Move> {
    // A program beside its libraries stops working when moved.
    let libraries = files.iter().any(|f| extension(&f.name) == "dll");
    files
        .iter()
        .filter_map(|f| {
            let kind = kind(&f.name)?;
            let ext = extension(&f.name);
            if libraries && ext == "exe" {
                return None;
            }
            let folder = match by {
                By::Month => month(f.modified),
                By::Type => learned.get(&learn_key(&f.name)).cloned().unwrap_or_else(|| names(kind)),
            };
            Some(Move { name: f.name.clone(), folder })
        })
        .take(MOST)
        .collect()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
struct Batch {
    root: PathBuf,
    /// The folders this batch made.
    made: Vec<String>,
    /// The name it had, and where it went inside `root`.
    moves: Vec<(String, String, String)>,
    /// The folders sorted in one run share it, and go back together; 0 is one
    /// folder by itself.
    #[serde(default)]
    group: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Journal {
    batches: Vec<Batch>,
}

fn read_journal(at: &Path) -> Journal {
    std::fs::read(at).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn write_journal(at: &Path, journal: &Journal) -> Result<(), String> {
    let text = serde_json::to_vec_pretty(journal).map_err(|e| e.to_string())?;
    if let Some(dir) = at.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    let draft = at.with_extension("tmp");
    std::fs::write(&draft, text).and_then(|()| std::fs::rename(&draft, at)).map_err(|e| e.to_string())
}

/// What a batch or an undo came to.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Done {
    pub moved: usize,
    /// The names that stayed where they were.
    pub failed: Vec<String>,
}

/// One name, never a path: nothing moves from or to outside the folder.
fn one_name(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    matches!((parts.next(), parts.next()), (Some(Component::Normal(n)), None) if n == name)
}

/// `name`, or "name (2).ext" and so on, that nothing in `taken` or `dir` has.
fn free_name(dir: &Path, name: &str, taken: &mut BTreeSet<String>) -> String {
    let path = Path::new(name);
    let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let ext = path.extension().map(|e| format!(".{}", e.to_string_lossy())).unwrap_or_default();
    let mut tried = name.to_owned();
    let mut n = 1;
    loop {
        let at = dir.join(&tried);
        if std::fs::symlink_metadata(&at).is_err() && taken.insert(plain(&at)) {
            return tried;
        }
        n += 1;
        tried = format!("{stem} ({n}){ext}");
    }
}

/// Moves without ever replacing what is at `to`.
#[cfg(windows)]
fn move_file(from: &Path, to: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Storage::FileSystem::{MOVE_FILE_FLAGS, MoveFileExW};
    use windows::core::PCWSTR;

    let wide = |p: &Path| p.as_os_str().encode_wide().chain([0]).collect::<Vec<u16>>();
    let (from, to) = (wide(from), wide(to));
    // SAFETY: both strings end in NUL and live through the call.
    unsafe { MoveFileExW(PCWSTR(from.as_ptr()), PCWSTR(to.as_ptr()), MOVE_FILE_FLAGS(0)) }.map_err(io::Error::other)
}

#[cfg(not(windows))]
fn move_file(from: &Path, to: &Path) -> io::Result<()> {
    if to.exists() {
        return Err(io::ErrorKind::AlreadyExists.into());
    }
    std::fs::rename(from, to)
}

pub fn can_undo(journal: &Path) -> bool {
    !read_journal(journal).batches.is_empty()
}

/// Moves each file into its folder. The journal is written before the first
/// move, so an interrupted batch can still be put back.
pub fn apply(root: &Path, moves: &[Move], journal: &Path) -> Result<Done, String> {
    apply_in(root, moves, journal, 0)
}

/// The same for several folders at once: one Undo puts all of them back.
pub fn apply_many(folders: &[(PathBuf, Vec<Move>)], journal: &Path) -> Result<Done, String> {
    let group = 1 + read_journal(journal).batches.iter().map(|b| b.group).max().unwrap_or(0);
    let mut all = Done::default();
    for (root, moves) in folders {
        let done = apply_in(root, moves, journal, group)?;
        all.moved += done.moved;
        all.failed.extend(done.failed);
    }
    Ok(all)
}

/// The oldest runs go first, each one whole.
fn trim(batches: &mut Vec<Batch>) {
    while batches.len() > BATCHES {
        let group = batches[0].group;
        if group == 0 || batches.iter().all(|b| b.group == group) {
            batches.remove(0);
        } else {
            batches.retain(|b| b.group != group);
        }
    }
}

fn apply_in(root: &Path, moves: &[Move], journal: &Path, group: u64) -> Result<Done, String> {
    let mut done = Done::default();
    let mut batch = Batch { root: root.to_owned(), group, ..Batch::default() };
    let mut taken = BTreeSet::new();
    for m in moves {
        let dir = root.join(&m.folder);
        // A folder that is a link would take the file somewhere else.
        let usable = match std::fs::symlink_metadata(&dir) {
            // Cloud folders are a kind of link to Windows, and are moved into.
            Ok(meta) => meta.is_dir() && !left_alone(&meta),
            Err(_) => true,
        };
        let source = std::fs::symlink_metadata(root.join(&m.name));
        if !one_name(&m.name) || !one_name(&m.folder) || !usable || !source.is_ok_and(|s| s.is_file()) {
            done.failed.push(m.name.clone());
            continue;
        }
        if !dir.exists() && !batch.made.contains(&m.folder) {
            batch.made.push(m.folder.clone());
        }
        let to = free_name(&dir, &m.name, &mut taken);
        batch.moves.push((m.name.clone(), m.folder.clone(), to));
    }
    if batch.moves.is_empty() {
        return Ok(done);
    }
    let mut all = read_journal(journal);
    all.batches.push(batch.clone());
    trim(&mut all.batches);
    write_journal(journal, &all)?;

    let mut moved = Vec::new();
    for (name, folder, to) in &batch.moves {
        let dir = root.join(folder);
        let went = std::fs::create_dir_all(&dir).and_then(|()| move_file(&root.join(name), &dir.join(to)));
        match went {
            Ok(()) => moved.push((name.clone(), folder.clone(), to.clone())),
            Err(_) => done.failed.push(name.clone()),
        }
    }
    done.moved = moved.len();
    all.batches.pop();
    if !moved.is_empty() {
        all.batches.push(Batch { moves: moved, ..batch });
    } else {
        remove_empty(root, &batch.made);
    }
    write_journal(journal, &all)?;
    Ok(done)
}

fn remove_empty(root: &Path, folders: &[String]) {
    for folder in folders.iter().filter(|f| one_name(f)) {
        // Fails, rightly, when anything is in it.
        let _ = std::fs::remove_dir(root.join(folder));
    }
}

/// Puts the last run back: one folder, or all that were sorted with it. What
/// cannot go back stays in the journal.
pub fn undo_last(journal: &Path) -> Result<Done, String> {
    let mut all = read_journal(journal);
    let Some(group) = all.batches.last().map(|b| b.group) else { return Ok(Done::default()) };
    let mut done = Done::default();
    let mut kept = Vec::new();
    while let Some(mut batch) = all.batches.pop_if(|b| b.group == group) {
        put_back(&mut batch, &mut done);
        if !batch.moves.is_empty() {
            kept.push(batch);
        }
        if group == 0 {
            break;
        }
    }
    all.batches.extend(kept.into_iter().rev());
    write_journal(journal, &all)?;
    Ok(done)
}

/// Leaves in `batch` what could not go back.
fn put_back(batch: &mut Batch, done: &mut Done) {
    let mut left = Vec::new();
    for (name, folder, to) in batch.moves.iter().rev() {
        let safe = one_name(name) && one_name(folder) && one_name(to);
        let (from, back) = (batch.root.join(folder).join(to), batch.root.join(name));
        // Never moved: the batch was interrupted before it.
        if safe && !from.exists() && back.is_file() {
            continue;
        }
        if safe && move_file(&from, &back).is_ok() {
            done.moved += 1;
        } else {
            done.failed.push(name.clone());
            left.push((name.clone(), folder.clone(), to.clone()));
        }
    }
    remove_empty(&batch.root, &batch.made);
    batch.moves = left;
}
