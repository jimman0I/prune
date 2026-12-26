//! What the Duplicates screen knows and what each message does to it (3.x
//! `Duplicates.jsx` and `lib/duplicateSelection.js`).
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use prune_core::clean::cancel::Cancel;
use prune_core::disk::duplicates::{Found, Group, Keep, select_for_removal};

use super::confirm::Confirm;
use super::fixture;

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Folder(String),
    Browse,
    Picked(Result<Option<String>, String>),
    /// Look through the folder that is written.
    Find,
    /// Look through this one.
    FindIn(String),
    Stop,
    Second(u64),
    Found(u64, Result<Arc<Found>, String>),
    Toggle(String),
    KeepOne(Keep),
    Clear,
    /// Ask whether to move the ticked copies.
    Ask,
    /// Said yes.
    MoveThem,
    Moved(Arc<Moved>),
    /// An Undo brought these Quarantine batches back.
    Restored(Vec<String>),
    Scrolled(f32),
}

/// How a move went.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Moved {
    /// Each file and the Quarantine batch it is in.
    pub moved: Vec<(String, String)>,
    pub failed: usize,
}

#[derive(Debug, Clone)]
pub enum Effect {
    Pick,
    Search {
        number: u64,
        folder: String,
        cancel: Cancel,
    },
    SecondLater(u64),
    /// Among the folders last looked through.
    Remember(String),
    ToTop,
    Ask(Confirm),
    Move(Vec<String>),
    /// This many copies were moved, into these batches.
    SayMoved(usize, Vec<String>),
    SayFailed(usize),
}

#[derive(Debug, Clone)]
pub struct Run {
    pub number: u64,
    pub cancel: Cancel,
    pub started_ms: u64,
}

#[derive(Debug, Default)]
pub struct Duplicates {
    pub folder: String,
    /// The folder of the last search, until it is stopped.
    pub searched: Option<String>,
    pub run: Option<Run>,
    pub stopped: bool,
    pub error: Option<String>,
    pub picking: bool,
    pub pick_error: Option<String>,
    /// What the search found, before anything was moved.
    whole: Option<Arc<Found>>,
    /// What is still there of it.
    pub found: Option<Found>,
    /// Files moved since, by the batch they are in.
    gone: HashMap<String, String>,
    pub selected: HashSet<String>,
    /// The extra copies in Downloads, the ones Prune would take; found once
    /// for each result (`advised`).
    pub recommended: HashSet<String>,
    pub advised: bool,
    pub moving: bool,
    pub scrolled: f32,
    pub now_ms: u64,
    last_number: u64,
}

impl Duplicates {
    /// A search of a made-up folder, for a look at the screen before it is added.
    pub fn preview() -> Self {
        let mut s = Duplicates::default();
        let _ = s.update(Msg::FindIn(fixture::FOLDER.into()), 0);
        if let Some(number) = s.run.as_ref().map(|r| r.number) {
            let _ = s.update(Msg::Found(number, Ok(Arc::new(fixture::found(false)))), 0);
        }
        s
    }

    pub fn searching(&self) -> bool {
        self.run.is_some()
    }

    pub fn groups(&self) -> &[Group] {
        self.found.as_ref().map_or(&[], |f| &f.groups)
    }

    /// Every copy of it is ticked: none would be left.
    pub fn emptied(&self, group: &Group) -> bool {
        group.files.iter().all(|f| self.selected.contains(&f.path))
    }

    pub fn emptied_count(&self) -> usize {
        self.groups().iter().filter(|g| self.emptied(g)).count()
    }

    pub fn selected_bytes(&self) -> u64 {
        let ticked = |g: &Group| g.files.iter().filter(|f| self.selected.contains(&f.path)).count() as u64;
        self.groups().iter().map(|g| g.size * ticked(g)).sum()
    }

    pub fn can_move(&self) -> bool {
        !self.selected.is_empty() && !self.moving && self.emptied_count() == 0
    }

    /// The folders last looked through are offered while there is nothing else
    /// on the page.
    pub fn offers_recent(&self) -> bool {
        self.searched.is_none() && !self.stopped && !self.searching()
    }

    pub fn elapsed_ms(&self) -> u64 {
        self.run.as_ref().map_or(0, |r| self.now_ms.saturating_sub(r.started_ms))
    }

    /// The paths ticked, in the order of the list.
    fn ticked(&self) -> Vec<String> {
        let files = self.groups().iter().flat_map(|g| &g.files);
        files.filter(|f| self.selected.contains(&f.path)).map(|f| f.path.clone()).collect()
    }

