//! What the Disk Map shows and what a press on it means (3.x `DiskMap.jsx`,
//! `useLastDiskScan.js`). Decides only: reading and moving things is
//! [`super::effects`]'s.
//!
//! A drive's root never scans by itself. It opens on the drive's last scan when
//! one is remembered, else it asks how to scan. A folder no scan covers is walked
//! at once.
use crate::density;
use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use iced::Point;
use prune_core::clean::cancel::Cancel;
use prune_core::clean::path_guard::PathGuard;
use prune_core::disk::colors::TypeColors;
use prune_core::disk::compare::{Caveat, Growth};
use prune_core::disk::edit::{Taken, put_back, take_out};
use prune_core::disk::memory::Memory;
use prune_core::disk::ntfs::volume::Stats;
use prune_core::disk::paths::{MoveError, drive_letter_of, drive_root_letter, folder_at, join, parent, root_of_drive};
use prune_core::disk::saved::{Meta, Source};
use prune_core::disk::search::Filter;
use prune_core::disk::view::{
    Breakdown, Column, FileRow, MAX_FILES, Row, Sort, What, breakdown, cells, largest_files, remainder, rows,
    sort_files, sort_rows,
};
use prune_core::disk::{Counts, Mark, Node, Tree};
use prune_core::i18n::{Catalog, FluentValue, grouped_count};
use prune_core::programs::icons::IconImage;
use prune_core::relaunch::RestartOutcome;
use prune_core::settings::{Settings, SizeUnits};
use serde_json::Value;

use super::menu::{Action, Menu};
use super::ticks::{Tick, Ticks};
use crate::admin_restart::AdminRestart;
use crate::applications::RowMove;
use crate::applications::widgets::IconHandle;
use crate::toast::Tone;

/// Fewer entries than this are added up at once; more, off the UI thread.
const COUNT_AT_ONCE: u64 = 60_000;
/// Typing pauses this long before every file under a folder is looked at again.
pub const SETTLE_MS: u64 = 250;
/// How many file types the panel lists.
pub const TYPE_ROWS: usize = 14;

/// A drive in the picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DriveInfo {
    pub letter: char,
    pub label: String,
    pub total: u64,
    pub free: u64,
    pub removable: bool,
    pub system: bool,
    /// Only an NTFS drive has the file index the fast scan reads.
    pub ntfs: bool,
}

impl DriveInfo {
    pub fn used(&self) -> u64 {
        self.total.saturating_sub(self.free)
    }
}

/// One scan, of a drive or of a folder.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    /// What was scanned: `C:\`, `C:\Games`.
    pub root: String,
    pub tree: Arc<Tree>,
    pub source: Source,
    /// Of a fast scan made now.
    pub stats: Option<Stats>,
    /// Files and bytes a folder walk read.
    pub read: Option<(u64, u64)>,
    /// The person stopped it.
    pub stopped: bool,
    /// Read from the disk rather than scanned now.
    pub saved: Option<Meta>,
}

/// A folder walk under way.
#[derive(Debug, Clone)]
pub struct Walk {
    pub number: u64,
    pub path: String,
    pub files: u64,
    pub bytes: u64,
    pub started_ms: u64,
    pub left_ms: Option<u64>,
    pub picture: Option<Arc<Tree>>,
    pub stopping: bool,
    cancel: Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FastRun {
    pub number: u64,
    pub letters: Vec<char>,
    pub started_ms: u64,
    /// How long the last one took.
    pub expected_ms: Option<u64>,
}

/// A drive's last remembered scan.
#[derive(Debug, Clone, PartialEq)]
enum Last {
    Looking,
    None,
    Found(Box<Picture>),
}

/// What changed between a drive's two remembered scans.
#[derive(Debug, Clone, PartialEq)]
pub struct GrowthView {
    pub older: Meta,
    pub newer: Meta,
    pub delta: i64,
    pub rows: Vec<Growth>,
    pub caveats: Vec<Caveat>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    #[default]
    Tree,
    Files,
}

/// What takes a look at every file under the folder.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Figures {
    pub breakdown: Breakdown,
    pub files: Vec<FileRow>,
}

impl Figures {
    pub fn of(tree: &Tree, root: &str, path: &str, filter: &Filter) -> Figures {
        let Some(node) = folder_at(tree, root, path) else { return Figures::default() };
        let whole = std::ptr::eq(node, &tree.root).then_some(tree.folded_exts.as_slice());
        Figures { breakdown: breakdown(node, whole), files: largest_files(node, path, filter, MAX_FILES) }
    }
}

/// One thing on the map that something can be done with.
#[derive(Debug, Clone, PartialEq)]
pub struct Subject {
    pub path: String,
    pub name: String,
    pub is_folder: bool,
    pub size: u64,
    pub allocated: Option<u64>,
    pub modified: Option<i64>,
    pub counts: Option<Counts>,
    pub scanned: bool,
}

/// What a folder walk has read: so far, or in all.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Step {
    pub files: u64,
    pub bytes: u64,
    pub picture: Option<Arc<Tree>>,
}

/// One drive of a fast scan, or why it could not be read.
pub type DriveScan = (char, Result<(Arc<Tree>, Stats), String>);

#[derive(Debug, Clone, PartialEq)]
pub enum FastAnswer {
    /// The Windows prompt was declined.
    Declined,
    Failed(String),
    Drives(Vec<DriveScan>),
}

