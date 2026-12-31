//! Check my folders: the six folders in one report, what Prune would move, and
//! one button that does it. Nothing is read or moved here: this decides what to
//! ask for.
use std::path::PathBuf;
use std::sync::Arc;

use prune_core::clean::cancel::Cancel;
use prune_core::disk::duplicates::{Copy as Candidate, Group};
use prune_core::organizer::{self, Done, Folder, Found, MOST, Move};
use prune_core::organizer_check::{self, Report};

use super::model::Step;
use super::state::{Effect, Organizer};

/// What a look at the six folders found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Seen {
    pub report: Report,
    /// The folders already inside each of them, in the report's order.
    pub subfolders: Vec<Vec<String>>,
    pub can_undo: bool,
    /// Set for a picked cloud folder.
    pub cloud: Option<CloudNote>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CloudNote {
    /// The service's app is running, so the moves are carried over now.
    pub running: bool,
}

/// One file and where it would go.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// Which of the report's folders it lies in.
    pub folder: usize,
    pub name: String,
    pub to: String,
    pub ticked: bool,
    /// The model's idea, not a rule's.
    pub suggested: bool,
    /// The person chose the folder.
    by_hand: bool,
}

/// What the model is asked about one folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Job {
    pub folder: usize,
    /// The folder's own name.
    pub within: String,
    pub files: Vec<Found>,
    pub folders: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Start,
    Looked(u64, Result<Arc<Seen>, String>),
    /// Files compared, and how many there are to compare.
    Comparing(u64, usize, usize),
    Compared(u64, Arc<Vec<Group>>),
    StopComparing,
    Tick(usize),
    /// Tick the moves the rules made, not the model's ideas.
    Recommended,
    /// Show the folders a file can go to.
    Change(usize),
    To(usize, String),
    Ask,
    Cancel,
    Apply,
    Done(Result<Done, String>),
    Undo,
    Undone(Result<Done, String>),
    ShowDuplicates,
    ShowInstallers,
    AskModel,
    /// "Cloud folders": ask for one.
    Cloud,
    CloudPicked(Option<String>),
    /// The folder and file, and the folder picked for it, if any.
    Suggested(u64, usize, String, Option<String>),
}

#[derive(Debug, Default)]
pub struct Check {
    pub looking: bool,
    pub seen: Option<Arc<Seen>>,
    pub moves: Vec<Line>,
    /// Files compared so far, and of how many.
    pub comparing: Option<(usize, usize)>,
    /// Sets of duplicates, and what their extra copies take.
    pub copies: Option<(usize, u64)>,
    pub asking: bool,
    pub changing: Option<usize>,
    /// What the last move or undo came to; `true` for an undo.
    pub last: Option<(bool, Done)>,
    pub failed: Option<String>,
    /// How many ideas the last asking of the model had.
    pub ideas: Option<usize>,
    pub cancel: Cancel,
    run: u64,
    /// The cloud folder that was picked, if that is what is looked at.
    picked: Option<PathBuf>,
}

impl Check {
    /// The look that answers are being waited for.
    pub fn run(&self) -> u64 {
        self.run
    }

    pub fn chosen(&self) -> usize {
        self.moves.iter().filter(|m| m.ticked).count()
    }

    /// Everything of the look before is put away, but for what it did.
    pub(super) fn clear(&mut self) {
        self.cancel.cancel();
        self.looking = false;
        self.seen = None;
        self.moves.clear();
        self.comparing = None;
        self.copies = None;
        self.asking = false;
        self.changing = None;
        self.failed = None;
        self.ideas = None;
        self.run += 1;
    }
}

impl Organizer {
    /// Looks at the six folders, or again at the picked one.
    fn check_start(&mut self) -> Vec<Effect> {
        self.check.clear();
        self.check.cancel = Cancel::new();
        self.check.looking = true;
        match &self.check.picked {
            Some(root) => vec![Effect::LookCloud(self.check.run, root.clone())],
            None => vec![Effect::CheckFolders(self.check.run)],
        }
    }

    /// The rows of a report, all ticked: they are what the rules recommend.
    pub(super) fn check_rows(&mut self) {
        let Some(seen) = self.check.seen.clone() else { return };
        let names = |f: Folder| self.name_of(f);
        let moves = seen.report.folders.iter().enumerate().flat_map(|(at, one)| {
            let planned = organizer_check::planned(one, &names, &self.learned);
            planned.into_iter().map(move |m| Line {
                folder: at,
                name: m.name,
                to: m.folder,
                ticked: true,
                suggested: false,
                by_hand: false,
            })
        });
        self.check.moves = moves.collect();
        self.check.changing = None;
        self.check.asking = false;
    }

