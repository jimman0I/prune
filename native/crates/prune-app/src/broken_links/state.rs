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
    Tick(String),
    /// Tick the ones that are surely gone, and no others.
    Recommended,
    RemoveTicked,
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
    Say(Said),
}

#[derive(Debug, Default)]
pub struct BrokenLinks {
    /// `None` until it was first read.
    pub found: Option<Vec<Broken>>,
    pub error: Option<String>,
    /// Shortcuts the person wants left alone, as they are kept in the settings.
    pub ignored: Vec<String>,
    pub ticked: HashSet<String>,
    /// Being removed or changed.
    pub busy: HashSet<String>,
    /// Why the last change did not happen.
    pub problem: Option<String>,
    pub show_ignored: bool,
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

    fn ticked_shown(&self) -> Vec<String> {
        let ticked = self.shown().into_iter().filter(|b| self.ticked.contains(&b.path));
        ticked.map(|b| b.path.clone()).collect()
    }

    /// How many would be removed.
    pub fn chosen(&self) -> usize {
        self.ticked_shown().len()
    }

    /// Whether Recommended would change the ticks.
    pub fn advice_differs(&self) -> bool {
        self.shown().iter().any(|b| b.sure != self.ticked.contains(&b.path))
    }

    pub fn ignored_found(&self) -> Vec<&Broken> {
        self.all().iter().filter(|b| self.is_ignored(&b.path)).collect()
    }

    /// The screen with made-up shortcuts, for a look at it before it is added.
    pub fn preview() -> Self {
        BrokenLinks { found: Some(sample()), ..Self::default() }
    }

    /// The screen was opened.
    pub fn opened(&mut self) -> Vec<Effect> {
        if self.was_opened { Vec::new() } else { self.read() }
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
            self.ticked.retain(|t| !paths.iter().any(|p| same(p, t)));
        }
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Loaded(number, result) => {
                if number == self.reading {
                    match result {
                        Ok(found) => {
                            self.ticked.retain(|t| found.iter().any(|b| b.path == *t));
                            (self.found, self.error) = (Some(found.to_vec()), None);
                        }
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
            Msg::Tick(path) => {
                if !self.ticked.remove(&path) {
                    self.ticked.insert(path);
                }
                Vec::new()
            }
            Msg::Recommended => {
                self.ticked = self.shown().iter().filter(|b| b.sure).map(|b| b.path.clone()).collect();
                Vec::new()
            }
            Msg::RemoveTicked => {
                self.problem = None;
                let paths = self.take(self.ticked_shown());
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
        sure: true,
    })
    .to_vec()
}