#[derive(Debug, Clone)]
pub enum Msg {
    Drives(Arc<Vec<DriveInfo>>),
    Remembered(Arc<Memory>),
    /// A drive's last remembered scan, if it has one.
    Last(char, Option<Arc<(Meta, Tree)>>),
    Grown(char, Option<Arc<GrowthView>>),
    Go(String),
    Up,
    Drive(char),
    /// Tick or clear another drive for the next fast scan.
    Also(char),
    Fast,
    FastDone(u64, Arc<FastAnswer>),
    /// Every second of a fast scan, for the time so far.
    Second(u64),
    /// Walk the folders of this drive.
    Crawl,
    Walking(u64, Step),
    Walked(u64, Result<Step, String>),
    /// A folder was put on the list scans skip; whether that could be saved.
    Excluded(String, bool),
    StopWalk,
    ScanAgain,
    Show(View),
    Search(String),
    /// The search has been still for a moment.
    Settled(u64),
    Figures(u64, Arc<Figures>),
    Icons(Arc<HashMap<String, IconImage>>),
    SortBy(Column),
    SortFiles(Column),
    /// The pointer or the arrow keys are on this path, or on nothing.
    Select(Option<String>),
    Move(RowMove),
    /// Open what is selected.
    Enter,
    /// The table was scrolled: how far.
    Scrolled(f32),
    /// The pointer left this path.
    Leave(String),
    /// The "…" of a path.
    Menu(String),
    /// The right button went down somewhere on the page.
    RightPressed(Point),
    MenuKey(RowMove),
    MenuEnter,
    CloseMenu,
    /// A press on the menu's own edge.
    Nothing,
    Choose(Action),
    /// A row's box.
    Tick(String),
    ClearTicks,
    /// The bar's own button: everything ticked, to look at.
    ReviewTicks,
    /// Taken off the list being reviewed.
    Untick(String),
    /// Said yes to moving them all.
    MoveTicked,
    MovedMany(Arc<Vec<Moved>>),
    /// Said yes to moving it.
    MoveIt(Box<Subject>),
    Moved(Box<Subject>, Result<String, MoveError>),
    /// An Undo brought these Quarantine batches back.
    Restored(Vec<String>),
    /// A scan was saved to be compared later, or could not be.
    AutoSaved(char, bool),
    FoldGrowth,
    OpenSaved,
    ShowSaved(Arc<(Meta, Tree)>),
    CloseSaved,
    ExportCsv,
    ExportPng,
    /// The file's name, nothing when it was cancelled, or why not.
    Exported(Result<Option<String>, String>),
    RestartAdmin,
    Restarted(RestartOutcome),
}

/// One of several that were to be moved, and how that went.
pub type Moved = (Subject, Result<String, MoveError>);

#[derive(Debug, Clone)]
pub enum Effect {
    /// What is ticked, biggest first, and why any of it could not be moved.
    ReviewTicks(Vec<Subject>, Vec<Option<String>>),
    MoveMany(Vec<Subject>),
    /// The folders scans skip, now with `path` among them.
    Exclude {
        folders: Vec<String>,
        path: String,
    },
    LoadDrives,
    LoadMemory,
    LoadLast(char),
    LoadGrowth(char),
    StartWalk {
        number: u64,
        path: String,
        cancel: Cancel,
    },
    StartFast {
        number: u64,
        letters: Vec<char>,
    },
    SecondLater(u64),
    SettleLater(u64),
    CountFiles {
        number: u64,
        tree: Arc<Tree>,
        root: String,
        path: String,
        search: String,
    },
    LoadIcons(Vec<String>),
    SaveAuto {
        letter: char,
        tree: Arc<Tree>,
        source: Source,
        capacity: Option<u64>,
        label: String,
    },
    Remember(Memory),
    /// Save one setting.
    Set(&'static str, Value),
    Reveal(Subject),
    Copy(String),
    Properties(Box<Subject>),
    AskToMove(Box<Subject>),
    MoveIt(Box<Subject>),
    OpenSavedScans(Option<Current>),
    ExportCsv {
        name: String,
        text: String,
    },
    ExportPng {
        name: String,
    },
    /// Scroll the table's own rows to here.
    ScrollTable(f32),
    /// Bring what stands this far down in the list of the page into sight.
    IntoView {
        top: f32,
        height: f32,
    },
    Say(Said),
    RestartAdmin,
    Quit,
}

/// The scan the saved-scans dialog can keep.
#[derive(Debug, Clone, PartialEq)]
pub struct Current {
    pub letter: char,
    pub tree: Arc<Tree>,
    pub source: Source,
}

/// A toast.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Said {
    pub tone: Tone,
    pub words: String,
    pub detail: Option<String>,
    /// Quarantine batches its Undo brings back.
    pub undo: Vec<String>,
}

/// What `update` needs to know about the rest of the app.
#[derive(Clone, Copy)]
pub struct Env<'a> {
    pub settings: &'a Settings,
    pub catalog: Catalog,
    pub units: SizeUnits,
    pub now_ms: u64,
}

impl Env<'_> {
    fn remember(&self) -> bool {
        self.settings.rest.get("rememberDiskMapScans") != Some(&Value::Bool(false))
    }
    fn free_space(&self) -> bool {
        self.settings.rest.get("showFreeSpaceOnMap") == Some(&Value::Bool(true))
    }
    fn ta(&self, key: &str, a: &str) -> String {
        self.catalog.t(key, &[("a", FluentValue::from(a))])
    }
    fn say(&self, tone: Tone, words: String) -> Effect {
        Effect::Say(Said { tone, words, ..Said::default() })
    }
}

/// What is on the page now.
#[derive(Clone, Copy)]
pub struct Shown<'a> {
    pub tree: &'a Arc<Tree>,
    pub root: &'a str,
    pub node: &'a Node,
    /// `None` while a walk is still filling it in.
    pub picture: Option<&'a Picture>,
}

pub struct DiskMap {
    pub path: String,
    /// The most the list's rows take, as Edit layout has it.
    rows_height: f32,
    /// `None` until the drives have been read.
    pub drives: Option<Vec<DriveInfo>>,
    /// A fast scan per drive.
    fast: HashMap<char, Picture>,
    /// Folder walks, by what was walked.
    walks: HashMap<String, Picture>,
    /// Drives the person asked to walk.
    crawled: BTreeSet<char>,
    /// The saved scan being looked at.
    saved: Option<(char, Picture)>,
    last: HashMap<char, Last>,
    pub growth: HashMap<char, Arc<GrowthView>>,
    /// Drives scanned since Prune opened, so what grew is worth telling.
    just_saved: BTreeSet<char>,
    /// Drives whose new scan is not compared with the one before yet, and how
    /// many of their scans are still being saved.
    comparing: HashMap<char, u32>,
    pub walk: Option<Walk>,
    /// Why the walk of a folder failed.
    pub failed: Option<(String, String)>,
    pub scanning: Option<FastRun>,
    pub note: Option<String>,
    pub also: BTreeSet<char>,
    pub memory: Memory,
    pub restart: AdminRestart,

    pub view: View,
    pub search: String,
    pub filter: Filter,
    pub invalid: bool,
    pub sort: Sort,
    pub file_sort: Sort,
    /// What the folder holds, in the table's order.
    pub rows: Vec<Row>,
    /// The same as the map draws it: largest first, the smallest as one.
    pub cells: Vec<Row>,
    pub figures: Arc<Figures>,
    pub colors: TypeColors,
    /// The figures are still being added up.
    pub counting: bool,
    pub icons: HashMap<String, IconHandle>,
    asked_icons: BTreeSet<String>,
    pub selected: Option<String>,
    /// Kept from folder to folder and drive to drive.
    pub ticks: Ticks,
    guard: PathGuard,
    pub scrolled: f32,
    pub menu: Option<Menu>,
    /// Where the pointer last pressed, in the window: the app keeps it.
    pub pointer: Point,
    /// What went to Quarantine from here: its batch, and what it was.
    taken: Vec<(String, Taken)>,