    /// The folders a file of the report can be sent to.
    pub fn check_choices(&self, line: &Line) -> Vec<String> {
        let mut out = self.folder_names();
        let inside = self.check.seen.iter().flat_map(|s| s.subfolders.get(line.folder)).flatten();
        for folder in inside.chain([&line.to]) {
            if !out.iter().any(|f| f.eq_ignore_ascii_case(folder)) {
                out.push(folder.clone());
            }
        }
        out
    }

    fn check_apply(&mut self) -> Vec<Effect> {
        let Some(seen) = self.check.seen.clone() else { return Vec::new() };
        let mut effects = Vec::new();
        let mut folders: Vec<(PathBuf, Vec<Move>)> = Vec::new();
        for line in self.check.moves.clone().iter().filter(|m| m.ticked) {
            if line.by_hand {
                let key = organizer::learn_key(&line.name);
                if self.learned.get(&key) != Some(&line.to) {
                    self.learned.insert(key.clone(), line.to.clone());
                    effects.push(Effect::Learn(key, line.to.clone()));
                }
            }
            let Some(one) = seen.report.folders.get(line.folder) else { continue };
            let one_move = Move { name: line.name.clone(), folder: line.to.clone() };
            match folders.iter_mut().find(|(root, _)| *root == one.root) {
                Some((_, moves)) => moves.push(one_move),
                None => folders.push((one.root.clone(), vec![one_move])),
            }
        }
        if !folders.is_empty() {
            self.busy = true;
            self.check.asking = false;
            self.check.last = None;
            effects.push(Effect::MoveAll(folders));
        }
        effects
    }

    /// The files have moved, one way or the other: look again.
    fn check_moved(&mut self, undo: bool, result: Result<Done, String>) -> Vec<Effect> {
        self.busy = false;
        let done = match result {
            Ok(done) => done,
            Err(why) => {
                self.check.failed = Some(why);
                return Vec::new();
            }
        };
        self.can_undo = if undo { !done.failed.is_empty() } else { self.can_undo || done.moved > 0 };
        self.check.last = Some((undo, done));
        let mut effects = self.check_start();
        // The one folder's list may name files that are elsewhere now.
        if let Some(root) = self.root.clone() {
            effects.extend(self.show(root));
        }
        effects
    }

    fn check_ask_model(&mut self) -> Vec<Effect> {
        let installed = self.assist.pc.as_ref().and_then(|pc| pc.installed);
        let (Some(model), true, false) = (installed, self.assist.step == Step::Idle, self.busy) else {
            return Vec::new();
        };
        let Some(seen) = self.check.seen.clone() else { return Vec::new() };
        let mut jobs = Vec::new();
        for (at, one) in seen.report.folders.iter().enumerate() {
            if one.refused.is_some() {
                continue;
            }
            let unsure = |f: &&Found| matches!(organizer::kind(&f.name), None | Some(Folder::Documents));
            let files: Vec<Found> = one.loose.iter().filter(unsure).take(MOST).cloned().collect();
            let mut folders = self.folder_names();
            for inside in seen.subfolders.get(at).into_iter().flatten() {
                if !folders.iter().any(|f| f.eq_ignore_ascii_case(inside)) {
                    folders.push(inside.clone());
                }
            }
            folders.retain(|f| !self.assist.off.contains(f));
            let within = one.root.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            if !files.is_empty() && !folders.is_empty() {
                jobs.push(Job { folder: at, within, files, folders });
            }
        }
        self.check.ideas = Some(0);
        if jobs.is_empty() {
            return Vec::new();
        }
        let total = jobs.iter().map(|j| j.files.len()).sum();
        let run = self.assist.begin(Step::Thinking { done: 0, total });
        vec![Effect::ThinkAll { model, jobs, run }]
    }

