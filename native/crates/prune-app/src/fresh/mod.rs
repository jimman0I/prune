//! The Fresh PC setup module: tick boxes for a few Windows settings and the
//! preinstalled apps, nothing ticked for anyone, a review before anything
//! happens and a restore point made first.
pub mod access;
pub mod page;
mod words;

use prune_core::fresh_setup::{Extra, Journal, TWEAKS};
use prune_core::relaunch::RestartOutcome;
use prune_core::uninstall::restore_point::Guard;

use crate::admin_restart::AdminRestart;

/// The setting the notes for undoing are kept under.
pub const JOURNAL: &str = "freshSetupJournal";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Step {
    #[default]
    Choose,
    Review,
    Working,
    /// No restore point, and why; waits to be told to go on.
    NoPoint(String),
}

#[derive(Debug, Clone)]
pub enum Msg {
    /// Which tweaks are already so, and which of the apps are here.
    Looked {
        done: Vec<String>,
        extras: Vec<Extra>,
    },
    Tick(&'static str),
    TickApp(String),
    Review,
    Back,
    Apply {
        elevated: bool,
    },
    ApplyAnyway,
    Point(Guard),
    Done {
        journal: Journal,
        failed: Vec<String>,
    },
    Undo(&'static str),
    Restart,
    Restarted(RestartOutcome),
}

#[derive(Debug, Clone)]
pub enum Effect {
    Look,
    Point,
    Apply { tweaks: Vec<String>, apps: Vec<String>, journal: Journal },
    Undo { id: String, journal: Journal },
    Save,
    RestartAdmin,
    Quit,
}

#[derive(Debug, Default)]
pub struct Fresh {
    pub step: Step,
    pub done: Vec<String>,
    /// `None` while still looking.
    pub extras: Option<Vec<Extra>>,
    pub ticked: Vec<String>,
    /// Full names of the apps ticked.
    pub apps: Vec<String>,
    pub journal: Journal,
    /// What could not be done, from the last time.
    pub failed: Vec<String>,
    pub restart: AdminRestart,
}

fn flip(list: &mut Vec<String>, item: String) {
    match list.iter().position(|i| *i == item) {
        Some(at) => drop(list.remove(at)),
        None => list.push(item),
    }
}

impl Fresh {
    /// What a look at it from More features shows.
    pub fn preview() -> Fresh {
        let extra = |name: &str| Extra { full_name: name.to_owned(), name: name.to_owned() };
        Fresh {
            done: vec!["hidden".into()],
            extras: Some(vec![extra("News"), extra("Solitaire Collection")]),
            ..Fresh::default()
        }
    }

    /// Ticked, in the order shown.
    fn chosen(&self) -> Vec<String> {
        TWEAKS.iter().filter(|t| self.ticked.iter().any(|i| i == t.id)).map(|t| t.id.to_owned()).collect()
    }

    fn apply(&mut self) -> Vec<Effect> {
        self.step = Step::Working;
        let (tweaks, apps) = (self.chosen(), self.apps.clone());
        vec![Effect::Apply { tweaks, apps, journal: self.journal.clone() }]
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        let choosing = self.step == Step::Choose;
        match msg {
            Msg::Looked { done, extras } => {
                self.apps.retain(|a| extras.iter().any(|e| e.full_name == *a));
                self.ticked.retain(|t| !done.contains(t));
                self.done = done;
                self.extras = Some(extras);
            }
            Msg::Tick(id) if choosing && !self.done.iter().any(|d| d == id) => flip(&mut self.ticked, id.to_owned()),
            Msg::TickApp(full_name) if choosing => flip(&mut self.apps, full_name),
            Msg::Tick(_) | Msg::TickApp(_) => {}
            Msg::Review => {
                if choosing && !(self.ticked.is_empty() && self.apps.is_empty()) {
                    self.step = Step::Review;
                    self.failed.clear();
                }
            }
            Msg::Back => {
                if self.step != Step::Working {
                    self.step = Step::Choose;
                }
            }
            Msg::Apply { elevated } => {
                if self.step != Step::Review {
                    return Vec::new();
                }
                // A restore point needs administrator rights: without them the
                // button already says there will be none.
                if !elevated {
                    return self.apply();
                }
                self.step = Step::Working;
                return vec![Effect::Point];
            }
            Msg::Point(guard) => {
                if self.step != Step::Working {
                    return Vec::new();
                }
                if guard.created || guard.recent {
                    return self.apply();
                }
                self.step = Step::NoPoint(guard.reason);
            }
            Msg::ApplyAnyway => {
                if matches!(self.step, Step::NoPoint(_)) {
                    return self.apply();
                }
            }
            Msg::Done { journal, failed } => {
                self.journal = journal;
                self.failed = failed;
                self.ticked.clear();
                self.apps.clear();
                self.step = Step::Choose;
                return vec![Effect::Save, Effect::Look];
            }
            Msg::Undo(id) => {
                if choosing {
                    self.step = Step::Working;
                    return vec![Effect::Undo { id: id.to_owned(), journal: self.journal.clone() }];
                }
            }
            Msg::Restart => {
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
}
