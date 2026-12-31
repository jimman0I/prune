//! The optional local model: fetching it, and asking it about the files the
//! rules cannot place. It only ever picks one of the folders shown, and what it
//! picks is a row to tick, never a move.
use std::collections::BTreeSet;

use prune_core::clean::cancel::Cancel;
use prune_core::local_model::{Model, SMALL, Unfit};
use prune_core::organizer::{self, By, Folder, Found, MOST};

use super::state::{Effect, Organizer, Row};

/// What this PC can do, and what is on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pc {
    pub installed: Option<&'static Model>,
    pub fits: Result<Vec<&'static Model>, Unfit>,
    /// The folders already inside the one being sorted.
    pub folders: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Step {
    #[default]
    Idle,
    Downloading(u8),
    Thinking {
        done: usize,
        total: usize,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Looked(Pc),
    Get(&'static Model),
    Percent(u64, u8),
    Got(u64, Result<(), String>),
    Stop,
    Remove,
    /// Turns a folder on or off for suggestions.
    Folder(String),
    Suggest,
    /// The file, and the folder picked for it, if any.
    Suggested(u64, String, Option<String>),
    Thought(u64, Result<(), String>),
}

#[derive(Debug, Default)]
pub struct Assist {
    /// `None` while still looking.
    pub pc: Option<Pc>,
    pub step: Step,
    pub off: BTreeSet<String>,
    pub failed: Option<String>,
    /// How many suggestions the last asking made.
    pub found: Option<usize>,
    pub cancel: Cancel,
    run: u64,
}

impl Assist {
    /// The piece of work that answers are being waited for.
    pub(super) fn run(&self) -> u64 {
        self.run
    }

    pub(super) fn preview() -> Assist {
        let pc = Pc { installed: None, fits: Ok(vec![&SMALL]), folders: Vec::new() };
        Assist { pc: Some(pc), ..Assist::default() }
    }

    /// A fresh piece of work: answers to the earlier one no longer count.
    pub(super) fn begin(&mut self, step: Step) -> u64 {
        self.step = step;
        self.failed = None;
        self.cancel = Cancel::new();
        self.run += 1;
        self.run
    }

    pub(crate) fn stop(&mut self) {
        self.cancel.cancel();
        self.step = Step::Idle;
        self.run += 1;
    }
}

impl Organizer {
    /// The folders a suggestion can name: the kinds, and what is already here.
    pub fn model_folders(&self) -> Vec<String> {
        let mut out = self.folder_names();
        for folder in self.assist.pc.iter().flat_map(|pc| &pc.folders) {
            if !out.iter().any(|f| f.eq_ignore_ascii_case(folder)) {
                out.push(folder.clone());
            }
        }
        out
    }

    /// The files worth asking about: those no rule places, and the plain
    /// documents, which the rules only know to be documents.
    fn to_ask(&self) -> Vec<Found> {
        let unsure = |f: &&Found| matches!(organizer::kind(&f.name), None | Some(Folder::Documents));
        self.files().iter().filter(unsure).take(MOST).cloned().collect()
    }

    /// Lays one suggestion over the rows; `false` when it changes nothing.
    pub(super) fn lay_suggestion(&mut self, name: &str, folder: &str) -> bool {
        if let Some(row) = self.rows.iter_mut().find(|r| r.name == name) {
            if row.by_hand || row.folder == folder {
                return false;
            }
            row.folder = folder.to_owned();
            row.suggested = true;
            // To be looked at again.
            row.ticked = false;
        } else if self.files().iter().any(|f| f.name == name) {
            self.rows.push(Row::suggested(name, folder));
        } else {
            return false;
        }
        self.asking = false;
        true
    }

    pub(super) fn model_update(&mut self, msg: Msg) -> Vec<Effect> {
        let idle = self.assist.step == Step::Idle;
        let current = self.assist.run;
        match msg {
            Msg::Looked(pc) => self.assist.pc = Some(pc),
            Msg::Get(model) => {
                if idle {
                    let run = self.assist.begin(Step::Downloading(0));
                    return vec![Effect::Download(model, run)];
                }
            }
            Msg::Percent(run, percent) => {
                if run == current && matches!(self.assist.step, Step::Downloading(_)) {
                    self.assist.step = Step::Downloading(percent);
                }
            }
            Msg::Got(run, done) => {
                if run == current {
                    self.assist.step = Step::Idle;
                    self.assist.failed = done.err();
                    return vec![Effect::CheckPc];
                }
            }
            Msg::Stop => self.assist.stop(),
            Msg::Remove => {
                if idle {
                    self.assist.found = None;
                    return vec![Effect::RemoveModel];
                }
            }
            Msg::Folder(folder) => {
                if !self.assist.off.remove(&folder) {
                    self.assist.off.insert(folder);
                }
            }
            Msg::Suggest => {
                let installed = self.assist.pc.as_ref().and_then(|pc| pc.installed);
                let (Some(model), true, false, By::Type) = (installed, idle, self.busy, self.by) else {
                    return Vec::new();
                };
                let files = self.to_ask();
                let mut folders = self.model_folders();
                folders.retain(|f| !self.assist.off.contains(f));
                if files.is_empty() || folders.is_empty() {
                    self.assist.found = Some(0);
                    return Vec::new();
                }
                self.assist.found = Some(0);
                let run = self.assist.begin(Step::Thinking { done: 0, total: files.len() });
                return vec![Effect::Think { model, files, folders, run }];
            }
            Msg::Suggested(run, name, folder) => {
                if run != current {
                    return Vec::new();
                }
                if let Step::Thinking { done, total } = self.assist.step {
                    self.assist.step = Step::Thinking { done: done + 1, total };
                }
                if let Some(folder) = folder
                    && self.by == By::Type
                    && self.lay_suggestion(&name, &folder)
                {
                    self.suggested.insert(name, folder);
                    self.assist.found = Some(self.assist.found.unwrap_or(0) + 1);
                }
            }
            Msg::Thought(run, done) => {
                if run == current {
                    self.assist.step = Step::Idle;
                    self.assist.failed = done.err();
                }
            }
        }
        Vec::new()
    }
}
