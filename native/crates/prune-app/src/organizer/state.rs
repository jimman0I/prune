//! What the screen knows and what each message does to it.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use prune_core::local_model::Model;
use prune_core::organizer::{self, By, Done, Folder, Found, Move, Refusal};

use super::check::{self, Check, Job};
use super::model::{self, Assist};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    Refused(Refusal),
    Failed(String),
}

/// What a look at the folder found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub files: Vec<Found>,
    /// There is a batch in the journal to put back.
    pub can_undo: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Browse,
    Picked(Option<String>),
    Seen(Result<Arc<Seen>, Problem>),
    Group(By),
    Tick(String),
    TickAll,
    /// Tick the moves the rules made, not the model's ideas.
    Recommended,
    /// Show the folders a file can go to.
    Change(String),
    /// This file goes there.
    To(String, String),
    Ask,
    Cancel,
    Apply,
    Done(Result<(Done, Arc<Seen>), Problem>),
    Undo,
    Undone(Result<(Done, Arc<Seen>), Problem>),
    /// Drop one remembered correction.
    Forget(String),
    Model(model::Msg),
    /// Check my folders.
    Check(check::Msg),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// Ask for a folder.
    Browse,
    Scan(PathBuf),
    Move(PathBuf, Vec<Move>),
    Undo(PathBuf),
    Learn(String, String),
    Forget(String),
    /// What can this PC run, and which folders are here?
    CheckPc,
    Download(&'static Model, u64),
    RemoveModel,
    Think {
        model: &'static Model,
        files: Vec<Found>,
        folders: Vec<String>,
        run: u64,
    },
    /// Look at the six folders.
    CheckFolders(u64),
    /// Find the duplicates among these files.
    Compare(Vec<prune_core::disk::duplicates::Copy>, u64),
    /// Move in several folders, as one run.
    MoveAll(Vec<(PathBuf, Vec<Move>)>),
    UndoAll,
    ShowDuplicates,
    OpenFolder(PathBuf),
    /// Ask for a cloud folder.
    PickCloud,
    LookCloud(u64, PathBuf),
    ThinkAll {
        model: &'static Model,
        jobs: Vec<Job>,
        run: u64,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub name: String,
    pub folder: String,
    pub ticked: bool,
    /// The person chose the folder.
    pub(super) by_hand: bool,
    /// The model chose it.
    pub suggested: bool,
}

impl Row {
    pub(super) fn suggested(name: &str, folder: &str) -> Row {
        Row { name: name.into(), folder: folder.into(), ticked: false, by_hand: false, suggested: true }
    }
}

#[derive(Debug, Default)]
pub struct Organizer {
    pub root: Option<PathBuf>,
    pub by: By,
    files: Vec<Found>,
    pub rows: Vec<Row>,
    /// By `organizer::learn_key`.
    pub learned: BTreeMap<String, String>,
    /// The folders' names in the person's language.
    names: Vec<(Folder, String)>,
    /// The file whose folder choices are showing.
    pub changing: Option<String>,
    pub asking: bool,
    pub busy: bool,
    pub can_undo: bool,
    pub problem: Option<Problem>,
    /// What the last move or undo came to; `true` for an undo.
    pub last: Option<(bool, Done)>,
    pub advised: bool,
    pub assist: Assist,
    /// What the model picked, by file name.
    pub(super) suggested: BTreeMap<String, String>,
    pub check: Check,
    /// The Duplicates screen is switched on, so there is somewhere to go.
    pub duplicates_screen: bool,
    /// A cloud service has passed its check, so "Cloud folders" is offered.
    pub cloud_open: bool,
}

impl Organizer {
    /// The screen with made-up files, for a look at it before it is added.
    pub fn preview() -> Self {
        let mut s = Organizer::default();
        let names = |f: Folder| format!("{f:?}");
        s.names_from(&names, BTreeMap::new());
        s.root = Some(PathBuf::from(r"C:\Sample\Downloads"));
        // 2026-03-05.
        let found = |name: &str| Found { name: name.into(), size: 1, modified: 1_772_700_000 };
        s.files = ["holiday.jpg", "March invoice.pdf", "old-photos.zip", "Sample Setup.msi"].map(found).into();
        s.replan();
        s.assist = Assist::preview();
        s
    }

    pub fn names_from(&mut self, names: &dyn Fn(Folder) -> String, learned: BTreeMap<String, String>) {
        self.names = Folder::ALL.map(|f| (f, names(f))).into();
        self.learned = learned;
    }

    pub(super) fn name_of(&self, folder: Folder) -> String {
        let named = self.names.iter().find(|(f, _)| *f == folder);
        named.map_or_else(|| format!("{folder:?}"), |(_, n)| n.clone())
    }

    pub(super) fn files(&self) -> &[Found] {
        &self.files
    }

    /// The kinds' folders, in the person's language.
    pub(super) fn folder_names(&self) -> Vec<String> {
        self.names.iter().map(|(_, n)| n.clone()).collect()
    }

    /// The folders a file can be sent to.
    pub fn choices(&self, row: &Row) -> Vec<String> {
        let mut out = self.model_folders();
        if !out.contains(&row.folder) {
            out.push(row.folder.clone());
        }
        out
    }

    pub fn chosen(&self) -> usize {
        self.rows.iter().filter(|r| r.ticked).count()
    }

    /// Whether Recommended would change the ticks.
    pub fn advice_differs(&self) -> bool {
        self.rows.iter().any(|r| r.ticked == r.suggested)
    }

    pub fn tick_all(&mut self) {
        for row in &mut self.rows {
            row.ticked = true;
        }
    }

    /// Opening the screen: looks at the chosen folder, or at `default`.
    pub fn show(&mut self, default: PathBuf) -> Vec<Effect> {
        if self.busy {
            return Vec::new();
        }
        let root = self.root.get_or_insert(default).clone();
        self.busy = true;
        vec![Effect::Scan(root)]
    }

    /// The rows again, keeping the ticks.
    fn replan(&mut self) {
        let names = |f| self.name_of(f);
        let moves = organizer::plan(&self.files, self.by, &names, &self.learned);
        let ticked: Vec<String> = self.rows.iter().filter(|r| r.ticked).map(|r| r.name.clone()).collect();
        self.rows = moves
            .into_iter()
            .map(|m| {
                let ticked = ticked.contains(&m.name);
                Row { ticked, name: m.name, folder: m.folder, by_hand: false, suggested: false }
            })
            .collect();
        if self.by == By::Type {
            for (name, folder) in self.suggested.clone() {
                let kept = ticked.contains(&name);
                self.lay_suggestion(&name, &folder);
                if let Some(row) = self.rows.iter_mut().find(|r| r.name == name) {
                    row.ticked = kept;
                }
            }
        }
        self.changing = None;
        self.asking = false;
    }

    fn seen(&mut self, seen: &Seen) {
        self.files.clone_from(&seen.files);
        self.can_undo = seen.can_undo;
        self.rows.clear();
        self.suggested.retain(|name, _| seen.files.iter().any(|f| f.name == *name));
        self.replan();
    }

    fn apply(&mut self, root: PathBuf) -> Vec<Effect> {
        let mut effects = Vec::new();
        let mut moves = Vec::new();
        for row in self.rows.iter().filter(|r| r.ticked) {
            if row.by_hand && self.by == By::Type {
                let key = organizer::learn_key(&row.name);
                if self.learned.get(&key) != Some(&row.folder) {
                    self.learned.insert(key.clone(), row.folder.clone());
                    effects.push(Effect::Learn(key, row.folder.clone()));
                }
            }
            moves.push(Move { name: row.name.clone(), folder: row.folder.clone() });
        }
        self.start();
        effects.push(Effect::Move(root, moves));
        effects
    }

    fn start(&mut self) {
        self.busy = true;
        self.asking = false;
        self.changing = None;
        self.problem = None;
        self.last = None;
    }

    fn came_back(&mut self, undo: bool, result: Result<(Done, Arc<Seen>), Problem>) {
        self.busy = false;
        match result {
            Ok((done, seen)) => {
                // Its report names files that are elsewhere now.
                self.check.clear();
                self.check.last = None;
                self.last = Some((undo, done));
                self.seen(&seen);
            }
            Err(problem) => self.problem = Some(problem),
        }
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Seen(result) => {
                self.busy = false;
                match result {
                    Ok(seen) => {
                        self.problem = None;
                        self.seen(&seen);
                    }
                    Err(problem) => {
                        self.problem = Some(problem);
                        self.files.clear();
                        self.rows.clear();
                        self.asking = false;
                    }
                }
            }
            Msg::Done(result) => self.came_back(false, result),
            Msg::Undone(result) => self.came_back(true, result),
            Msg::Picked(None) => self.busy = false,
            Msg::Model(msg) => return self.model_update(msg),
            Msg::Check(msg) => return self.check_update(msg),
            Msg::Picked(Some(path)) => {
                self.start();
                self.files.clear();
                self.rows.clear();
                self.advised = false;
                self.suggested.clear();
                self.assist.stop();
                self.assist.found = None;
                let root = PathBuf::from(path);
                self.root = Some(root.clone());
                return vec![Effect::Scan(root)];
            }
            // Everything below waits while files are being looked at or moved.
            _ if self.busy => {}
            Msg::Browse => return vec![Effect::Browse],
            Msg::Group(by) => {
                if by != By::Type && matches!(self.assist.step, model::Step::Thinking { .. }) {
                    self.assist.stop();
                }
                self.by = by;
                self.replan();
            }
            Msg::Tick(name) => {
                if let Some(row) = self.rows.iter_mut().find(|r| r.name == name) {
                    row.ticked = !row.ticked;
                    self.asking = false;
                }
            }
            Msg::Recommended => {
                self.rows.iter_mut().for_each(|r| r.ticked = !r.suggested);
                self.asking = false;
            }
            Msg::TickAll => {
                self.tick_all();
                self.asking = false;
            }
            Msg::Change(name) => {
                self.changing = if self.changing.as_ref() == Some(&name) { None } else { Some(name) };
            }
            Msg::To(name, folder) => {
                if let Some(row) = self.rows.iter_mut().find(|r| r.name == name) {
                    row.folder = folder;
                    row.by_hand = true;
                    row.suggested = false;
                    row.ticked = true;
                    self.suggested.remove(&name);
                }
                self.changing = None;
                self.asking = false;
            }
            Msg::Ask => self.asking = self.chosen() > 0,
            Msg::Cancel => self.asking = false,
            Msg::Apply => {
                if self.asking
                    && let Some(root) = self.root.clone()
                {
                    return self.apply(root);
                }
            }
            Msg::Undo => {
                if self.can_undo
                    && let Some(root) = self.root.clone()
                {
                    self.start();
                    return vec![Effect::Undo(root)];
                }
            }
            Msg::Forget(key) => {
                if self.learned.remove(&key).is_some() {
                    self.replan();
                    self.check_rows();
                    return vec![Effect::Forget(key)];
                }
            }
        }
        Vec::new()
    }
}
