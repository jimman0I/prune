//! What the screen knows and what each message does to it.
use std::collections::HashSet;
use std::sync::Arc;

use prune_core::shortcuts::{Broken, Place};

/// What a removal took.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Gone {
    /// The Quarantine batch, so that it can be undone.
    pub batch: String,
    /// The shortcuts that left.
    pub went: Vec<String>,
    /// Why some stayed.
    pub kept: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Loaded(u64, Result<Arc<Vec<Broken>>, String>),
    Refresh,
    Remove(String),
    /// Every one that is not ignored.
    RemoveAll,
    Removed(Vec<String>, Result<Gone, String>),
    /// Point one at another program.
    Change(String),
    /// The batch that keeps the old one; `None` when no file was chosen.
    Changed(String, Result<Option<String>, String>),
    Ignore(String),
    Unignore(String),
    /// Show or hide the ignored ones.
    ShowIgnored,
    /// The screen with made-up shortcuts, to see it before switching it on.
    Preview,
    /// Switch the module on, from its preview.
    SwitchOn,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Said {
    Removed { count: usize, batch: String, kept: Option<String> },
    Changed { name: String, batch: String },
    Failed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    Read(u64),
    /// Into one Quarantine batch.
    Remove(Vec<String>),
    /// Ask for a file and point this shortcut at it.
    Pick(String),
    SaveIgnored(Vec<String>),
    SwitchOn,
    Say(Said),
}

#[derive(Debug, Default)]
pub struct BrokenLinks {
    /// `None` until it was first read.
    pub found: Option<Vec<Broken>>,
    pub error: Option<String>,
    /// Shortcuts the person wants left alone, as they are kept in the settings.
    pub ignored: Vec<String>,
    /// Being removed or changed.
    pub busy: HashSet<String>,
    /// Why the last change did not happen.
    pub problem: Option<String>,
    pub show_ignored: bool,
    /// Made-up shortcuts are showing: nothing is read or changed.
    pub sample: bool,
    reading: u64,
    was_opened: bool,
}

fn same(a: &str, b: &str) -> bool {
    a.to_lowercase() == b.to_lowercase()
}

impl BrokenLinks {
    fn all(&self) -> &[Broken] {
        self.found.as_deref().unwrap_or_default()
    }

    pub fn is_ignored(&self, path: &str) -> bool {
        self.ignored.iter().any(|i| same(i, path))
    }

    /// The ones to act on.
    pub fn shown(&self) -> Vec<&Broken> {
        self.all().iter().filter(|b| !self.is_ignored(&b.path)).collect()
    }

    pub fn ignored_found(&self) -> Vec<&Broken> {
        self.all().iter().filter(|b| self.is_ignored(&b.path)).collect()
    }

    /// The screen was opened.
    pub fn opened(&mut self) -> Vec<Effect> {
        if self.sample || self.was_opened { Vec::new() } else { self.read() }
    }

    /// The screen was left: a preview is put away.
    pub fn left(&mut self) {
        if self.sample {
            *self =
                BrokenLinks { reading: self.reading, ignored: std::mem::take(&mut self.ignored), ..Self::default() };
        }
    }

    fn read(&mut self) -> Vec<Effect> {
        self.was_opened = true;
        self.reading += 1;
        vec![Effect::Read(self.reading)]
    }

    /// Those of `paths` that can be asked for now; they are busy from here on.
    fn take(&mut self, paths: Vec<String>) -> Vec<String> {
        paths.into_iter().filter(|p| self.busy.insert(p.clone())).collect()
    }

    fn drop_rows(&mut self, paths: &[String]) {
        if let Some(found) = &mut self.found {
            found.retain(|b| !paths.iter().any(|p| same(p, &b.path)));
        }
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        if self.sample && !matches!(msg, Msg::ShowIgnored | Msg::Preview | Msg::SwitchOn) {
            return Vec::new();
        }
        match msg {
            Msg::Loaded(number, result) => {
                if number == self.reading {
                    match result {
                        Ok(found) => (self.found, self.error) = (Some(found.to_vec()), None),
                        Err(why) => self.error = Some(why),
                    }
                }
                Vec::new()
            }
            Msg::Refresh => {
                self.problem = None;
                self.read()
            }
            Msg::Remove(path) => {
                self.problem = None;
                let paths = self.take(vec![path]);
                if paths.is_empty() { Vec::new() } else { vec![Effect::Remove(paths)] }
            }
            Msg::RemoveAll => {
                self.problem = None;
                let all = self.shown().iter().map(|b| b.path.clone()).collect();
                let paths = self.take(all);
                if paths.is_empty() { Vec::new() } else { vec![Effect::Remove(paths)] }
            }
            Msg::Removed(asked, result) => {
                for path in &asked {
                    self.busy.remove(path);
                }
                match result {
                    Ok(gone) => {
                        self.drop_rows(&gone.went);
                        self.problem = gone.kept.clone();
                        let count = gone.went.len();
                        vec![Effect::Say(Said::Removed { count, batch: gone.batch, kept: gone.kept })]
                    }
                    Err(why) => self.failed(why),
                }
            }
            Msg::Change(path) => {
                self.problem = None;
                let paths = self.take(vec![path]);
                paths.into_iter().map(Effect::Pick).collect()
            }
            Msg::Changed(path, result) => {
                self.busy.remove(&path);
                match result {
                    Ok(Some(batch)) => {
                        let name = self.all().iter().find(|b| same(&b.path, &path)).map(|b| b.name.clone());
                        self.drop_rows(&[path]);
                        name.map(|name| Effect::Say(Said::Changed { name, batch })).into_iter().collect()
                    }
                    Ok(None) => Vec::new(),
                    Err(why) => self.failed(why),
                }
            }
            Msg::Ignore(path) => {
                if !self.is_ignored(&path) {
                    self.ignored.push(path);
                }
                vec![Effect::SaveIgnored(self.ignored.clone())]
            }
            Msg::Unignore(path) => {
                self.ignored.retain(|i| !same(i, &path));
                vec![Effect::SaveIgnored(self.ignored.clone())]
            }
            Msg::ShowIgnored => {
                self.show_ignored = !self.show_ignored;
                Vec::new()
            }
            Msg::SwitchOn => {
                // What shows from here on is the person's own.
                self.left();
                let mut effects = vec![Effect::SwitchOn];
                effects.extend(self.opened());
                effects
            }
            Msg::Preview => {
                let ignored = std::mem::take(&mut self.ignored);
                *self = BrokenLinks {
                    found: Some(sample()),
                    sample: true,
                    reading: self.reading,
                    ignored,
                    ..Self::default()
                };
                Vec::new()
            }
        }
    }

    fn failed(&mut self, why: String) -> Vec<Effect> {
        self.problem = Some(why.clone());
        vec![Effect::Say(Said::Failed(why))]
    }
}

/// Made-up shortcuts for the preview. No name is a real product's.
fn sample() -> Vec<Broken> {
    [
        ("Old Photo Editor", Place::Desktop, r"C:\Program Files\Old Photo Editor\editor.exe"),
        ("Sample Game", Place::StartMenu, r"D:\Games\Sample Game\game.exe"),
        ("Trial Player", Place::Taskbar, r"C:\Program Files\Trial Player\player.exe"),
    ]
    .map(|(name, place, target)| Broken {
        path: format!(r"C:\Sample\{name}.lnk"),
        name: name.into(),
        place,
        target: target.into(),
    })
    .to_vec()
}
