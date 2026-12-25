//! What the Dashboard knows and what each message does to it.
use std::sync::Arc;

use prune_core::clean::report::Run;
use prune_core::clean::schedule::Due;
use prune_core::health::Disk;
use prune_core::low_disk::LowDrive;
use prune_core::programs::model::Program;
use prune_core::stats::Stats;
use prune_core::uninstall::elevate::Elevation;

use crate::deep_clean::state::Plan;
use crate::deep_clean::{self, DeepClean};
use crate::screen::Screen;

/// How many programs the list of the largest has.
pub const TOP: usize = 5;
/// How many uninstalls are listed.
pub const RECENT: usize = 5;

/// One uninstall.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub at: Option<u64>,
    pub bytes: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Space {
    pub letter: char,
    pub free: u64,
    pub total: u64,
}

impl Space {
    pub fn used(self) -> u64 {
        self.total - self.free.min(self.total)
    }
}

/// What is read whenever the screen comes up, and every minute it stays.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Look {
    pub space: Option<Result<Space, String>>,
    pub low: Vec<LowDrive>,
    /// A schedule is on, and this is what it owes.
    pub due: Option<Due>,
    pub freed: Stats,
    pub last_run: Option<Run>,
    pub history: Vec<Entry>,
}

/// Why the wear could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    NotApproved,
    /// Asked as administrator, the drive still does not say.
    NoWear,
    Failed(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Looked(Arc<Look>),
    /// A minute has passed.
    Tick,
    Health(Result<Option<Box<Disk>>, String>),
    Go(Screen),
    OpenHistory,
    OpenTools,
    /// Simple mode: the startup programs that can wait.
    ReviewStartup,
    DriveDetails,
    Activity,
    ReadWear,
    Wear(Result<Vec<Disk>, Elevation>),
    /// "Measure and review".
    Begin,
    Rescan,
    /// The Junk files item's own Measure: it asks nothing afterwards.
    Measure,
    Cancel,
    Confirm,
    Stop,
    Done,
}

#[derive(Debug, Clone)]
pub enum Effect {
    Look,
    /// Wait a minute, then [`Msg::Tick`].
    Wait,
    ReadHealth,
    ReadWear,
    Clean(deep_clean::Msg),
    Go(Screen),
    OpenHistory,
    OpenTools,
    ReviewStartup,
}

/// What the "Clean recommended" card shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Measuring,
    Confirm,
    Cleaning,
    Result,
}

#[derive(Debug, Default)]
pub struct Dashboard {
    pub look: Look,
    /// The first disk Windows lists, and what it says of itself.
    pub disk: Option<Result<Option<Box<Disk>>, String>>,
    pub drive_open: bool,
    /// Folded is what is remembered: the list starts open.
    pub activity_folded: bool,
    pub reading_wear: bool,
    pub note: Option<Note>,
    /// The question the card is asking.
    pub confirm: Option<Plan>,
    /// The scan that runs ends in that question.
    review: Option<u64>,
    /// Another screen is showing. The app starts on this one.
    away: bool,
    /// A minute is being waited for; there is never more than one.
    waiting: bool,
    health_asked: bool,
}

impl Dashboard {
    /// The screen came up (or the app did, with this screen on it).
    pub fn opened(&mut self) -> Vec<Effect> {
        self.away = false;
        let mut out = vec![Effect::Look];
        if !self.health_asked {
            self.health_asked = true;
            out.push(Effect::ReadHealth);
        }
        if !self.waiting {
            self.waiting = true;
            out.push(Effect::Wait);
        }
        out
    }

    /// The question goes with the screen: the rows it is about may change.
    pub fn left(&mut self) {
        self.away = true;
        self.confirm = None;
    }

    pub fn disk(&self) -> Option<&Disk> {
        self.disk.as_ref()?.as_ref().ok()?.as_deref()
    }

    pub fn phase(&self, clean: &DeepClean) -> Phase {
        if clean.cleaning {
            Phase::Cleaning
        } else if clean.scanning {
            Phase::Measuring
        } else if self.confirm.is_some() {
            Phase::Confirm
        } else if clean.quick_result.is_some() {
            Phase::Result
        } else {
            Phase::Idle
        }
    }

