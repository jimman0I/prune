//! What the Startup screen knows and what each message does to it.
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use iced::Point;
use iced::widget::image;
use prune_core::programs::icons::IconImage;
use prune_core::startup::careful::{Careful, careful};
use prune_core::startup::export::Format;
use prune_core::startup::model::{
    Action, Batch, Counts, Group, Item, broken_batch, counts, disabled_batch, filter, group, removal,
};
use prune_core::uninstall::elevate::Elevation;

use super::menu::{Choice, Menu};
use crate::applications::RowMove;
use crate::applications::widgets::IconHandle;

/// Entries that are taken away in one go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    /// Their program is gone.
    Broken,
    /// Switched off.
    Disabled,
}

/// What a removal took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Taken {
    One { id: String, name: String },
    All { which: Which, count: usize },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Loaded(u64, Result<Arc<Vec<Item>>, String>),
    Icons(Arc<HashMap<String, IconImage>>),
    /// Read the list again.
    Refresh,
    Search(String),
    Toggle(String),
    /// Off without the question, which was answered.
    TurnOff(String),
    Toggled(String, Result<(), Elevation>),
    /// Show or hide the whole of this entry's launch path.
    Path(String),
    Copy(String),
    Remove(String),
    RemoveAll(Which),
    /// The Quarantine batch it is in, or why it is still there.
    Removed(Taken, Result<Option<String>, String>),
    /// The "…" of an entry, or a right-click on it.
    Menu(String),
    ExportMenu,
    RightPressed(Point),
    MenuKey(RowMove),
    MenuEnter,
    CloseMenu,
    Nothing,
    Choose(Choice),
    /// An entry was started (or ended).
    Processed {
        name: String,
        run: bool,
        result: Result<(), Elevation>,
    },
    /// Something that says nothing when it works.
    Done(Result<(), String>),
    Add,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    Copied,
    Started(String),
    Ended(String),
    Failed(String),
    Removed(Taken, Option<String>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Read(u64),
    /// Once what was started or ended has had time to show.
    ReadSoon,
    LoadIcons(Arc<Vec<Item>>),
    Switch {
        id: String,
        enabled: bool,
    },
    /// An entry the person may miss: asked about first.
    AskToTurnOff {
        id: String,
        name: String,
        why: Careful,
    },
    Process {
        id: String,
        name: String,
        run: bool,
    },
    OpenLocation(Box<Item>),
    OpenFolder(Box<Item>),
    Copy(String),
    Remove(Taken, Batch),
    Export(Format),
    AskToAdd,
    Say(Said),
}

#[derive(Debug, Default)]
pub struct Startup {
    /// `None` until it was first read.
    pub items: Option<Vec<Item>>,
    pub error: Option<String>,
    pub icons: HashMap<String, IconHandle>,
    pub query: String,
    /// Entries being switched, and to what: shown at once, before Windows has it.
    pub pending: HashMap<String, bool>,
    /// Why an entry could not be switched.
    pub errors: HashMap<String, String>,
    /// The last of those, for a screen reader.
    pub problem: Option<String>,
    pub removing: HashSet<String>,
    pub removing_all: Option<Which>,
    /// Entries whose whole launch path is showing.
    pub paths: HashSet<String>,
    pub menu: Option<Menu>,
    /// Where the pointer last pressed, in the window: the app keeps it.
    pub pointer: Point,
    /// The entries whose pictures were asked for.
    pictured: HashSet<String>,
    reading: u64,
    was_opened: bool,
}

impl Startup {
    pub fn list(&self) -> &[Item] {
        self.items.as_deref().unwrap_or_default()
    }

    fn item(&self, id: &str) -> Option<&Item> {
        self.list().iter().find(|i| i.id == id)
    }

    /// The entries the search leaves, by their place in the list.
    pub fn shown(&self) -> Vec<usize> {
        filter(self.list(), &self.query)
    }

    pub fn groups(&self) -> Vec<Group> {
        group(self.list(), &self.shown())
    }

    pub fn counts(&self) -> Counts {
        counts(self.list())
    }

