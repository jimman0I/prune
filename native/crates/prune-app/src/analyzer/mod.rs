//! The Game analyzer module: a minute of a game's frame times, what was
//! limiting it, and tweaks that can be taken back, each measured by the run
//! before it and the run after. It never predicts a frame rate.
pub mod access;
pub mod page;
mod words;

use std::sync::Arc;

use prune_core::clean::cancel::Cancel;
use prune_core::game_analyzer::record::{Capture, Seen};
use prune_core::game_analyzer::tweaks::{ALL, Journal, Tweak};
use prune_core::game_analyzer::{Load, Run, Stats, stats};
use prune_core::relaunch::RestartOutcome;

use crate::admin_restart::AdminRestart;

/// Seconds to get back to the game, and seconds recorded.
pub const WAIT: u32 = 10;
pub const LENGTH: u32 = 60;
/// Recordings kept.
const KEPT: usize = 60;

/// The settings the recordings and the notes for undoing are kept under.
pub const RUNS: &str = "gameAnalyzerRuns";
pub const JOURNAL: &str = "gameAnalyzerJournal";

#[derive(Debug, Clone)]
pub enum Msg {
    Record,
    Cancel,
    Tick(u64),
    Recorded(u64, Result<Arc<Capture>, String>),
    Choose(usize),
    /// Which tweaks are on for the chosen program, and the PC's graphics cards.
    Looked {
        on: Vec<Tweak>,
        cards: usize,
    },
    Apply(Tweak),
    Undo(Tweak),
    Changed(Result<Journal, String>),
    Restart,
    Restarted(RestartOutcome),
}

#[derive(Debug, Clone)]
pub enum Effect {
    Record { run: u64, cancel: Cancel },
    Later(u64),
    Look { exe: Option<String> },
    Apply { tweak: Tweak, exe: String, journal: Journal },
    Undo { tweak: Tweak, exe: String, journal: Journal },
    Save,
    RestartAdmin,
    Quit,
}

#[derive(Debug, Default)]
pub struct Analyzer {
    pub busy: bool,
    /// Seconds since Record was pressed.
    pub passed: u32,
    pub capture: Option<Arc<Capture>>,
    pub chosen: usize,
    pub failed: Option<String>,
    pub runs: Vec<Run>,
    pub journal: Journal,
    pub on: Vec<Tweak>,
    pub cards: usize,
    pub restart: AdminRestart,
    /// Programs of this capture already written into `runs`.
    noted: Vec<usize>,
    run: u64,
    cancel: Cancel,
}

impl Analyzer {
    /// What a look at it from More features shows.
    pub fn preview() -> Analyzer {
        let seen = Seen {
            name: "game.exe".into(),
            exe: Some("C:\\Games\\Sample\\game.exe".into()),
            frame_ms: (0..600).map(|i| if i % 97 == 0 { 31.0 } else { 9.4 }).collect(),
        };
        let load = Load { gpu: Some(98.0), core: Some(61.0), memory_free: Some(38.0) };
        let capture = Capture { seen: vec![seen], load, refresh: Some(144) };
        Analyzer { capture: Some(Arc::new(capture)), cards: 1, ..Analyzer::default() }
    }

    pub fn run(&self) -> u64 {
        self.run
    }

    /// The program shown.
    pub fn program(&self) -> Option<&Seen> {
        self.capture.as_ref()?.seen.get(self.chosen)
    }

    /// What the last recording of the shown program measured.
    pub fn stats(&self) -> Option<Stats> {
        stats(&self.program()?.frame_ms)
    }

    pub fn exe(&self) -> Option<&str> {
        self.program()?.exe.as_deref()
    }

    /// The tweaks that fit the shown program and this PC.
    pub fn offered(&self) -> Vec<Tweak> {
        let fits = |t: &Tweak| match t {
            Tweak::HighPerformanceGpu => self.cards >= 2 && self.exe().is_some(),
            t => !t.per_game() || self.exe().is_some(),
        };
        ALL.into_iter().filter(fits).collect()
    }

    /// The last run with a tweak on, and the last one before it without.
    pub fn measured(&self, game: &str, tweak: Tweak) -> Option<(Stats, Stats)> {
        let runs: Vec<&Run> = self.runs.iter().filter(|r| r.game == game).collect();
        let after = runs.iter().rposition(|r| r.on.contains(&tweak))?;
        let before = runs[..after].iter().rfind(|r| !r.on.contains(&tweak))?;
        Some((before.stats, runs[after].stats))
    }

    fn look(&self) -> Effect {
        Effect::Look { exe: self.exe().map(str::to_owned) }
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Record => {
                if self.busy {
                    return Vec::new();
                }
                self.busy = true;
                self.passed = 0;
                self.failed = None;
                self.run += 1;
                self.cancel = Cancel::new();
                let (run, cancel) = (self.run, self.cancel.clone());
                return vec![Effect::Record { run, cancel }, Effect::Later(run)];
            }
            Msg::Cancel => {
                self.cancel.cancel();
                self.busy = false;
            }
            Msg::Tick(run) if run == self.run && self.busy => {
                self.passed += 1;
                return vec![Effect::Later(run)];
            }
            Msg::Tick(_) => {}
            Msg::Recorded(run, done) => {
                if run != self.run || !self.busy {
                    return Vec::new();
                }
                self.busy = false;
                match done {
                    Ok(capture) => {
                        self.capture = Some(capture);
                        self.chosen = 0;
                        self.noted.clear();
                        if self.program().is_some() {
                            return vec![self.look()];
                        }
                    }
                    Err(why) => self.failed = Some(why),
                }
            }
            Msg::Choose(program) => {
                if self.capture.as_ref().is_some_and(|c| program < c.seen.len()) {
                    self.chosen = program;
                    return vec![self.look()];
                }
            }
            Msg::Looked { on, cards } => {
                self.on = on;
                self.cards = cards;
                if self.noted.contains(&self.chosen) {
                    return Vec::new();
                }
                let (Some(stats), Some(program), Some(capture)) = (self.stats(), self.program(), &self.capture) else {
                    return Vec::new();
                };
                let run = Run {
                    game: program.name.clone(),
                    stats,
                    load: capture.load,
                    refresh: capture.refresh,
                    on: self.on.clone(),
                };
                self.noted.push(self.chosen);
                self.runs.push(run);
                let over = self.runs.len().saturating_sub(KEPT);
                self.runs.drain(..over);
                return vec![Effect::Save];
            }
            Msg::Apply(tweak) => {
                let exe = self.exe().unwrap_or_default().to_owned();
                return vec![Effect::Apply { tweak, exe, journal: self.journal.clone() }];
            }
            Msg::Undo(tweak) => {
                let exe = self.exe().unwrap_or_default().to_owned();
                return vec![Effect::Undo { tweak, exe, journal: self.journal.clone() }];
            }
            Msg::Changed(done) => match done {
                Ok(journal) => {
                    self.journal = journal;
                    self.failed = None;
                    return vec![Effect::Save, self.look()];
                }
                Err(why) => self.failed = Some(why),
            },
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