    /// The model's idea for one file: a row to tick, never a move.
    fn check_suggested(&mut self, run: u64, at: usize, name: String, to: Option<String>) {
        if run != self.assist.run() {
            return;
        }
        if let Step::Thinking { done, total } = self.assist.step {
            self.assist.step = Step::Thinking { done: done + 1, total };
        }
        let Some(to) = to else { return };
        let Some(one) = self.check.seen.as_ref().and_then(|s| s.report.folders.get(at)) else { return };
        // Where it already is.
        if one.which.own().is_some_and(|own| self.name_of(own) == to) {
            return;
        }
        let there = one.loose.iter().any(|f| f.name == name);
        if let Some(line) = self.check.moves.iter_mut().find(|m| m.folder == at && m.name == name) {
            if line.by_hand || line.to == to {
                return;
            }
            line.to = to;
            line.suggested = true;
            line.ticked = false;
        } else if there {
            let line = Line { folder: at, name, to, ticked: false, suggested: true, by_hand: false };
            self.check.moves.push(line);
        } else {
            return;
        }
        self.check.asking = false;
        self.check.ideas = Some(self.check.ideas.unwrap_or(0) + 1);
    }

    pub(super) fn check_update(&mut self, msg: Msg) -> Vec<Effect> {
        let current = self.check.run;
        match msg {
            Msg::Looked(run, result) => {
                if run != current {
                    return Vec::new();
                }
                self.check.looking = false;
                let seen = match result {
                    Ok(seen) => seen,
                    Err(why) => {
                        self.check.failed = Some(why);
                        return Vec::new();
                    }
                };
                self.can_undo = seen.can_undo;
                let files: Vec<Candidate> = seen.report.compare.clone();
                self.check.seen = Some(seen);
                self.check_rows();
                if files.is_empty() {
                    self.check.copies = Some((0, 0));
                } else {
                    self.check.comparing = Some((0, 0));
                    return vec![Effect::Compare(files, run)];
                }
            }
            Msg::Comparing(run, done, of) => {
                if run == current && self.check.comparing.is_some() {
                    self.check.comparing = Some((done, of));
                }
            }
            Msg::Compared(run, groups) => {
                if run == current && self.check.comparing.take().is_some() {
                    let wasted = groups.iter().map(Group::wasted).sum();
                    self.check.copies = Some((groups.len(), wasted));
                }
            }
            Msg::StopComparing => {
                self.check.cancel.cancel();
                self.check.comparing = None;
            }
            Msg::Suggested(run, at, name, to) => self.check_suggested(run, at, name, to),
            Msg::Done(result) => return self.check_moved(false, result),
            Msg::Undone(result) => return self.check_moved(true, result),
            // Undo does not wait for the look after a move.
            Msg::Undo => {
                if self.can_undo && !self.busy {
                    self.busy = true;
                    self.check.asking = false;
                    self.check.last = None;
                    return vec![Effect::UndoAll];
                }
            }
            // Everything below waits while files are being looked at or moved.
            _ if self.busy || self.check.looking => {}
            Msg::Cloud => return vec![Effect::PickCloud],
            Msg::CloudPicked(path) => {
                if let Some(path) = path {
                    self.check.picked = Some(PathBuf::from(path));
                    self.check.last = None;
                    return self.check_start();
                }
            }
            Msg::Start => {
                self.check.picked = None;
                let mut effects = self.check_start();
                self.check.last = None;
                effects.push(Effect::CheckPc);
                return effects;
            }
            Msg::Recommended => {
                self.check.moves.iter_mut().for_each(|m| m.ticked = !m.suggested);
                self.check.asking = false;
            }
            Msg::Tick(at) => {
                if let Some(line) = self.check.moves.get_mut(at) {
                    line.ticked = !line.ticked;
                    self.check.asking = false;
                }
            }
            Msg::Change(at) => {
                self.check.changing = if self.check.changing == Some(at) { None } else { Some(at) };
            }
            Msg::To(at, to) => {
                if let Some(line) = self.check.moves.get_mut(at) {
                    line.to = to;
                    line.by_hand = true;
                    line.suggested = false;
                    line.ticked = true;
                }
                self.check.changing = None;
                self.check.asking = false;
            }
            Msg::Ask => self.check.asking = self.check.chosen() > 0,
            Msg::Cancel => self.check.asking = false,
            Msg::Apply => {
                if self.check.asking {
                    return self.check_apply();
                }
            }
            Msg::ShowDuplicates => return vec![Effect::ShowDuplicates],
            Msg::ShowInstallers => {
                let at = self.check.seen.as_ref().and_then(|s| s.report.installers.at.clone());
                return at.into_iter().map(Effect::OpenFolder).collect();
            }
            Msg::AskModel => return self.check_ask_model(),
        }
        Vec::new()
    }
}
