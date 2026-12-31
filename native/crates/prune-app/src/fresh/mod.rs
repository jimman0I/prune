//! The Fresh PC setup module: tick boxes for a few Windows settings and the
//! preinstalled apps, nothing ticked for anyone, a review before anything
//! happens and a restore point made first.
pub mod access;
pub mod page;
mod words;

use prune_core::fresh_setup::{Extra, Journal, TWEAKS, Tweak, first_app, needs_admin, recommended_app};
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
    /// Tick what Prune would, and nothing else.
    Recommended,
    /// The one button of Simple mode: ticks that and shows the list.
    Quick,
    Clear,
    Filter(String),
    /// Show or hide the deep changes.
    Deep,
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
    pub filter: String,
    pub deep: bool,
    /// Windows 10, where only what 4.0 had is offered.
    pub older: bool,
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

    /// Whether this PC is offered it.
    pub fn offered(&self, tweak: &Tweak) -> bool {
        !(self.older && tweak.new)
    }

    /// Whether the filter keeps something with these words.
    pub fn matches(&self, words: &[&str]) -> bool {
        let wanted = self.filter.trim().to_lowercase();
        wanted.is_empty() || words.iter().any(|w| w.to_lowercase().contains(&wanted))
    }

    /// What Recommended would tick: settings, then apps by full name.
    pub fn advice(&self) -> (Vec<String>, Vec<String>) {
        let wanted = TWEAKS.iter().filter(|t| t.recommended && self.offered(t));
        let tweaks = wanted.filter(|t| !self.done.iter().any(|d| d == t.id)).map(|t| t.id.to_owned()).collect();
        let apps = self.extras.iter().flatten().filter(|e| recommended_app(&e.full_name));
        (tweaks, apps.map(|e| e.full_name.clone()).collect())
    }

    /// Whether something ticked can only be done as administrator.
    pub fn wants_admin(&self) -> bool {
        self.ticked.iter().any(|t| needs_admin(t))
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
            Msg::Looked { done, mut extras } => {
                extras.retain(|e| !self.older || first_app(&e.full_name));
                self.apps.retain(|a| extras.iter().any(|e| e.full_name == *a));
                self.ticked.retain(|t| !done.contains(t));
                self.done = done;
                self.extras = Some(extras);
            }
            Msg::Tick(id) if choosing && !self.done.iter().any(|d| d == id) => flip(&mut self.ticked, id.to_owned()),
            Msg::TickApp(full_name) if choosing => flip(&mut self.apps, full_name),
            Msg::Tick(_) | Msg::TickApp(_) => {}
            Msg::Recommended if choosing => (self.ticked, self.apps) = self.advice(),
            Msg::Quick if choosing => {
                (self.ticked, self.apps) = self.advice();
                return self.update(Msg::Review);
            }
            Msg::Clear if choosing => {
                self.ticked.clear();
                self.apps.clear();
            }
            Msg::Recommended | Msg::Quick | Msg::Clear => {}
            Msg::Filter(words) => self.filter = words,
            Msg::Deep => self.deep = !self.deep,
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
                if self.step != Step::Review || (!elevated && self.wants_admin()) {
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