    remember: bool,
    pub now_ms: u64,
    next: u64,
    /// The count of the files that is wanted; answers to an earlier one are late.
    wanted: u64,
}

impl Default for DiskMap {
    fn default() -> DiskMap {
        DiskMap {
            path: String::new(),
            rows_height: super::table::ROWS_HEIGHT,
            drives: None,
            fast: HashMap::new(),
            walks: HashMap::new(),
            crawled: BTreeSet::new(),
            saved: None,
            last: HashMap::new(),
            growth: HashMap::new(),
            just_saved: BTreeSet::new(),
            comparing: HashMap::new(),
            walk: None,
            failed: None,
            scanning: None,
            note: None,
            also: BTreeSet::new(),
            memory: Memory::default(),
            restart: AdminRestart::default(),
            view: View::Tree,
            search: String::new(),
            filter: Filter::default(),
            invalid: false,
            sort: Sort::default(),
            file_sort: Sort::default(),
            rows: Vec::new(),
            cells: Vec::new(),
            figures: Arc::default(),
            colors: TypeColors::default(),
            counting: false,
            icons: HashMap::new(),
            asked_icons: BTreeSet::new(),
            selected: None,
            ticks: Ticks::default(),
            guard: PathGuard::from_env(),
            scrolled: 0.0,
            menu: None,
            pointer: Point::new(240.0, 240.0),
            taken: Vec::new(),
            remember: true,
            now_ms: 0,
            next: 0,
            wanted: 0,
        }
    }
}

/// How a walk of `path` is remembered: letter case and a last `\` do not matter.
fn is_under(path: &str, root: &str) -> bool {
    let (path, root) = (key_of(path), key_of(root));
    path.strip_prefix(&root).is_some_and(|rest| rest.starts_with('\\'))
}

/// Whether a scan of `root` still has something at `path`.
fn listed(tree: &Tree, root: &str, path: &str) -> bool {
    if folder_at(tree, root, path).is_some() {
        return true;
    }
    let Some(node) = parent(path).and_then(|up| folder_at(tree, root, &up)) else { return false };
    let name = path.rsplit('\\').next().unwrap_or_default().to_lowercase();
    node.children.iter().flatten().any(|c| c.name.to_lowercase() == name)
}

fn key_of(path: &str) -> String {
    path.trim_end_matches(['\\', '/']).to_lowercase()
}

impl DiskMap {
    /// The screen was opened. The first time, that reads the drives.
    pub fn opened(&mut self) -> Vec<Effect> {
        self.menu = None;
        if self.drives.is_none() { vec![Effect::LoadMemory, Effect::LoadDrives] } else { vec![Effect::LoadDrives] }
    }

    pub fn letter(&self) -> Option<char> {
        drive_letter_of(&self.path)
    }

    pub fn drive(&self) -> Option<&DriveInfo> {
        let letter = self.letter()?;
        self.drives.iter().flatten().find(|d| d.letter == letter)
    }

    pub fn at_root(&self) -> bool {
        drive_root_letter(&self.path).is_some()
    }

    /// Whether this drive has no file index to read.
    pub fn no_index(&self) -> bool {
        self.at_root() && self.drive().is_some_and(|d| !d.ntfs)
    }

    pub fn has_fast(&self, letter: char) -> bool {
        self.fast.contains_key(&letter)
    }

    /// The walk of the folder on the page.
    pub fn walking(&self) -> Option<&Walk> {
        self.walk.as_ref().filter(|w| key_of(&w.path) == key_of(&self.path))
    }

    /// Why the folder on the page could not be read.
    pub fn failure(&self) -> Option<&str> {
        let (path, why) = self.failed.as_ref()?;
        (key_of(path) == key_of(&self.path)).then_some(why)
    }

    /// The saved or remembered scan on the page, which nothing can be moved from.
    pub fn old(&self) -> Option<&Picture> {
        let letter = self.letter()?;
        if let Some((at, picture)) = &self.saved
            && *at == letter
        {
            return Some(picture);
        }
        match self.last.get(&letter) {
            Some(Last::Found(p)) if self.wants_last(letter) => Some(p),
            _ => None,
        }
    }

    /// The old scan is the one Prune keeps by itself.
    pub fn is_last_scan(&self) -> bool {
        self.saved.as_ref().is_none_or(|(at, _)| Some(*at) != self.letter()) && self.old().is_some()
    }

    fn wants_last(&self, letter: char) -> bool {
        self.remember
            && !self.fast.contains_key(&letter)
            && !self.crawled.contains(&letter)
            && self.saved.as_ref().is_none_or(|(at, _)| *at != letter)
    }

    /// Still finding out whether there is a last scan to open.
    pub fn looking(&self) -> bool {
        self.drives.is_none()
            || self.letter().is_some_and(|l| self.wants_last(l) && self.last.get(&l) == Some(&Last::Looking))
    }

    /// The scans that can show the page's folder, the best first.
    fn scans(&self) -> Vec<&Picture> {
        if let Some(old) = self.old() {
            return vec![old];
        }
        let mut found: Vec<&Picture> = self.letter().and_then(|l| self.fast.get(&l)).into_iter().collect();
        found.extend(self.walks.get(&key_of(&self.path)));
        // A walk that was cut short does not know what it missed further down.
        let mut above: Vec<&Picture> = self.walks.values().filter(|p| !p.tree.truncated).collect();
        above.sort_by_key(|p| std::cmp::Reverse(p.root.len()));
        found.extend(above);
        found
    }