    pub fn batch(&self, which: Which) -> Batch {
        match which {
            Which::Broken => broken_batch(self.list()),
            Which::Disabled => disabled_batch(self.list()),
        }
    }

    /// The number of the reading an answer is waited for.
    pub fn reading(&self) -> u64 {
        self.reading
    }

    /// The screen was opened: what it shows is read again behind it.
    /// The list was asked for, so it is here or on its way.
    pub fn asked(&self) -> bool {
        self.was_opened
    }

    pub fn opened(&mut self) -> Vec<Effect> {
        self.was_opened = true;
        self.read()
    }

    fn read(&mut self) -> Vec<Effect> {
        self.reading += 1;
        vec![Effect::Read(self.reading)]
    }

    /// Something elsewhere may have changed the list.
    pub fn changed(&mut self) -> Vec<Effect> {
        if self.was_opened { self.read() } else { Vec::new() }
    }

    fn set(&mut self, id: &str, enabled: bool) {
        if let Some(item) = self.items.iter_mut().flatten().find(|i| i.id == id) {
            item.enabled = enabled;
        }
    }

    fn loaded(&mut self, items: &[Item]) -> Vec<Effect> {
        self.error = None;
        self.items = Some(items.to_vec());
        for (id, enabled) in self.pending.clone() {
            self.set(&id, enabled);
        }
        let there: HashSet<&str> = items.iter().map(|i| i.id.as_str()).collect();
        self.paths.retain(|id| there.contains(id.as_str()));
        self.errors.retain(|id, _| there.contains(id.as_str()));
        if self.menu.as_ref().and_then(|m| m.id.as_deref()).is_some_and(|id| !there.contains(id)) {
            self.menu = None;
        }
        let new: Vec<Item> = items.iter().filter(|i| !self.pictured.contains(&i.id)).cloned().collect();
        self.pictured.extend(new.iter().map(|i| i.id.clone()));
        if new.is_empty() { Vec::new() } else { vec![Effect::LoadIcons(Arc::new(new))] }
    }

    fn toggle(&mut self, id: String, asked: bool) -> Vec<Effect> {
        let Some(item) = self.item(&id).filter(|i| i.note.is_none() && !self.pending.contains_key(&i.id)) else {
            return Vec::new();
        };
        let enabled = !item.enabled;
        if asked && enabled {
            return Vec::new();
        }
        if let Some(why) = careful(item).filter(|_| !enabled && !asked) {
            return vec![Effect::AskToTurnOff { name: item.name.clone(), id, why }];
        }
        self.errors.remove(&id);
        self.pending.insert(id.clone(), enabled);
        self.set(&id, enabled);
        vec![Effect::Switch { id, enabled }]
    }

    fn toggled(&mut self, id: &str, result: Result<(), Elevation>) -> Vec<Effect> {
        let Some(wanted) = self.pending.remove(id) else { return Vec::new() };
        if let Err(why) = result {
            self.set(id, !wanted);
            // A declined prompt is an answer, not a problem.
            if let Elevation::Failed(words) = why {
                let name = self.item(id).map(|i| i.name.clone()).unwrap_or_default();
                self.problem = Some(format!("{name}: {words}"));
                self.errors.insert(id.to_owned(), words);
            }
        }
        self.read()
    }

    fn remove(&mut self, id: String) -> Vec<Effect> {
        if self.removing.contains(&id) {
            return Vec::new();
        }
        let Some((name, batch)) = self.item(&id).and_then(|i| Some((i.name.clone(), removal(i)?))) else {
            return Vec::new();
        };
        self.removing.insert(id.clone());
        vec![Effect::Remove(Taken::One { id, name }, batch)]
    }

    fn removed(&mut self, taken: Taken, result: Result<Option<String>, String>) -> Vec<Effect> {
        match &taken {
            Taken::One { id, .. } => {
                self.removing.remove(id);
            }
            Taken::All { .. } => self.removing_all = None,
        }
        let said = match result {
            Ok(batch) => Said::Removed(taken, batch),
            Err(why) => Said::Failed(why),
        };
        let mut effects = self.read();
        effects.push(Effect::Say(said));
        effects
    }

