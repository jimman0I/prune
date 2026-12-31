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
    /// The bytes left the disk: nothing is holding them for an undo.
    pub freed: bool,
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

/// One of the drives the person can choose between.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Volume {
    pub space: Space,
    /// The name Windows shows for it; often empty.
    pub label: String,
    /// The physical disk it is on, where one number says it.
    pub disk: Option<u32>,
    /// The one Windows is on.
    pub system: bool,
}

/// What is read whenever the screen comes up, and every minute it stays.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Look {
    /// Windows' own drive.
    pub space: Option<Result<Space, String>>,
    /// Every drive there is to choose, Windows' own among them.
    pub drives: Vec<Volume>,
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
    /// The same for a hard disk, which has no wear to ask for.
    NoTemperature,
    Failed(String),
}

/// What a person came to do: one of the four buttons.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Want {
    FreeSpace,
    Uninstall,
    StartFaster,
    SeeSpace,
}

impl Want {
    pub const ALL: [Want; 4] = [Want::FreeSpace, Want::Uninstall, Want::StartFaster, Want::SeeSpace];

    pub fn words(self) -> &'static str {
        match self {
            Want::FreeSpace => "dashboard.do.space",
            Want::Uninstall => "dashboard.do.uninstall",
            Want::StartFaster => "dashboard.do.startup",
            Want::SeeSpace => "dashboard.do.see",
        }
    }

    /// Where the button goes.
    pub fn screen(self) -> Screen {
        match self {
            Want::FreeSpace => Screen::DeepClean,
            Want::Uninstall => Screen::Applications,
            Want::StartFaster => Screen::Startup,
            Want::SeeSpace => Screen::DiskMap,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Looked(Arc<Look>),
    /// A minute has passed.
    Tick,
    /// Every physical disk, in Windows' order.
    Health(Result<Vec<Disk>, String>),
    /// The drive the page is about.
    Pick(char),
    /// "See it in Disk Map", for that drive.
    SeeMap,
    Go(Screen),
    /// One of the four big buttons.
    Do(Want),
    /// A press on one of the largest programs: its uninstall, by id.
    Uninstall(String),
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
    Do(Want),
    Uninstall(String),
    OpenHistory,
    OpenTools,
    ReviewStartup,
    /// Disk Map, on this drive.
    Map(char),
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
    /// The disks Windows lists, and what each says of itself.
    pub disks: Option<Result<Vec<Disk>, String>>,
    /// The drive chosen; Windows' own until one is.
    picked: Option<char>,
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

    /// The chosen drive, while it is there.
    pub fn volume(&self) -> Option<&Volume> {
        let find = |letter: char| self.look.drives.iter().find(|v| v.space.letter == letter);
        let system = || self.look.drives.iter().find(|v| v.system);
        self.picked.and_then(find).or_else(system)
    }

    /// The physical disk the chosen drive is on. Where Windows does not say
    /// which, only a machine with one disk can be answered for.
    pub fn disk(&self) -> Option<&Disk> {
        let disks = self.disks.as_ref()?.as_ref().ok()?;
        let Some(volume) = self.volume() else { return disks.first() };
        match volume.disk {
            Some(number) => disks.iter().find(|d| d.id.parse() == Ok(number)),
            None => disks.first().filter(|_| disks.len() == 1),
        }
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
            Msg::Looked(look) => {
                let letters = |l: &Look| l.drives.iter().map(|v| v.space.letter).collect::<Vec<_>>();
                let (was, is) = (letters(&self.look), letters(&look));
                self.look = (*look).clone();
                // A drive came or went: its disk may not be in the list.
                if !was.is_empty() && was != is {
                    return vec![Effect::ReadHealth];
                }
            }
            Msg::Tick => {
                self.waiting = !self.away;
                if !self.away {
                    return vec![Effect::Look, Effect::Wait];
                }
            }
            Msg::Health(answer) => self.disks = Some(answer),
            Msg::Pick(letter) => {
                self.picked = Some(letter);
                self.note = None;
            }
            Msg::SeeMap => {
                return vec![match self.volume() {
                    Some(volume) => Effect::Map(volume.space.letter),
                    None => Effect::Go(Screen::DiskMap),
                }];
            }
            Msg::Go(screen) => return vec![Effect::Go(screen)],
            Msg::Do(want) => return vec![Effect::Do(want)],
            Msg::Uninstall(id) => return vec![Effect::Uninstall(id)],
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
                        self.disks = Some(Ok(disks));
                        match self.disk() {
                            Some(disk) if disk.spins() => {
                                let told = disk.temperature_c.is_some() || disk.power_on_hours.is_some();
                                (!told).then_some(Note::NoTemperature)
                            }
                            disk => (!disk.is_some_and(|d| d.life_left.is_some())).then_some(Note::NoWear),
                        }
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

pub fn breakdown<'a>(space: Space, programs: impl IntoIterator<Item = &'a Program>) -> Breakdown {
    let used = space.used();
    let programs: Vec<&Program> = programs.into_iter().collect();
    let sum: u64 = programs.iter().filter_map(|p| p.size_bytes).sum();
    Breakdown {
        programs: sum,
        other: used.saturating_sub(sum),
        unsized_count: programs.iter().filter(|p| p.size_bytes.is_none()).count(),
        exceeds_used: sum > used,
    }
}

/// The drive a program sits on, from where its files are said to be.
fn program_drive(program: &Program) -> Option<char> {
    let places = [&program.install_location, &program.display_icon, &program.uninstall_string];
    places.into_iter().flatten().find_map(|place| {
        let mut chars = place.trim_start_matches([' ', '"']).chars();
        let letter = chars.next().filter(char::is_ascii_alphabetic)?;
        (chars.next() == Some(':')).then_some(letter.to_ascii_uppercase())
    })
}

/// The programs on drive `letter`. One that says nothing of where it is counts
/// on Windows' own drive.
pub fn on_drive(programs: &[Program], letter: char, system: char) -> Vec<&Program> {
    programs.iter().filter(|p| program_drive(p).unwrap_or(system) == letter).collect()
}

/// The largest programs, each with its share of the largest one.
pub fn largest<'a>(programs: impl IntoIterator<Item = &'a Program>) -> Vec<(&'a Program, u64, f32)> {
    let mut sized: Vec<(&Program, u64)> =
        programs.into_iter().filter_map(|p| Some((p, p.size_bytes.filter(|b| *b > 0)?))).collect();
    sized.sort_by_key(|(_, bytes)| std::cmp::Reverse(*bytes));
    sized.truncate(TOP);
    let most = sized.first().map_or(1, |(_, bytes)| *bytes) as f32;
    sized.into_iter().map(|(p, bytes)| (p, bytes, bytes as f32 / most)).collect()
}