    pub fn shown(&self) -> Option<Shown<'_>> {
        let of = |p: &'_ Picture| folder_at(&p.tree, &p.root, &self.path).is_some();
        if let Some(p) = self.scans().into_iter().find(|p| of(p)) {
            let node = folder_at(&p.tree, &p.root, &self.path)?;
            return Some(Shown { tree: &p.tree, root: &p.root, node, picture: Some(p) });
        }
        let walk = self.walking()?;
        let tree = walk.picture.as_ref()?;
        Some(Shown { tree, root: &walk.path, node: &tree.root, picture: None })
    }

    /// The fast scan the page shows a part of.
    pub fn stats(&self) -> Option<&Stats> {
        self.shown()?.picture?.stats.as_ref()
    }

    /// What Windows says is in use on this drive, while the page is its root.
    pub fn used(&self) -> Option<u64> {
        self.drive().filter(|_| self.at_root()).map(DriveInfo::used)
    }

    /// The bytes a cut-short walk of the drive never reached.
    fn not_scanned(&self) -> Option<u64> {
        let shown = self.shown()?;
        match shown.picture {
            Some(p) if p.stats.is_some() || p.saved.is_some() => None,
            // Still being read: everything it has not come to yet.
            None => Some(self.used()?.checked_sub(shown.node.size)?).filter(|left| *left > 0),
            Some(_) => remainder(shown.tree, self.used()),
        }
    }

    /// Whether the drive chooser is what the page shows.
    pub fn choosing(&self) -> bool {
        self.at_root()
            && self.walking().is_none()
            && self.failure().is_none()
            && self.scanning.is_none()
            && !self.looking()
            && self.shown().is_none()
    }

    /// The finished walk of this very folder.
    pub fn finished_walk(&self) -> Option<&Picture> {
        let p = self.shown()?.picture?;
        (self.walking().is_none() && p.read.is_some() && key_of(&p.root) == key_of(&self.path)).then_some(p)
    }

    /// What grew, when that is about the scan on the page.
    pub fn grown(&self) -> Option<&GrowthView> {
        let letter = self.letter()?;
        let manual = self.saved.as_ref().is_some_and(|(at, _)| *at == letter);
        let told = self.is_last_scan() || self.just_saved.contains(&letter);
        (self.remember && !manual && told && !self.comparing.contains_key(&letter) && self.walking().is_none())
            .then(|| self.growth.get(&letter).map(Arc::as_ref))
            .flatten()
    }

    /// Whether the scan on the page is still being saved and compared, which takes
    /// a while on a large drive.
    pub fn comparing(&self) -> bool {
        self.letter().is_some_and(|l| self.comparing.contains_key(&l))
            && self.old().is_none()
            && self.walking().is_none()
    }

    /// The path of a row, if it is a thing of its own.
    pub fn path_of(&self, row: &Row) -> Option<String> {
        row.is_entry().then(|| join(&self.path, &row.name))
    }

    /// Whether a press on the row opens it.
    pub fn opens(&self, row: &Row) -> bool {
        row.what == What::Folder && row.mark == Mark::None
    }

    /// The rows that match the search, in the table's order.
    pub fn table(&self) -> Vec<&Row> {
        let matches = |r: &&Row| {
            !self.filter.is_active() || (r.is_entry() && self.filter.matches(&r.name, &join(&self.path, &r.name)))
        };
        self.rows.iter().filter(matches).collect()
    }

    pub fn files(&self) -> Vec<FileRow> {
        let mut files = self.figures.files.clone();
        sort_files(&mut files, self.file_sort);
        files
    }

    /// The selected thing, or the one the menu is about.
    pub fn subject(&self, path: &str) -> Option<Subject> {
        if self.view == View::Files {
            let f = self.figures.files.iter().find(|f| f.path == path)?;
            return Some(Subject {
                path: f.path.clone(),
                name: f.name.clone(),
                is_folder: false,
                size: f.size,
                allocated: f.allocated,
                modified: f.modified,
                counts: None,
                scanned: true,
            });
        }
        let row = self.rows.iter().find(|r| self.path_of(r).as_deref() == Some(path))?;
        Some(Subject {
            path: path.to_owned(),
            name: row.name.clone(),
            is_folder: row.what == What::Folder,
            size: row.size,
            allocated: row.allocated,
            modified: row.modified,
            counts: row.counts,
            scanned: row.mark != Mark::Unscanned,
        })
    }

    /// Whether what is at `path` may be ticked: listed by a scan made now, read,
    /// and not one of the places Prune will not move.
    pub fn tickable(&self, path: &str) -> bool {
        if self.old().is_some() || self.guard.reason(path).is_some() {
            return false;
        }
        if self.view == View::Files {
            return self.figures.files.iter().any(|f| f.path == path);
        }
        let row = self.rows.iter().find(|r| self.path_of(r).as_deref() == Some(path));
        row.is_some_and(|r| matches!(r.mark, Mark::None | Mark::HardLink))
    }

    /// The box a row has: none where it cannot be ticked.
    pub fn box_of(&self, path: &str) -> Option<Tick> {
        match self.ticks.state(path) {
            Tick::Inside => Some(Tick::Inside),
            state => self.tickable(path).then_some(state),
        }
    }

    /// A new scan: the ticks on what it no longer lists go.
    fn drop_gone_ticks(&mut self) {
        let fast = &self.fast;
        let walks = &self.walks;
        self.ticks.retain(|subject| {
            let letter = drive_letter_of(&subject.path);
            let whole = letter.and_then(|l| fast.get(&l));
            let walked = walks.values().filter(|p| is_under(&subject.path, &p.root));
            let Some(scan) = whole.into_iter().chain(walked).find(|p| !p.tree.truncated) else { return true };
            listed(&scan.tree, &scan.root, &subject.path)
        });
    }

    /// Scans to keep: the live one of this drive, from its root down.
    pub fn current(&self) -> Option<Current> {
        let letter = self.letter()?;
        let p = self.fast.get(&letter).or_else(|| self.walks.get(&key_of(&root_of_drive(letter))))?;
        Some(Current { letter, tree: p.tree.clone(), source: p.source })
    }

    fn number(&mut self) -> u64 {
        self.next += 1;
        self.next
    }

    /// Goes to a folder; what is needed to show it starts by itself.
    fn go(&mut self, path: String, env: &Env) -> Vec<Effect> {
        if key_of(&path) != key_of(&self.path) {
            self.scrolled = 0.0;
        }
        self.path = path;
        self.selected = None;
        self.menu = None;
        // An old scan lists folders, not everything in them: the nearest one it has.
        while self.old().is_some_and(|p| folder_at(&p.tree, &p.root, &self.path).is_none()) {
            match parent(&self.path) {
                Some(up) => self.path = up,
                None => break,
            }
        }
        if self.walking().is_none()
            && let Some(walk) = self.walk.take()
        {
            walk.cancel.cancel();
        }
        self.ensure(env)
    }

    /// Starts whatever the page still needs.
    fn ensure(&mut self, env: &Env) -> Vec<Effect> {
        let mut effects = Vec::new();
        if let Some(letter) = self.letter()
            && self.wants_last(letter)
            && !self.last.contains_key(&letter)
        {
            self.last.insert(letter, Last::Looking);
            effects.push(Effect::LoadLast(letter));
        }
        let root_unasked = self.at_root() && self.letter().is_some_and(|l| !self.crawled.contains(&l));
        if !self.path.is_empty()
            && !self.looking()
            && self.old().is_none()
            && self.walking().is_none()
            && self.failure().is_none()
            && !root_unasked
            && self.shown().is_none()
        {
            effects.push(self.start_walk(env));
        }
        effects.extend(self.refresh(env));
        effects
    }

    fn start_walk(&mut self, env: &Env) -> Effect {
        let (number, cancel, path) = (self.number(), Cancel::new(), self.path.clone());
        self.failed = None;
        self.walk = Some(Walk {
            number,
            path: path.clone(),
            files: 0,
            bytes: 0,
            started_ms: env.now_ms,
            left_ms: None,
            picture: None,
            stopping: false,
            cancel: cancel.clone(),
        });
        Effect::StartWalk { number, path, cancel }
    }

    /// Works the page out again from the scan and the folder it is on.
    fn refresh(&mut self, env: &Env) -> Vec<Effect> {
        let free = self.drive().filter(|_| env.free_space() && self.at_root()).map(|d| d.free);
        let left = self.not_scanned();
        let Some(shown) = self.shown() else {
            (self.rows, self.cells) = (Vec::new(), Vec::new());
            self.figures = Arc::default();
            self.counting = false;
            return Vec::new();
        };
        let mut listed = rows(shown.node, left);
        let entries = listed.iter().filter_map(|r| r.items()).sum();
        let (tree, root) = (shown.tree.clone(), shown.root.to_owned());
        self.cells = cells(&listed, free);
        sort_rows(&mut listed, self.sort);
        self.rows = listed;
        self.count(entries, tree, root)
    }

    /// The count of the files that is wanted, for whoever does the counting.
    pub fn counting_for(&self) -> u64 {
        self.wanted
    }

    fn count(&mut self, entries: u64, tree: Arc<Tree>, root: String) -> Vec<Effect> {
        self.wanted += 1;
        let number = self.wanted;
        if entries <= COUNT_AT_ONCE {
            let figures = Figures::of(&tree, &root, &self.path, &self.filter);
            return self.counted(Arc::new(figures));
        }
        self.counting = true;
        let (path, search) = (self.path.clone(), self.search.clone());
        vec![Effect::CountFiles { number, tree, root, path, search }]
    }

    fn counted(&mut self, figures: Arc<Figures>) -> Vec<Effect> {
        self.counting = false;
        self.colors = TypeColors::new(&figures.breakdown.rows);
        self.figures = figures;
        let wanted: BTreeSet<String> = (self.cells.iter().filter(|c| c.what == What::File))
            .map(|c| c.name.as_str())
            .chain(self.figures.files.iter().map(|f| f.name.as_str()))
            .filter_map(prune_core::disk::fold::extension_of)
            .chain(self.figures.breakdown.rows.iter().take(TYPE_ROWS).map(|r| r.extension.clone()))
            .filter(|e| !e.is_empty() && !self.asked_icons.contains(e))
            .collect();
        if wanted.is_empty() {
            return Vec::new();
        }
        self.asked_icons.extend(wanted.iter().cloned());
        vec![Effect::LoadIcons(wanted.into_iter().collect())]
    }

    /// The paths the arrow keys move through.
    fn order(&self) -> Vec<String> {
        match self.view {
            View::Tree => self.table().into_iter().filter_map(|r| self.path_of(r)).collect(),
            View::Files => self.files().into_iter().map(|f| f.path).collect(),
        }
    }

    /// What has to scroll for the row the arrow keys are on to be seen.
    fn show_row(&mut self, row: usize) -> Vec<Effect> {
        use super::table::{FILE_ROW, FILES_TOP, ROW};
        if self.view == View::Files {
            return vec![Effect::IntoView {
                top: FILES_TOP + row as f32 * density::row(FILE_ROW),
                height: density::row(FILE_ROW),
            }];
        }
        let path = self.selected.as_deref();
        // Rows without a path (what was not scanned) are passed over by the keys.
        let at = self.table().iter().position(|r| self.path_of(r).as_deref() == path).unwrap_or(row) as f32
            * density::row(ROW);
        let room = (self.table().len() as f32 * density::row(ROW)).min(self.rows_height);
        let mut effects = Vec::new();
        let to = if at < self.scrolled { at } else { self.scrolled.max(at + density::row(ROW) - room) };
        if (to - self.scrolled).abs() > 0.5 {
            self.scrolled = to;
            effects.push(Effect::ScrollTable(to));
        }
        effects.push(Effect::IntoView { top: at - self.scrolled, height: density::row(ROW) });
        effects
    }

    fn open_menu(&mut self, path: String, at: Point) {
        let Some(subject) = self.subject(&path) else { return };
        self.selected = Some(path);
        self.menu = Some(Menu::new(subject, at, self.old().is_some()));
    }

    pub fn update(&mut self, msg: Msg, env: &Env) -> Vec<Effect> {
        (self.now_ms, self.remember) = (env.now_ms, env.remember());
        self.rows_height = super::table::Shape::of(env.settings).table_height;
        match msg {
            Msg::Drives(drives) => {
                let first = self.drives.is_none();
                self.drives = Some(drives.as_ref().clone());
                if !first {
                    return self.refresh(env);
                }
                // A drive asked for before the list was read stays asked for.
                let asked = self.letter().filter(|l| drives.iter().any(|d| d.letter == *l));
                let system = || drives.iter().find(|d| d.system).or(drives.first()).map(|d| d.letter);
                let start = asked.or_else(system).unwrap_or('C');
                return self.go(root_of_drive(start), env);
            }
            Msg::Remembered(memory) => self.memory = memory.as_ref().clone(),
            Msg::Last(letter, found) => {
                let mut effects = Vec::new();
                let last = found.map_or(Last::None, |found| {
                    let (meta, tree) = Arc::try_unwrap(found).unwrap_or_else(|a| a.as_ref().clone());
                    effects.push(Effect::LoadGrowth(letter));
                    Last::Found(Box::new(Picture {
                        root: root_of_drive(letter),
                        tree: Arc::new(tree),
                        source: meta.source,
                        stats: None,
                        read: None,
                        stopped: false,
                        saved: Some(meta),
                    }))
                });
                self.last.insert(letter, last);
                if self.letter() == Some(letter) {
                    effects.extend(self.ensure(env));
                }
                return effects;
            }
            Msg::Grown(letter, growth) => {
                match growth {
                    Some(g) => self.growth.insert(letter, g),
                    None => self.growth.remove(&letter),
                };
                // Until every scan is saved, this is about the ones before.
                self.comparing.retain(|l, saving| *l != letter || *saving > 0);
            }
            Msg::Go(path) => return self.go(path, env),
            Msg::Up => {
                if let Some(up) = parent(&self.path) {
                    let was = self.path.clone();
                    let effects = self.go(up, env);
                    self.selected = Some(was);
                    return effects;
                }
            }
            Msg::Drive(letter) => {
                self.also.clear();
                return self.go(root_of_drive(letter), env);
            }
            Msg::Also(letter) => {
                if !self.also.remove(&letter) {
                    self.also.insert(letter);
                }
            }
            Msg::Fast => return self.start_fast(env),
            Msg::FastDone(number, answer) => return self.fast_done(number, &answer, env),
            Msg::Second(number) => {
                if self.scanning.as_ref().is_some_and(|r| r.number == number) {
                    return vec![Effect::SecondLater(number)];
                }
            }
            Msg::Crawl => {
                self.memory.scan_mode = Some(Source::Crawl);
                let mut effects = vec![Effect::Remember(self.memory.clone())];
                if let Some(letter) = self.letter() {
                    self.crawled.insert(letter);
                    self.saved = None;
                    effects.extend(self.go(root_of_drive(letter), env));
                }
                return effects;
            }
            Msg::Walking(number, step) => {
                let used = self.used();
                let Some(walk) = self.walk.as_mut().filter(|w| w.number == number) else { return Vec::new() };
                (walk.files, walk.bytes) = (step.files, step.bytes);
                let elapsed = env.now_ms.saturating_sub(walk.started_ms);
                // A guess from the first moments jumps about too much to say.
                walk.left_ms = used.filter(|_| elapsed >= 3000 && step.bytes > 0).map(|used| {
                    let left = used.saturating_sub(step.bytes);
                    (u128::from(elapsed) * u128::from(left) / u128::from(step.bytes)) as u64
                });
                // Past the figure it was measured against there is nothing to say.
                walk.left_ms.take_if(|left| *left == 0);
                if step.picture.is_some() {
                    walk.picture = step.picture;
                    return self.refresh(env);
                }
            }
            Msg::Walked(number, result) => return self.walked(number, result, env),
            Msg::Excluded(path, true) => {
                return vec![env.say(Tone::Success, env.ta("diskMapV3.toasts.excluded", &path))];
            }
            Msg::Excluded(_, false) => {
                return vec![env.say(Tone::Danger, env.catalog.t("diskMapV3.toasts.excludeFailed", &[]))];
            }
            Msg::StopWalk => {
                if let Some(walk) = &mut self.walk {
                    walk.stopping = true;
                    walk.cancel.cancel();
                }
            }
            Msg::ScanAgain => {
                self.walks.remove(&key_of(&self.path));
                let start = self.start_walk(env);
                let mut effects = vec![start];
                effects.extend(self.refresh(env));
                return effects;
            }
            Msg::Show(view) => (self.view, self.selected, self.scrolled) = (view, None, 0.0),
            Msg::Search(text) => {
                self.search = text;
                let filter = Filter::new(&self.search);
                self.invalid = filter.is_err();
                // A pattern half typed keeps nothing out.
                self.filter = filter.unwrap_or_default();
                self.scrolled = 0.0;
                self.selected = None;
                self.wanted += 1;
                return vec![Effect::SettleLater(self.wanted)];
            }
            Msg::Settled(number) => {
                if number == self.wanted {
                    return self.refresh(env);
                }
            }
            Msg::Figures(number, figures) => {
                if number == self.wanted {
                    return self.counted(figures);
                }
            }
            Msg::Icons(icons) => {
                for (ext, i) in icons.iter() {
                    let handle = iced::widget::image::Handle::from_rgba(i.width, i.height, i.rgba.clone());
                    self.icons.insert(ext.clone(), IconHandle::Raster(handle));
                }
            }
            Msg::SortBy(column) => {
                self.sort = self.sort.pressed(column);
                sort_rows(&mut self.rows, self.sort);
            }
            Msg::SortFiles(column) => self.file_sort = self.file_sort.pressed(column),
            Msg::Select(path) => {
                if self.menu.is_none() {
                    self.selected = path;
                }
            }
            Msg::Move(to) => {
                let order = self.order();
                let at = self.selected.as_ref().and_then(|s| order.iter().position(|p| p == s));
                let last = order.len().saturating_sub(1);
                let next = match (to, at) {
                    (RowMove::Home, _) | (RowMove::Down, None) => 0,
                    (RowMove::End, _) | (RowMove::Up, None) => last,
                    (RowMove::Down, Some(i)) => (i + 1).min(last),
                    (RowMove::Up, Some(i)) => i.saturating_sub(1),
                };
                self.selected = order.into_iter().nth(next);
                return self.show_row(next);
            }
            Msg::Enter => {
                let row = self.rows.iter().find(|r| self.opens(r) && self.path_of(r) == self.selected);
                if self.view == View::Tree
                    && let Some(path) = row.and_then(|r| self.path_of(r))
                {
                    return self.go(path, env);
                }
            }
            Msg::Scrolled(y) => self.scrolled = y,
            Msg::Leave(path) => {
                if self.menu.is_none() && self.selected.as_ref() == Some(&path) {
                    self.selected = None;
                }
            }
            Msg::Menu(path) => self.open_menu(path, self.pointer),
            Msg::RightPressed(at) => {
                if let Some(path) = self.selected.clone() {
                    self.open_menu(path, at);
                }
            }
            Msg::MenuKey(to) => {
                if let Some(menu) = &mut self.menu {
                    menu.step(to);
                }
            }
            Msg::MenuEnter => {
                if let Some(action) = self.menu.as_ref().and_then(Menu::chosen) {
                    return self.choose(action, env);
                }
            }
            Msg::Nothing => {}
            Msg::CloseMenu => self.menu = None,
            Msg::Choose(action) => return self.choose(action, env),
            Msg::Tick(path) => {
                if self.tickable(&path)
                    && let Some(subject) = self.subject(&path)
                {
                    self.ticks.toggle(subject);
                }
            }
            Msg::ClearTicks => self.ticks.clear(),
            Msg::ReviewTicks => {
                if !self.ticks.is_empty() {
                    let list = self.ticks.list();
                    let why = list.iter().map(|s| self.ticks.why_not(&s.path).map(str::to_owned)).collect();
                    return vec![Effect::ReviewTicks(list, why)];
                }
            }
            Msg::Untick(path) => self.ticks.remove(&path),
            Msg::MoveTicked => {
                if !self.ticks.is_empty() {
                    return vec![Effect::MoveMany(self.ticks.list())];
                }
            }
            Msg::MovedMany(results) => return self.moved_many(&results, env),
            Msg::MoveIt(subject) => return vec![Effect::MoveIt(subject)],
            Msg::Moved(subject, result) => return self.moved(*subject, result, env),
            Msg::Restored(batches) => {
                let mut back = false;
                for (batch, taken) in std::mem::take(&mut self.taken) {
                    if !batches.contains(&batch) {
                        self.taken.push((batch, taken));
                        continue;
                    }
                    for p in self.fast.values_mut().chain(self.walks.values_mut()) {
                        back |= put_back(Arc::make_mut(&mut p.tree), &p.root, &taken);
                    }
                }
                if back {
                    return self.refresh(env);
                }
            }
            Msg::AutoSaved(letter, saved) => {
                if let Some(saving) = self.comparing.get_mut(&letter) {
                    *saving = saving.saturating_sub(1);
                }
                if !saved {
                    // What is known is about the scans before this one.
                    self.comparing.remove(&letter);
                    self.growth.remove(&letter);
                    return Vec::new();
                }
                self.just_saved.insert(letter);
                self.last.remove(&letter);
                return vec![Effect::LoadGrowth(letter)];
            }
            Msg::FoldGrowth => {
                self.memory.growth_collapsed = !self.memory.growth_collapsed;
                return vec![Effect::Remember(self.memory.clone())];
            }
            Msg::OpenSaved => return vec![Effect::OpenSavedScans(self.current())],
            Msg::ShowSaved(found) => {
                let (meta, tree) = Arc::try_unwrap(found).unwrap_or_else(|a| a.as_ref().clone());
                let Some(letter) = drive_letter_of(&meta.root) else {
                    return vec![env.say(Tone::Danger, env.ta("diskMapV3.saved.failed", &meta.root))];
                };
                let root = root_of_drive(letter);
                let picture = Picture {
                    root: root.clone(),
                    tree: Arc::new(tree),
                    source: meta.source,
                    stats: None,
                    read: None,
                    stopped: false,
                    saved: Some(meta),
                };
                self.saved = Some((letter, picture));
                return self.go(root, env);
            }
            Msg::CloseSaved => {
                self.saved = None;
                return self.go(self.path.clone(), env);
            }
            Msg::ExportCsv => return vec![self.export_csv(env)],
            Msg::ExportPng => return vec![Effect::ExportPng { name: self.export_name("png", env) }],
            Msg::Exported(result) => {
                return match result {
                    Ok(Some(name)) => vec![env.say(Tone::Success, env.ta("diskMapV3.export.done", &name))],
                    Ok(None) => Vec::new(),
                    Err(why) => vec![env.say(Tone::Danger, env.ta("diskMapV3.export.failed", &why))],
                };
            }
            Msg::RestartAdmin => {
                if self.restart.begin() {
                    return vec![Effect::RestartAdmin];
                }
            }
            Msg::Restarted(outcome) => {
                if self.restart.finished(outcome) {
                    return vec![Effect::Quit];
                }
            }
        }
        Vec::new()
    }

    fn start_fast(&mut self, env: &Env) -> Vec<Effect> {
        let Some(here) = self.letter().filter(|_| self.scanning.is_none()) else { return Vec::new() };
        let mut letters = vec![here];
        letters.extend(self.also.iter().filter(|l| **l != here));
        let number = self.number();
        self.memory.scan_mode = Some(Source::Fast);
        self.note = None;
        let expected_ms = self.memory.fast_scan_ms;
        self.scanning = Some(FastRun { number, letters: letters.clone(), started_ms: env.now_ms, expected_ms });
        vec![Effect::Remember(self.memory.clone()), Effect::StartFast { number, letters }, Effect::SecondLater(number)]
    }

    fn fast_done(&mut self, number: u64, answer: &FastAnswer, env: &Env) -> Vec<Effect> {
        let Some(run) = self.scanning.take_if(|r| r.number == number) else { return Vec::new() };
        let drives = match answer {
            FastAnswer::Declined => {
                self.note = Some(env.catalog.t("diskMap.fastScanDeclined", &[]));
                return Vec::new();
            }
            FastAnswer::Failed(why) => {
                self.note = Some(why.clone());
                return Vec::new();
            }
            FastAnswer::Drives(drives) => drives,
        };
        let mut effects = Vec::new();
        let (mut failures, mut scanned) = (Vec::new(), Vec::new());
        for (letter, result) in drives {
            match result {
                Ok((tree, stats)) => {
                    if stats.complete && !tree.truncated {
                        effects.extend(self.save_auto(*letter, tree, Source::Fast, env));
                    }
                    let picture = Picture {
                        root: root_of_drive(*letter),
                        tree: tree.clone(),
                        source: Source::Fast,
                        stats: Some(*stats),
                        read: None,
                        stopped: false,
                        saved: None,
                    };
                    self.fast.insert(*letter, picture);
                    self.saved.take_if(|(at, _)| at == letter);
                    scanned.push(*letter);
                }
                Err(why) => {
                    let args = [("a", FluentValue::from(format!("{letter}:"))), ("b", FluentValue::from(why.as_str()))];
                    failures.push(env.catalog.t("diskMapV3.drives.failed", &args));
                }
            }
        }
        if !failures.is_empty() {
            self.note = Some(failures.join(" "));
        }
        let Some(first) = scanned.first().copied() else { return effects };
        // A walk of a drive that has now been read whole has nothing to add.
        let read = |w: &mut Walk| drive_letter_of(&w.path).is_some_and(|l| scanned.contains(&l));
        if let Some(walk) = self.walk.take_if(read) {
            walk.cancel.cancel();
        }
        self.memory.remember_fast_scan(env.now_ms.saturating_sub(run.started_ms));
        effects.push(Effect::Remember(self.memory.clone()));
        self.also.clear();
        // Where the person was looking when it finished, if that was scanned.
        let here = self.letter().filter(|l| scanned.contains(l)).unwrap_or(first);
        effects.extend(self.go(root_of_drive(here), env));
        self.drop_gone_ticks();
        effects
    }

    fn save_auto(&mut self, letter: char, tree: &Arc<Tree>, source: Source, env: &Env) -> Option<Effect> {
        let capacity = self.drives.iter().flatten().find(|d| d.letter == letter).map(|d| d.total);
        let label = env.ta("diskMapQolV3.auto.label", &format!("{letter}:"));
        // Something to compare it with: the scan before, of this sitting or the last.
        let before = matches!(self.last.get(&letter), Some(Last::Found(_))) || self.just_saved.contains(&letter);
        if env.remember() && (before || self.comparing.contains_key(&letter)) {
            *self.comparing.entry(letter).or_default() += 1;
        }
        env.remember().then(|| Effect::SaveAuto { letter, tree: tree.clone(), source, capacity, label })
    }

    fn walked(&mut self, number: u64, result: Result<Step, String>, env: &Env) -> Vec<Effect> {
        let Some(walk) = self.walk.take_if(|w| w.number == number) else { return Vec::new() };
        let step = match result {
            Ok(step) => step,
            Err(why) => {
                self.failed = Some((walk.path, why));
                return self.refresh(env);
            }
        };
        let Some(tree) = step.picture else { return Vec::new() };
        let mut effects = Vec::new();
        if let Some(letter) = drive_root_letter(&walk.path).filter(|_| !walk.stopping && !tree.truncated) {
            effects.extend(self.save_auto(letter, &tree, Source::Crawl, env));
        }
        let picture = Picture {
            root: walk.path.clone(),
            tree,
            source: Source::Crawl,
            stats: None,
            read: Some((step.files, step.bytes)),
            stopped: walk.stopping,
            saved: None,
        };
        self.walks.insert(key_of(&walk.path), picture);
        self.drop_gone_ticks();
        effects.extend(self.refresh(env));
        effects
    }

    fn choose(&mut self, action: Action, env: &Env) -> Vec<Effect> {
        let Some(menu) = self.menu.take() else { return Vec::new() };
        let subject = menu.subject;
        match action {
            Action::Reveal => vec![Effect::Reveal(subject)],
            Action::CopyPath => {
                vec![Effect::Copy(subject.path), env.say(Tone::Info, env.catalog.t("diskMap.toasts.pathCopied", &[]))]
            }
            Action::Properties => vec![Effect::Properties(Box::new(subject))],
            Action::Exclude => exclude(&subject.path, env),
            Action::Quarantine => vec![Effect::AskToMove(Box::new(subject))],
        }
    }

    fn moved(&mut self, subject: Subject, result: Result<String, MoveError>, env: &Env) -> Vec<Effect> {
        let detail = Some(subject.path.clone());
        match result {
            Ok(batch) => {
                for p in self.fast.values_mut().chain(self.walks.values_mut()) {
                    if let Some(taken) = take_out(Arc::make_mut(&mut p.tree), &p.root, &subject.path) {
                        self.taken.push((batch.clone(), taken));
                    }
                }
                let said = Said {
                    tone: Tone::Success,
                    words: env.catalog.t("diskMap.toasts.moved", &[("name", FluentValue::from(subject.name.as_str()))]),
                    detail: Some(env.catalog.t("diskMap.toasts.restoreHint", &[])),
                    undo: vec![batch],
                };
                self.selected = None;
                self.ticks.gone(&subject.path);
                let mut effects = vec![Effect::Say(said)];
                effects.extend(self.refresh(env));
                effects
            }
            Err(MoveError::Protected(why)) => {
                vec![Effect::Say(Said { tone: Tone::Warning, words: why, detail, undo: Vec::new() })]
            }
            Err(MoveError::Failed(why)) => {
                let words = if why.is_empty() { env.catalog.t("diskMap.toasts.moveFailed", &[]) } else { why };
                vec![Effect::Say(Said { tone: Tone::Danger, words, detail, undo: Vec::new() })]
            }
        }
    }

    /// Those that went leave the page and the ticks; the others stay ticked,
    /// and each is named with why. One Undo brings back all that went.
    fn moved_many(&mut self, results: &[Moved], env: &Env) -> Vec<Effect> {
        let mut batches = Vec::new();
        let mut kept = Vec::new();
        for (subject, result) in results {
            match result {
                Ok(batch) => {
                    for p in self.fast.values_mut().chain(self.walks.values_mut()) {
                        if let Some(taken) = take_out(Arc::make_mut(&mut p.tree), &p.root, &subject.path) {
                            self.taken.push((batch.clone(), taken));
                        }
                    }
                    self.ticks.gone(&subject.path);
                    batches.push(batch.clone());
                }
                Err(MoveError::Protected(why) | MoveError::Failed(why)) => {
                    let why =
                        if why.is_empty() { env.catalog.t("diskMap.toasts.moveFailed", &[]) } else { why.clone() };
                    self.ticks.failed(&subject.path, why.clone());
                    kept.push((why, subject.path.clone()));
                }
            }
        }
        let mut effects = Vec::new();
        if !batches.is_empty() {
            let count = [("count", grouped_count(batches.len() as u64))];
            effects.push(Effect::Say(Said {
                tone: Tone::Success,
                words: env.catalog.t("diskMap.ticks.moved", &count),
                detail: Some(env.catalog.t("diskMap.toasts.restoreHint", &[])),
                undo: batches,
            }));
        }
        // The list being reviewed names every one; the corner only the first few.
        effects.extend(kept.into_iter().take(3).map(|(words, path)| {
            Effect::Say(Said { tone: Tone::Warning, words, detail: Some(path), undo: Vec::new() })
        }));
        self.selected = None;
        effects.extend(self.refresh(env));
        effects
    }

    fn export_name(&self, extension: &str, env: &Env) -> String {
        prune_core::disk::export::file_name(&self.path, extension, env.now_ms)
    }

    /// What the list on the page shows, as a table.
    fn export_csv(&self, env: &Env) -> Effect {
        let rows: Vec<Row> = match self.view {
            View::Tree => self.table().into_iter().cloned().collect(),
            View::Files => (self.files().into_iter())
                .map(|f| Row {
                    // Its folders are part of the name, below the one on the page.
                    name: f.path.get(join(&self.path, "").len()..).unwrap_or(&f.name).to_owned(),
                    what: What::File,
                    mark: Mark::None,
                    size: f.size,
                    allocated: f.allocated,
                    modified: f.modified,
                    counts: Some(Counts { files: 1, folders: 0 }),
                    percent: 0.0,
                })
                .collect(),
        };
        let text = prune_core::disk::export::csv(&self.path, &rows, |r| super::words::row_name(r, &env.catalog));
        Effect::ExportCsv { name: self.export_name("csv", env), text }
    }
}

/// Adds a folder to the ones scans skip.
fn exclude(path: &str, env: &Env) -> Vec<Effect> {
    let (mut folders, _) = prune_core::disk::exclude::lists(env.settings);
    if folders.iter().any(|f| key_of(f) == key_of(path)) {
        return vec![env.say(Tone::Info, env.ta("diskMapV3.toasts.alreadyExcluded", path))];
    }
    folders.push(path.to_owned());
    vec![Effect::Exclude { folders, path: path.to_owned() }]
}
