//! Check my folders: the six folders a person fills by hand, looked at all at
//! once. It only reads. The counting, the old installers and which files to
//! compare are rules, not a model's guess, and what the Organizer refuses it
//! refuses here too.

use std::collections::{BTreeMap, HashSet};
use std::path::{Path, PathBuf};

use crate::clean::cancel::Cancel;
use crate::cloud::{self, Place, Service};
use crate::disk::duplicates::Copy as Candidate;
use crate::disk::exclude::Exclusions;
use crate::disk::paths::join;
use crate::disk::walk::list::Lister;
use crate::organizer::{self, By, Folder, Found, Move, Places, Refusal};

/// The most files looked at in one go.
pub const MAX_FILES: usize = 200_000;
/// An installer is old this long after it was last changed.
const OLD: u64 = 30 * 86_400;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Desktop,
    Downloads,
    Documents,
    Pictures,
    Videos,
    Music,
    /// A cloud folder the person picked.
    Picked,
}

impl Which {
    pub const ALL: [Which; 6] =
        [Which::Desktop, Which::Downloads, Which::Documents, Which::Pictures, Which::Videos, Which::Music];

    /// The kind that is already where it belongs here.
    pub fn own(self) -> Option<Folder> {
        match self {
            Which::Pictures => Some(Folder::Pictures),
            Which::Videos => Some(Folder::Videos),
            Which::Music => Some(Folder::Music),
            Which::Documents => Some(Folder::Documents),
            Which::Desktop | Which::Downloads | Which::Picked => None,
        }
    }
}

/// Where Windows says the six folders are, wherever they were moved to.
#[cfg(windows)]
pub fn user_folders() -> Vec<(Which, PathBuf)> {
    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{
        FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Music, FOLDERID_Pictures, FOLDERID_Videos,
        KF_FLAG_DEFAULT, SHGetKnownFolderPath,
    };

    let id = |which: Which| match which {
        Which::Desktop => FOLDERID_Desktop,
        Which::Downloads => FOLDERID_Downloads,
        Which::Documents => FOLDERID_Documents,
        Which::Pictures => FOLDERID_Pictures,
        Which::Videos => FOLDERID_Videos,
        // Never asked for: it is not one of the six.
        Which::Music | Which::Picked => FOLDERID_Music,
    };
    let path = |which: Which| {
        // SAFETY: the string is ours to free, and is not read after.
        unsafe {
            let raw = SHGetKnownFolderPath(&id(which), KF_FLAG_DEFAULT, None).ok()?;
            let text = raw.to_string();
            CoTaskMemFree(Some(raw.0.cast()));
            text.ok().map(PathBuf::from)
        }
    };
    Which::ALL.into_iter().filter_map(|w| path(w).map(|p| (w, p))).collect()
}

#[cfg(not(windows))]
pub fn user_folders() -> Vec<(Which, PathBuf)> {
    Vec::new()
}