    /// What is left of the sets once the files that were moved are taken out. A
    /// file by itself is no duplicate.
    fn recount(&mut self) {
        let Some(whole) = &self.whole else { return };
        let gone: HashSet<&str> = self.gone.values().map(String::as_str).collect();
        let left = |g: &Group| {
            let files: Vec<_> = g.files.iter().filter(|f| !gone.contains(f.path.as_str())).cloned().collect();
            (files.len() > 1).then(|| Group { files, ..g.clone() })
        };
        let mut groups: Vec<Group> = whole.groups.iter().filter_map(left).collect();
        groups.sort_by_key(|g| std::cmp::Reverse(g.wasted()));
        self.found = Some(Found { groups, scanned: whole.scanned, truncated: whole.truncated });
        let files: HashSet<&str> = self.groups().iter().flat_map(|g| &g.files).map(|f| f.path.as_str()).collect();
        let kept: HashSet<String> = self.selected.iter().filter(|p| files.contains(p.as_str())).cloned().collect();
        self.selected = kept;
    }

    fn forget_results(&mut self) {
        (self.whole, self.found, self.error) = (None, None, None);
        self.gone.clear();
        self.selected.clear();
    }

    fn search(&mut self, folder: &str) -> Vec<Effect> {
        let folder = folder.trim().to_owned();
        if folder.is_empty() || self.searching() || self.moving {
            return Vec::new();
        }
        self.forget_results();
        self.stopped = false;
        self.pick_error = None;
        self.folder.clone_from(&folder);
        self.searched = Some(folder.clone());
        self.last_number += 1;
        self.scrolled = 0.0;
        let (number, cancel) = (self.last_number, Cancel::new());
        self.run = Some(Run { number, cancel: cancel.clone(), started_ms: self.now_ms });
        vec![
            Effect::Remember(folder.clone()),
            Effect::Search { number, folder, cancel },
            Effect::SecondLater(number),
            Effect::ToTop,
        ]
    }

    pub fn update(&mut self, msg: Msg, now_ms: u64) -> Vec<Effect> {
        self.now_ms = now_ms;
        match msg {
            Msg::Folder(folder) => self.folder = folder,
            Msg::Browse if !self.picking => {
                (self.picking, self.pick_error) = (true, None);
                return vec![Effect::Pick];
            }
            Msg::Browse => {}
            Msg::Picked(answer) => {
                self.picking = false;
                match answer {
                    Ok(Some(folder)) => self.folder = folder,
                    Ok(None) => {}
                    Err(why) => self.pick_error = Some(why),
                }
            }
            Msg::Find => return self.search(&self.folder.clone()),
            Msg::FindIn(folder) => return self.search(&folder),
            Msg::Stop => {
                if let Some(run) = self.run.take() {
                    run.cancel.cancel();
                    self.searched = None;
                    self.stopped = true;
                }
            }
            Msg::Second(number) => {
                if self.run.as_ref().is_some_and(|r| r.number == number) {
                    return vec![Effect::SecondLater(number)];
                }
            }
            Msg::Found(number, answer) => {
                if self.run.as_ref().is_none_or(|r| r.number != number) {
                    return Vec::new();
                }
                self.run = None;
                match answer {
                    Ok(found) => {
                        self.advised = false;
                        self.recommended.clear();
                        self.whole = Some(found);
                        self.recount();
                    }
                    Err(why) => self.error = Some(why),
                }
            }
            Msg::Toggle(path) => {
                if !self.moving && !self.selected.remove(&path) {
                    self.selected.insert(path);
                }
            }
            Msg::KeepOne(keep) if !self.moving => {
                self.selected = select_for_removal(self.groups(), keep).into_iter().collect();
            }
            Msg::Clear if !self.moving => self.selected.clear(),
            Msg::KeepOne(_) | Msg::Clear => {}
            Msg::Ask if self.can_move() => {
                return vec![Effect::Ask(Confirm { count: self.selected.len(), bytes: self.selected_bytes() })];
            }
            Msg::MoveThem if self.can_move() => {
                self.moving = true;
                return vec![Effect::Move(self.ticked())];
            }
            Msg::Ask | Msg::MoveThem => {}
            Msg::Moved(how) => {
                self.moving = false;
                self.selected.clear();
                let batches: Vec<String> = how.moved.iter().map(|(_, batch)| batch.clone()).collect();
                self.gone.extend(how.moved.iter().map(|(path, batch)| (batch.clone(), path.clone())));
                self.recount();
                let mut effects = Vec::new();
                if !batches.is_empty() {
                    effects.push(Effect::SayMoved(batches.len(), batches));
                }
                if how.failed > 0 {
                    effects.push(Effect::SayFailed(how.failed));
                }
                return effects;
            }
            Msg::Restored(batches) => {
                let before = self.gone.len();
                self.gone.retain(|batch, _| !batches.contains(batch));
                if self.gone.len() != before {
                    self.recount();
                }
            }
            Msg::Scrolled(y) => self.scrolled = y,
        }
        Vec::new()
    }
}