    /// `now_ms`: when a scan started here must have ended after.
    pub fn update(&mut self, msg: Msg, clean: &DeepClean, now_ms: u64) -> Vec<Effect> {
        let scan = Effect::Clean(deep_clean::Msg::Preview);
        let free = clean.groups.is_some() && self.phase(clean) == Phase::Idle;
        match msg {
            Msg::Looked(look) => self.look = (*look).clone(),
            Msg::Tick => {
                self.waiting = !self.away;
                if !self.away {
                    return vec![Effect::Look, Effect::Wait];
                }
            }
            Msg::Health(answer) => self.disk = Some(answer),
            Msg::Go(screen) => return vec![Effect::Go(screen)],
            Msg::OpenHistory => return vec![Effect::OpenHistory],
            Msg::OpenTools => return vec![Effect::OpenTools],
            Msg::ReviewStartup => return vec![Effect::ReviewStartup],
            Msg::DriveDetails => self.drive_open = !self.drive_open,
            Msg::Activity => self.activity_folded = !self.activity_folded,
            Msg::ReadWear => {
                if !self.reading_wear {
                    self.reading_wear = true;
                    self.note = None;
                    return vec![Effect::ReadWear];
                }
            }
            Msg::Wear(answer) => {
                self.reading_wear = false;
                self.note = match answer {
                    Err(Elevation::Cancelled) => Some(Note::NotApproved),
                    Err(Elevation::Failed(why)) => Some(Note::Failed(why)),
                    Ok(disks) => {
                        let first = disks.into_iter().next();
                        let known = first.as_ref().is_some_and(|d| d.life_left.is_some());
                        self.disk = Some(Ok(first.map(Box::new)));
                        (!known).then_some(Note::NoWear)
                    }
                };
            }
            Msg::Begin if free && clean.has_scanned => self.ask(clean),
            Msg::Begin | Msg::Rescan if free => {
                self.review = Some(now_ms);
                return vec![scan];
            }
            Msg::Measure if free => return vec![scan],
            Msg::Cancel => self.confirm = None,
            Msg::Confirm if self.phase(clean) == Phase::Confirm => {
                let ids = self.confirm.take().unwrap_or_default().ids;
                return vec![Effect::Clean(deep_clean::Msg::CleanThese(ids))];
            }
            Msg::Stop => {
                self.review = None;
                return vec![Effect::Clean(match self.phase(clean) {
                    Phase::Cleaning => deep_clean::Msg::StopClean,
                    _ => deep_clean::Msg::StopScan,
                })];
            }
            Msg::Done => return vec![Effect::Clean(deep_clean::Msg::SeenQuick)],
            Msg::Begin | Msg::Rescan | Msg::Measure | Msg::Confirm => {}
        }
        Vec::new()
    }

    fn ask(&mut self, clean: &DeepClean) {
        self.confirm = Some(clean.plan()).filter(|p| !p.ids.is_empty());
    }

    /// Deep Clean's state has changed: a scan that was to end in the question
    /// may be over. One that was stopped, or failed, asks nothing.
    pub fn cleaner_changed(&mut self, clean: &DeepClean) {
        if clean.busy() {
            return;
        }
        let Some(since) = self.review.take() else { return };
        if !self.away && clean.scan_error.is_none() && clean.scanned_at.is_some_and(|at| at >= since) {
            self.ask(clean);
        }
    }
}

/// How the drive's space divides (3.x `spaceBreakdown.js`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Breakdown {
    pub programs: u64,
    pub other: u64,
    pub unsized_count: usize,
    /// The sizes add up to more than is used here: some are on another drive.
    pub exceeds_used: bool,
}

pub fn breakdown(space: Space, programs: &[Program]) -> Breakdown {
    let used = space.used();
    let sum: u64 = programs.iter().filter_map(|p| p.size_bytes).sum();
    Breakdown {
        programs: sum,
        other: used.saturating_sub(sum),
        unsized_count: programs.iter().filter(|p| p.size_bytes.is_none()).count(),
        exceeds_used: sum > used,
    }
}

/// The largest programs, each with its share of the largest one.
pub fn largest(programs: &[Program]) -> Vec<(&Program, u64, f32)> {
    let mut sized: Vec<(&Program, u64)> =
        programs.iter().filter_map(|p| Some((p, p.size_bytes.filter(|b| *b > 0)?))).collect();
    sized.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
    sized.truncate(TOP);
    let most = sized.first().map_or(1, |(_, bytes)| *bytes) as f32;
    sized.into_iter().map(|(p, bytes)| (p, bytes, bytes as f32 / most)).collect()
}
