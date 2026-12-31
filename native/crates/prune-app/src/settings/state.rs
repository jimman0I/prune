//! What Settings knows besides the settings themselves: what Windows says about
//! Prune, what is being typed, and what each button is in the middle of.
use crate::bar::{self, Bar};
use crate::screen::Screen;
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use prune_core::accent::{self, Accent, Rgb, read_colour};
use prune_core::clean::actions::cookie_domains::CookieDomains;
use prune_core::clean::cleaner_import::Report;
use prune_core::clean::custom_locations;
use prune_core::clean::exclusions::{self, classify};
use prune_core::clean::junk_patterns::{JunkPattern, check_list, default_patterns, normalize_patterns};
use prune_core::clean::report::Run;
use prune_core::clean::scheduled_task::TaskStatus;
use prune_core::clean::user_rules::ImportedEntry;
use prune_core::integration::{explorer_menu, run_as_admin, start_with_windows};
use prune_core::relaunch::RestartOutcome;
use prune_core::self_test::Outcome;
use prune_core::settings::{Settings, SizeUnits, ThemeChoice};
use prune_core::updates::Found;
use serde_json::{Map, Value, json};

use crate::admin_restart::AdminRestart;

/// 3.x asks GitHub once a day.
const DAY: Duration = Duration::from_secs(24 * 60 * 60);
const HOUR: Duration = Duration::from_secs(60 * 60);

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    General,
    /// How Prune looks.
    Appearance,
    Uninstall,
    Cleanup,
    About,
}

impl Tab {
    pub const ALL: [Tab; 5] = [Tab::General, Tab::Appearance, Tab::Uninstall, Tab::Cleanup, Tab::About];

    pub fn key(self) -> &'static str {
        match self {
            Tab::General => "general",
            Tab::Appearance => "appearance",
            Tab::Uninstall => "uninstall",
            Tab::Cleanup => "cleanup",
            Tab::About => "about",
        }
    }

    pub fn from_key(key: &str) -> Option<Tab> {
        Tab::ALL.into_iter().find(|t| t.key() == key)
    }
}

/// The fields a person writes in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Slot {
    Exclusion,
    Location,
    Pattern,
    Cookie,
    SkipRecent,
    Retention,
    MaxSize,
    /// A colour of your own, as hex or RGB.
    Accent,
}

/// The lists that drop down. A screen reader unfolds them one at a time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PickId {
    Language,
    Units,
    LowDisk,
    Frequency,
    Weekday,
    Hour,
    Minute,
    Task,
}

/// Whether an answer is what was read, or what became of a change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum How {
    Read,
    Changed,
}

type Answer<T> = Result<T, String>;

/// Something Windows holds, that can be read and changed.
#[derive(Debug, Clone, PartialEq)]
pub struct Held<T> {
    pub value: Option<T>,
    pub load_error: Option<String>,
    pub save_error: Option<String>,
    /// A change is on its way.
    pub busy: bool,
}

impl<T> Default for Held<T> {
    fn default() -> Self {
        Held { value: None, load_error: None, save_error: None, busy: false }
    }
}

impl<T> Held<T> {
    /// `false` while one is under way: a second press waits for the first.
    fn begin(&mut self) -> bool {
        if self.busy {
            return false;
        }
        self.save_error = None;
        self.busy = true;
        true
    }

    fn answer(&mut self, how: How, answer: Answer<T>) {
        match (how, answer) {
            // Read before the change that is under way.
            (How::Read, _) if self.busy => {}
            (How::Read, Ok(v)) => (self.value, self.load_error) = (Some(v), None),
            (How::Read, Err(why)) => self.load_error = Some(why),
            (How::Changed, Ok(v)) => (self.value, self.load_error, self.busy) = (Some(v), None, false),
            (How::Changed, Err(why)) => (self.save_error, self.busy) = (Some(why), false),
        }
    }
}