    fn choose(&mut self, choice: Choice) -> Vec<Effect> {
        let Some(menu) = self.menu.take() else { return Vec::new() };
        let action = match choice {
            Choice::Save(format) => return vec![Effect::Export(format)],
            Choice::Do(action) => action,
        };
        let Some(item) = menu.id.as_deref().and_then(|id| self.item(id)).cloned() else { return Vec::new() };
        vec![match action {
            Action::Run | Action::End => Effect::Process { id: item.id, name: item.name, run: action == Action::Run },
            Action::Location => Effect::OpenLocation(Box::new(item)),
            Action::Folder => Effect::OpenFolder(Box::new(item)),
            Action::Copy => return self.copy(&item.id),
            Action::Remove => return self.remove(item.id),
        }]
    }

    fn copy(&self, id: &str) -> Vec<Effect> {
        let command = self.item(id).map(|i| i.command.clone());
        command.map(|c| vec![Effect::Copy(c), Effect::Say(Said::Copied)]).unwrap_or_default()
    }

    /// `export_name` is what the menu of file kinds is called.
    pub fn update(&mut self, msg: Msg, export_name: impl FnOnce() -> String) -> Vec<Effect> {
        match msg {
            Msg::Loaded(number, answer) if number == self.reading => match answer {
                Ok(items) => return self.loaded(&items),
                Err(why) => self.error = Some(why),
            },
            // An earlier reading: a later one is on its way.
            Msg::Loaded(..) => {}
            Msg::Icons(icons) => {
                for (id, i) in icons.iter() {
                    let handle = image::Handle::from_rgba(i.width, i.height, i.rgba.clone());
                    self.icons.insert(id.clone(), IconHandle::Raster(handle));
                }
            }
            Msg::Refresh => return self.changed(),
            Msg::Search(query) => self.query = query,
            Msg::Toggle(id) => return self.toggle(id, false),
            Msg::TurnOff(id) => return self.toggle(id, true),
            Msg::Toggled(id, result) => return self.toggled(&id, result),
            Msg::Path(id) => {
                if !self.paths.remove(&id) {
                    self.paths.insert(id);
                }
            }
            Msg::Copy(id) => return self.copy(&id),
            Msg::Remove(id) => return self.remove(id),
            Msg::RemoveAll(which) => {
                let batch = self.batch(which);
                if self.removing_all.is_none() && !batch.ids.is_empty() {
                    self.removing_all = Some(which);
                    return vec![Effect::Remove(Taken::All { which, count: batch.ids.len() }, batch)];
                }
            }
            Msg::Removed(taken, result) => return self.removed(taken, result),
            Msg::Menu(id) => self.menu = self.item(&id).map(|i| Menu::of(i, self.pointer)),
            Msg::ExportMenu => self.menu = Some(Menu::export(export_name(), self.pointer)),
            // It comes beside the row's own message, before it or after.
            Msg::RightPressed(at) => {
                self.pointer = at;
                if let Some(menu) = &mut self.menu {
                    menu.at = at;
                }
            }
            Msg::MenuKey(to) => {
                if let Some(menu) = &mut self.menu {
                    menu.step(to);
                }
            }
            Msg::MenuEnter => {
                if let Some(choice) = self.menu.as_ref().and_then(Menu::chosen) {
                    return self.choose(choice);
                }
            }
            Msg::CloseMenu => self.menu = None,
            Msg::Nothing => {}
            Msg::Choose(choice) => return self.choose(choice),
            Msg::Processed { name, run, result } => {
                let said = match result {
                    Ok(()) if run => Some(Said::Started(name)),
                    Ok(()) => Some(Said::Ended(name)),
                    Err(Elevation::Failed(why)) => Some(Said::Failed(why)),
                    Err(Elevation::Cancelled) => None,
                };
                let mut effects = vec![Effect::ReadSoon];
                effects.extend(said.map(Effect::Say));
                return effects;
            }
            Msg::Done(Ok(())) => {}
            Msg::Done(Err(why)) => return vec![Effect::Say(Said::Failed(why))],
            Msg::Add => return vec![Effect::AskToAdd],
        }
        Vec::new()
    }
}