/// One of the folders, as it was found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Looked {
    pub which: Which,
    pub root: PathBuf,
    pub refused: Option<Refusal>,
    /// The files directly in it.
    pub loose: Vec<Found>,
    /// All of its files, however far in.
    pub total: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Installers {
    pub count: usize,
    pub bytes: u64,
    /// The folder with the most of them.
    pub at: Option<PathBuf>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Report {
    pub folders: Vec<Looked>,
    /// How many files of each kind, the most first; `None` is any other.
    pub kinds: Vec<(Option<Folder>, usize)>,
    pub installers: Installers,
    /// The files to compare for duplicates.
    pub compare: Vec<Candidate>,
    /// Left out of that: reading one would download it.
    pub cloud_only: usize,
    /// Stopped, or more files than are looked at in one go.
    pub truncated: bool,
}

pub fn look(
    folders: &[(Which, PathBuf)],
    places: &Places,
    exclusions: &Exclusions,
    now: u64,
    max_files: usize,
    cancel: &Cancel,
) -> Report {
    let mut walk = Walk {
        exclusions,
        cancel,
        now,
        max_files,
        files: 0,
        kinds: BTreeMap::new(),
        seen: HashSet::new(),
        report: Report::default(),
    };
    let mut most = 0;
    for (which, root) in folders {
        let refused = organizer::refusal(root, places);
        let mut one = Looked { which: *which, root: root.clone(), refused, loose: Vec::new(), total: 0 };
        // One in the cloud is counted: reading names downloads nothing.
        if matches!(refused, None | Some(Refusal::Cloud)) {
            let before = walk.report.installers.count;
            walk.folder(&mut one);
            let here = walk.report.installers.count - before;
            if here > most {
                most = here;
                walk.report.installers.at = Some(root.clone());
            }
        }
        // What can be moved is what the Organizer itself would see.
        if refused.is_none() {
            one.loose = organizer::scan(root, places).unwrap_or_default();
            one.loose.retain(|f| !exclusions.matches(&join(&root.to_string_lossy(), &f.name)));
        }
        walk.report.folders.push(one);
    }
    let mut report = walk.report;
    report.kinds = walk.kinds.into_iter().collect();
    report.kinds.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    report.truncated |= cancel.is_cancelled();
    report
}

/// A cloud folder the person picked: its loose files by name, type and date.
/// Only a service in `open` is looked into. A file that is only in the cloud
/// is never opened; the ones on this PC can be compared for duplicates.
#[allow(clippy::too_many_arguments)]
pub fn look_picked(
    root: &Path,
    places: &Places,
    known: &[Place],
    open: &[Service],
    exclusions: &Exclusions,
    now: u64,
    max_files: usize,
    cancel: &Cancel,
) -> (Report, Option<Service>) {
    let service = cloud::service_of(root, known);
    let refused = match service {
        None => Some(Refusal::NotCloud),
        Some(s) if !open.contains(&s) => Some(Refusal::Untried),
        Some(_) => organizer::refusal_picked(root, places),
    };
    let mut walk = Walk {
        exclusions,
        cancel,
        now,
        max_files,
        files: 0,
        kinds: BTreeMap::new(),
        seen: HashSet::new(),
        report: Report::default(),
    };
    let mut one = Looked { which: Which::Picked, root: root.to_owned(), refused, loose: Vec::new(), total: 0 };
    if refused.is_none() {
        walk.folder(&mut one);
        if walk.report.installers.count > 0 {
            walk.report.installers.at = Some(root.to_owned());
        }
        one.loose = organizer::scan_picked(root, places).unwrap_or_default();
        one.loose.retain(|f| !exclusions.matches(&join(&root.to_string_lossy(), &f.name)));
    }
    let mut report = walk.report;
    report.folders.push(one);
    report.kinds = walk.kinds.into_iter().collect();
    report.kinds.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    report.truncated |= cancel.is_cancelled();
    (report, service)
}

/// Where each loose file of one folder would go: nothing in a folder that is
/// left alone, and a folder's own kind stays loose in it.
pub fn planned(looked: &Looked, names: &dyn Fn(Folder) -> String, learned: &BTreeMap<String, String>) -> Vec<Move> {
    if looked.refused.is_some() {
        return Vec::new();
    }
    let own = looked.which.own();
    let files: Vec<Found> = looked.loose.clone();
    let mut moves = organizer::plan(&files, By::Type, names, learned);
    // What was corrected before is meant, whatever the folder is.
    moves.retain(|m| {
        own.is_none() || organizer::kind(&m.name) != own || learned.contains_key(&organizer::learn_key(&m.name))
    });
    moves
}

/// The lister counts in milliseconds.
fn seconds(modified: Option<i64>) -> u64 {
    modified.map_or(0, |m| m.max(0).cast_unsigned() / 1000)
}

struct Walk<'a> {
    exclusions: &'a Exclusions,
    cancel: &'a Cancel,
    now: u64,
    max_files: usize,
    files: usize,
    kinds: BTreeMap<Option<Folder>, usize>,
    /// Files with more than one name are one file.
    seen: HashSet<u64>,
    report: Report,
}

impl Walk<'_> {
    fn folder(&mut self, one: &mut Looked) {
        let root = one.root.to_string_lossy().into_owned();
        let mut lister = Lister::new(&root);
        let mut stack = vec![(root, true)];
        while let Some((dir, top)) = stack.pop() {
            let entries = lister.list(&dir).unwrap_or_default();
            let has = |name: &str| entries.iter().any(|e| e.name.eq_ignore_ascii_case(name));
            // A program project is left as it is, and so is a program.
            let project = has(".git") || has("package.json") || has("Cargo.toml");
            let program = entries.iter().any(|e| !e.is_dir && organizer::extension(&e.name) == "dll");
            if !top && (project || program) {
                continue;
            }
            for e in entries {
                if self.cancel.is_cancelled() {
                    return;
                }
                let path = join(&dir, &e.name);
                if e.is_link || e.hidden || (!self.exclusions.is_empty() && self.exclusions.matches(&path)) {
                    continue;
                }
                if e.is_dir {
                    if !e.name.starts_with('.') {
                        stack.push((path, false));
                    }
                    continue;
                }
                if organizer::left_out(&e.name) || e.id.is_some_and(|id| !self.seen.insert(id)) {
                    continue;
                }
                if self.files >= self.max_files {
                    self.report.truncated = true;
                    return;
                }
                self.files += 1;
                one.total += 1;
                if top && one.refused.is_some() {
                    let modified = seconds(e.modified);
                    one.loose.push(Found { name: e.name.clone(), size: e.size, modified });
                }
                let kind = organizer::kind(&e.name);
                *self.kinds.entry(kind).or_default() += 1;
                let beside_libraries = program && organizer::extension(&e.name) == "exe";
                let old = e.modified.is_some() && seconds(e.modified) + OLD < self.now;
                if kind == Some(Folder::Installers) && old && !beside_libraries {
                    self.report.installers.count += 1;
                    self.report.installers.bytes += e.size;
                }
                if e.in_cloud {
                    self.report.cloud_only += 1;
                } else {
                    self.report.compare.push(Candidate { path, size: e.size, modified: e.modified });
                }
            }
        }
    }
}