/// What the schedule's last run left, and who runs it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Ran {
    pub result: Option<Value>,
    pub by_windows: bool,
    /// The last clean that ran with Prune closed.
    pub closed: Option<Run>,
}

/// What came of a cleaner file.
#[derive(Debug, Clone, PartialEq)]
pub struct Import {
    pub label: String,
    /// `false`: nothing in it could be used, and nothing was kept.
    pub kept: bool,
    pub report: Report,
}

/// Why something was not done: a sentence of the catalog, and what goes in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Trouble {
    pub key: String,
    pub why: String,
}

impl Trouble {
    fn of(key: impl Into<String>) -> Trouble {
        Trouble { key: key.into(), why: String::new() }
    }

    fn because(key: &str, why: String) -> Trouble {
        Trouble { key: key.into(), why }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    WhatsNew,
    ReportBug,
    Show(Tab),
    /// Look at a module before switching it on.
    Set(&'static str, Value),
    Theme(ThemeChoice),
    /// One channel of the colour of your own, while its slider moves.
    Channel(usize, u8),
    /// The slider was let go.
    ChannelsDone,
    /// A tab of the side bar is taken by its grip,
    TabGrab(Screen),
    /// taken over another tab's line,
    TabOver(Screen),
    /// and let go.
    TabDrop,
    Language(&'static str),
    Units(SizeUnits),
    Tray(bool),
    /// One part of the schedule.
    Schedule(&'static str, Value),
    Unfold(PickId),
    Type(Slot, String),
    Submit(Slot),
    /// Takes one value off a list of the settings.
    Drop(&'static str, String),
    TogglePattern(String),
    RemovePattern(String),
    AskReset,
    KeepPatterns,
    ResetPatterns,
    KeepCookie(String),
    SetSignIn {
        enabled: bool,
        minimized: bool,
    },
    SetMenu(bool),
    SetAdmin(bool),
    SetTask(bool),
    RestartAdmin,
    Remember(bool),
    DeleteScans,
    KeepScans,
    OpenDownload,
    PickCleaner,
    RemoveCleaner(String),
    ScanCookies,
    RunTest,
    /// The settings were written, or why not.
    Saved(Option<String>),
    SignIn(How, Answer<start_with_windows::Status>),
    Menu(How, Answer<explorer_menu::Status>),
    Admin(How, Answer<run_as_admin::Status>),
    Task(How, Answer<TaskStatus>),
    /// A task that exists was put in line with the schedule.
    TaskFollowed,
    Restarted(RestartOutcome),
    Ran(Box<Ran>),
    Scans(usize, u64),
    ScansDeleted(Answer<()>),
    Checked(Answer<Found>),
    Opened(Answer<()>),
    Cleaners(Vec<ImportedEntry>),
    /// `None`: no file was chosen.
    Imported(Option<Result<Import, (String, String)>>),
    CleanerRemoved(Answer<()>),
    Cookies(Answer<Arc<CookieDomains>>),
    Tested(Outcome),
    /// Looks again at what changes by itself; of the timer that is running.
    Tick(u64),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    WhatsNew,
    ReportBug,
    Set(&'static str, Value),
    Theme(ThemeChoice),
    Language(&'static str),
    Units(SizeUnits),
    Tray(bool),
    Automation(Value),
    ToTop,
    /// Deep Clean's list has other rules in it now.
    RulesChanged,
    ReadSignIn,
    SetSignIn {
        enabled: bool,
        minimized: bool,
    },
    ReadMenu,
    SetMenu(bool),
    ReadAdmin,
    SetAdmin(bool),
    RestartAdmin,
    /// The elevated copy waits for this one to end.
    Quit,
    ReadTask,
    SetTask(bool),
    ReadRan,
    TickLater(u64),
    ReadScans,
    DeleteScans,
    CheckUpdate,
    OpenDownload(Found),
    ReadCleaners,
    PickCleaner,
    RemoveCleaner(String),
    ScanCookies,
    RunTest,
}

#[derive(Debug, Default)]
pub struct SettingsPage {
    pub tab: Tab,
    pub save_error: Option<String>,
    /// The colour the sliders show before it is taken.
    pub sliding: Option<Rgb>,
    /// The tab being dragged.
    pub held: Option<Screen>,
    /// What is in a field, once somebody wrote in it.
    pub typed: HashMap<Slot, String>,
    pub troubles: HashMap<Slot, Trouble>,
    pub unfolded: Option<PickId>,
    pub sign_in: Held<start_with_windows::Status>,
    pub menu: Held<explorer_menu::Status>,
    pub admin: Held<run_as_admin::Status>,
    pub task: Held<TaskStatus>,
    pub restart: AdminRestart,
    pub ran: Ran,
    /// The automatic scans on this PC, and the bytes they take.
    pub scans: (usize, u64),
    pub deleting_scans: bool,
    pub scans_error: Option<String>,
    pub scans_deleted: bool,
    /// Asked, and answered: keep them.
    pub scans_kept: bool,
    pub update: Option<Result<Found, String>>,
    pub checking: bool,
    checked_at: Option<Instant>,
    pub open_error: Option<String>,
    pub cleaners: Vec<ImportedEntry>,
    pub importing: bool,
    pub import: Option<Result<Import, Trouble>>,
    pub confirm_reset: bool,
    pub cookies: Option<Arc<CookieDomains>>,
    pub scanning: bool,
    pub cookie_error: Option<String>,
    pub testing: bool,
    pub test: Option<Outcome>,
    open: bool,
    turn: u64,
}

/// What keeps a choice of accent.
pub fn accent_to(accent: Accent) -> Effect {
    Effect::Set(accent::KEY, json!(accent.stored()))
}

/// `settings?.[key] !== false`.
pub fn is_on(s: &Settings, key: &str) -> bool {
    s.rest.get(key) != Some(&Value::Bool(false))
}

/// `settings?.[key] === true`.
pub fn is_true(s: &Settings, key: &str) -> bool {
    s.rest.get(key) == Some(&Value::Bool(true))
}

pub fn list(s: &Settings, key: &str) -> Vec<String> {
    let all = s.rest.get(key).and_then(Value::as_array);
    all.into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
}

pub fn automation(s: &Settings) -> Map<String, Value> {
    s.rest.get("automation").and_then(Value::as_object).cloned().unwrap_or_default()
}

pub fn patterns(s: &Settings) -> Vec<JunkPattern> {
    normalize_patterns(s.rest.get("junkPatterns"))
}

fn as_value(patterns: &[JunkPattern]) -> Value {
    patterns.iter().map(|p| json!({ "pattern": p.pattern, "enabled": p.enabled })).collect()
}

/// A whole number stays one in the file.
fn number(n: f64) -> Value {
    if n.fract() == 0.0 && n.abs() < 1e15 { json!(n as i64) } else { json!(n) }
}

/// What a field for a number lets in.
fn figures(text: &str, decimals: bool) -> String {
    text.chars().filter(|c| c.is_ascii_digit() || (decimals && matches!(c, '.' | ','))).take(9).collect()
}

impl SettingsPage {
    pub fn at(tab: Tab) -> SettingsPage {
        SettingsPage { tab, ..SettingsPage::default() }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn typed(&self, slot: Slot) -> &str {
        self.typed.get(&slot).map_or("", String::as_str)
    }

    pub fn opened(&mut self, settings: &Settings) -> Vec<Effect> {
        self.open = true;
        self.read(settings)
    }

    pub fn left(&mut self) {
        self.held = None;
        self.open = false;
        self.turn += 1;
        self.unfolded = None;
        self.confirm_reset = false;
        // What was written in a number's field is the setting now.
        self.typed.retain(|slot, _| !matches!(slot, Slot::SkipRecent | Slot::Retention | Slot::MaxSize));
    }

    /// What the tab shows that is not in the settings.
    fn read(&mut self, settings: &Settings) -> Vec<Effect> {
        self.turn += 1;
        match self.tab {
            Tab::General => {
                let mut out = vec![Effect::ReadSignIn, Effect::ReadMenu, Effect::ReadAdmin, Effect::ReadScans];
                out.extend(self.look_for_update(settings));
                out
            }
            Tab::Cleanup => {
                vec![Effect::ReadRan, Effect::ReadTask, Effect::ReadCleaners, Effect::TickLater(self.turn)]
            }
            Tab::Appearance | Tab::Uninstall | Tab::About => Vec::new(),
        }
    }

    /// Not more than once an hour when the last answer was that there is none to
    /// be had.
    pub fn look_again(&mut self, settings: &Settings) -> Option<Effect> {
        let just_now = self.checked_at.is_some_and(|at| at.elapsed() < HOUR);
        if just_now { None } else { self.look_for_update(settings) }
    }

    /// What the last check found, if it could be made.
    pub fn found(&self) -> Option<&Found> {
        self.update.as_ref()?.as_ref().ok()
    }

    fn look_for_update(&mut self, settings: &Settings) -> Option<Effect> {
        let fresh = self.checked_at.is_some_and(|at| at.elapsed() < DAY) && matches!(self.update, Some(Ok(_)));
        if self.checking || fresh || !is_true(settings, "updateCheck") {
            return None;
        }
        self.checking = true;
        self.update = None;
        Some(Effect::CheckUpdate)
    }

    pub fn update(&mut self, msg: Msg, settings: &Settings) -> Vec<Effect> {
        // A press on anything else folds the list a reader had open.
        if self.unfolded.is_some()
            && matches!(msg, Msg::Set(..) | Msg::Language(_) | Msg::Units(_) | Msg::Schedule(..) | Msg::Show(_))
        {
            self.unfolded = None;
        }
        match msg {
            Msg::Show(tab) => {
                if tab == self.tab {
                    return Vec::new();
                }
                self.left();
                self.open = true;
                self.tab = tab;
                let mut out = vec![Effect::ToTop];
                out.extend(self.read(settings));
                out
            }
            Msg::Set(key, value) => {
                if key == accent::KEY {
                    self.typed.remove(&Slot::Accent);
                    self.troubles.remove(&Slot::Accent);
                    self.sliding = None;
                }
                let checks = key == "updateCheck" && value == true;
                let mut out = vec![Effect::Set(key, value)];
                if checks && !self.checking {
                    self.open_error = None;
                    self.checking = true;
                    self.update = None;
                    out.push(Effect::CheckUpdate);
                }
                out
            }
            Msg::Theme(theme) => vec![Effect::Theme(theme)],
            Msg::TabGrab(screen) => {
                self.held = Some(screen);
                Vec::new()
            }
            Msg::TabOver(over) => match self.held {
                Some(held) if held != over => vec![Effect::Set(bar::ORDER_KEY, Bar::of(settings).placed(held, over))],
                _ => Vec::new(),
            },
            Msg::TabDrop => {
                self.held = None;
                Vec::new()
            }
            Msg::Channel(channel, value) => {
                let Accent::Custom(now) = Accent::of(settings) else { return Vec::new() };
                let mut next = self.sliding.unwrap_or(now);
                if let Some(c) = next.get_mut(channel) {
                    *c = value;
                }
                self.sliding = Some(next);
                self.typed.remove(&Slot::Accent);
                self.troubles.remove(&Slot::Accent);
                Vec::new()
            }
            Msg::ChannelsDone => self.sliding.take().map(|c| accent_to(Accent::Custom(c))).into_iter().collect(),
            Msg::Language(code) => vec![Effect::Language(code)],
            Msg::Units(units) => vec![Effect::Units(units)],
            Msg::Tray(on) => vec![Effect::Tray(on)],
            Msg::Schedule(key, value) => {
                let mut next = automation(settings);
                next.insert(key.into(), value);
                vec![Effect::Automation(Value::Object(next))]
            }
            Msg::Unfold(pick) => {
                self.unfolded = (self.unfolded != Some(pick)).then_some(pick);
                Vec::new()
            }
            Msg::Type(slot, text) => self.write(slot, text),
            Msg::Submit(slot) => self.submit(slot, settings),
            Msg::Drop(key, value) => {
                let same = |v: &String| {
                    if key == "customLocations" { v.to_lowercase() == value.to_lowercase() } else { *v == value }
                };
                let rest: Vec<String> = list(settings, key).into_iter().filter(|v| !same(v)).collect();
                let mut out = vec![Effect::Set(key, json!(rest))];
                if key == "customLocations" {
                    self.troubles.remove(&Slot::Location);
                    out.push(Effect::RulesChanged);
                }
                out
            }
            Msg::TogglePattern(pattern) => {
                let mut all = patterns(settings);
                all.iter_mut().filter(|p| p.pattern == pattern).for_each(|p| p.enabled = !p.enabled);
                self.keep_patterns(&all)
            }
            Msg::RemovePattern(pattern) => {
                let all: Vec<_> = patterns(settings).into_iter().filter(|p| p.pattern != pattern).collect();
                self.keep_patterns(&all)
            }
            Msg::AskReset => {
                if patterns(settings) == default_patterns() {
                    return Vec::new();
                }
                self.confirm_reset = true;
                Vec::new()
            }
            Msg::KeepPatterns => {
                self.confirm_reset = false;
                Vec::new()
            }
            Msg::ResetPatterns => {
                if !std::mem::take(&mut self.confirm_reset) {
                    return Vec::new();
                }
                self.keep_patterns(&default_patterns())
            }
            Msg::KeepCookie(domain) => {
                let mut kept = list(settings, "cookieKeepList");
                if kept.contains(&domain) {
                    kept.retain(|d| *d != domain);
                } else {
                    kept.push(domain);
                }
                vec![Effect::Set("cookieKeepList", json!(kept))]
            }
            Msg::SetSignIn { enabled, minimized } => {
                if self.sign_in.begin() {
                    vec![Effect::SetSignIn { enabled, minimized }]
                } else {
                    Vec::new()
                }
            }
            Msg::SetMenu(on) => {
                if self.menu.begin() {
                    vec![Effect::SetMenu(on)]
                } else {
                    Vec::new()
                }
            }
            Msg::SetAdmin(on) => {
                if self.admin.begin() {
                    vec![Effect::SetAdmin(on)]
                } else {
                    Vec::new()
                }
            }
            Msg::SetTask(on) => {
                if self.task.begin() {
                    vec![Effect::SetTask(on)]
                } else {
                    Vec::new()
                }
            }
            Msg::RestartAdmin => {
                if self.restart.begin() {
                    vec![Effect::RestartAdmin]
                } else {
                    Vec::new()
                }
            }
            Msg::Restarted(outcome) => {
                if self.restart.finished(outcome) {
                    vec![Effect::Quit]
                } else {
                    Vec::new()
                }
            }
            Msg::Remember(on) => {
                (self.scans_kept, self.scans_deleted, self.scans_error) = (false, false, None);
                vec![Effect::Set("rememberDiskMapScans", json!(on))]
            }
            Msg::KeepScans => {
                self.scans_kept = true;
                Vec::new()
            }
            Msg::DeleteScans => {
                if std::mem::replace(&mut self.deleting_scans, true) {
                    return Vec::new();
                }
                self.scans_error = None;
                vec![Effect::DeleteScans]
            }
            Msg::OpenDownload => match &self.update {
                Some(Ok(found)) if found.newer => {
                    self.open_error = None;
                    vec![Effect::OpenDownload(found.clone())]
                }
                _ => Vec::new(),
            },
            Msg::PickCleaner => {
                if std::mem::replace(&mut self.importing, true) {
                    return Vec::new();
                }
                vec![Effect::PickCleaner]
            }
            Msg::RemoveCleaner(id) => {
                self.import = None;
                vec![Effect::RemoveCleaner(id)]
            }
            Msg::ScanCookies => {
                if std::mem::replace(&mut self.scanning, true) {
                    return Vec::new();
                }
                self.cookie_error = None;
                vec![Effect::ScanCookies]
            }
            Msg::RunTest => {
                if std::mem::replace(&mut self.testing, true) {
                    return Vec::new();
                }
                self.test = None;
                vec![Effect::RunTest]
            }
            answer => self.answered(answer),
        }
    }

    fn write(&mut self, slot: Slot, text: String) -> Vec<Effect> {
        let text = match slot {
            Slot::SkipRecent | Slot::Retention => figures(&text, false),
            Slot::MaxSize => figures(&text, true),
            _ => text,
        };
        let limit = || exclusions::positive_or_off(&text).map_or(Value::Null, number);
        let set = match slot {
            // Nothing written is no hours.
            Slot::SkipRecent => Some(("skipRecentHours", json!(text.parse::<u32>().unwrap_or(0)))),
            Slot::Retention => Some(("quarantineRetentionDays", limit())),
            Slot::MaxSize => Some(("quarantineMaxSizeGb", limit())),
            Slot::Exclusion | Slot::Location | Slot::Pattern | Slot::Cookie | Slot::Accent => None,
        };
        self.troubles.remove(&slot);
        // Six digits can be nothing but the whole colour, so it shows at once;
        // the rest waits for Enter.
        let digits = text.trim().trim_start_matches('#');
        let whole = slot == Slot::Accent && digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit());
        let colour = whole.then(|| read_colour(&text)).flatten();
        self.typed.insert(slot, text);
        if let Some(colour) = colour {
            self.sliding = None;
            return vec![accent_to(Accent::Custom(colour))];
        }
        set.map(|(key, value)| Effect::Set(key, value)).into_iter().collect()
    }

    fn submit(&mut self, slot: Slot, settings: &Settings) -> Vec<Effect> {
        let text = self.typed(slot).trim().to_owned();
        if text.is_empty() {
            return Vec::new();
        }
        match slot {
            Slot::Accent => {
                let Some(colour) = read_colour(&text) else {
                    self.troubles.insert(slot, Trouble::of("settings.accent.bad"));
                    return Vec::new();
                };
                self.typed.remove(&slot);
                self.troubles.remove(&slot);
                vec![accent_to(Accent::Custom(colour))]
            }
            Slot::Exclusion => {
                let Some(found) = classify(&text) else {
                    self.troubles.insert(slot, Trouble::of("settings.exclusions.invalidFormat"));
                    return Vec::new();
                };
                self.typed.remove(&slot);
                self.troubles.remove(&slot);
                let mut all = list(settings, found.key());
                if all.iter().any(|v| v == found.value()) {
                    return Vec::new();
                }
                all.push(found.value().to_owned());
                vec![Effect::Set(found.key(), json!(all))]
            }
            Slot::Location => match custom_locations::validate(&text) {
                Ok(path) => {
                    self.typed.remove(&slot);
                    self.troubles.remove(&slot);
                    let mut all = list(settings, "customLocations");
                    all.push(path);
                    let all = custom_locations::normalize(Some(&json!(all)));
                    vec![Effect::Set("customLocations", json!(all)), Effect::RulesChanged]
                }
                Err(refused) => {
                    self.troubles.insert(slot, Trouble::of(format!("deepCleanV3.custom.error.{}", refused.code())));
                    Vec::new()
                }
            },
            Slot::Pattern => {
                let mut all = patterns(settings);
                all.push(JunkPattern { pattern: text, enabled: true });
                let done = self.keep_patterns(&all);
                if !done.is_empty() {
                    self.typed.remove(&slot);
                }
                done
            }
            Slot::Cookie | Slot::SkipRecent | Slot::Retention | Slot::MaxSize => Vec::new(),
        }
    }

    fn keep_patterns(&mut self, all: &[JunkPattern]) -> Vec<Effect> {
        self.troubles.remove(&Slot::Pattern);
        match check_list(all) {
            Ok(all) => vec![Effect::Set("junkPatterns", as_value(&all))],
            Err((refused, _)) => {
                let key = format!("junkFiles.settings.error.{}", refused.code());
                self.troubles.insert(Slot::Pattern, Trouble::of(key));
                Vec::new()
            }
        }
    }

    /// What a piece of work came back with.
    fn answered(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Saved(error) => self.save_error = error,
            Msg::SignIn(how, answer) => {
                self.sign_in.answer(how, answer);
                // Each of the two says whether the other is on.
                if how == How::Changed {
                    return vec![Effect::ReadAdmin];
                }
            }
            Msg::Admin(how, answer) => {
                self.admin.answer(how, answer);
                if how == How::Changed {
                    return vec![Effect::ReadSignIn];
                }
            }
            Msg::Menu(how, answer) => self.menu.answer(how, answer),
            Msg::Task(how, answer) => {
                self.task.answer(how, answer);
                // Windows may run the schedule now, or no longer.
                if how == How::Changed {
                    return vec![Effect::ReadRan];
                }
            }
            Msg::TaskFollowed => {
                if self.open && self.tab == Tab::Cleanup {
                    return vec![Effect::ReadTask, Effect::ReadRan];
                }
            }
            Msg::Ran(ran) => self.ran = *ran,
            Msg::Scans(count, bytes) => self.scans = (count, bytes),
            Msg::ScansDeleted(answer) => {
                self.deleting_scans = false;
                self.scans_deleted = answer.is_ok();
                self.scans_error = answer.err();
                return vec![Effect::ReadScans];
            }
            Msg::Checked(answer) => {
                self.checking = false;
                self.checked_at = Some(Instant::now());
                self.update = Some(answer);
            }
            Msg::Opened(answer) => self.open_error = answer.err(),
            Msg::Cleaners(all) => self.cleaners = all,
            Msg::Imported(answer) => {
                self.importing = false;
                let Some(answer) = answer else { return Vec::new() };
                let kept = matches!(&answer, Ok(done) if done.kept);
                self.import = Some(answer.map_err(|(code, why)| match code.as_str() {
                    "tooLarge" | "notXml" | "notCleaner" | "noId" => {
                        Trouble::of(format!("deepCleanV3.imported.error.{code}"))
                    }
                    _ => Trouble::because("deepCleanV3.imported.error.failed", why),
                }));
                if kept {
                    return vec![Effect::ReadCleaners, Effect::RulesChanged];
                }
            }
            Msg::CleanerRemoved(answer) => {
                if let Err(why) = answer {
                    self.import = Some(Err(Trouble::because("deepCleanV3.imported.error.failed", why)));
                }
                return vec![Effect::ReadCleaners, Effect::RulesChanged];
            }
            Msg::Cookies(answer) => {
                self.scanning = false;
                match answer {
                    Ok(found) => self.cookies = Some(found),
                    Err(why) => self.cookie_error = Some(why),
                }
            }
            Msg::WhatsNew => return vec![Effect::WhatsNew],
            Msg::ReportBug => return vec![Effect::ReportBug],
            Msg::Tested(outcome) => {
                self.testing = false;
                self.test = Some(outcome);
            }
            Msg::Tick(turn) if turn == self.turn && self.open && self.tab == Tab::Cleanup => {
                return vec![Effect::ReadRan, Effect::ReadTask, Effect::TickLater(turn)];
            }
            _ => {}
        }
        Vec::new()
    }
}
