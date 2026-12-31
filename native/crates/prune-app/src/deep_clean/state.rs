//! What the Deep Clean screen knows and how each message changes it (3.x
//! `DeepClean.jsx`, `useDeepCleanScan.js`, `useDeepCleanExecute.js` and the small
//! `lib` files around them). Nothing here reads the machine: what has to happen
//! outside comes back as [`Effect`]s, which [`super`] carries out.
//!
//! The tree is on screen from the rule list alone. A size nobody has measured is
//! `None` and is drawn as a dash, because "not measured" is not "empty".
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::sync::Arc;

use iced::widget::image::Handle;
use prune_core::clean::engine::{Event, RuleProgress, RuleResult, RuleScan};
use prune_core::clean::jobs::ElevatedClean;
use prune_core::clean::rules::{Action, Rule};
use prune_core::clean::top_files::TopFile;
use prune_core::clean::ui_memory::{Measured, Memory, Scan, fingerprint};
use prune_core::i18n::Catalog;
use prune_core::programs::icons::IconImage;
use prune_core::settings::Settings;
use serde_json::Value;

use super::words;
use crate::applications::widgets::IconHandle;

/// Part of what a remembered scan depends on: another version may measure differently.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// How many cleans back an Undo still puts the rows right.
const UNDOABLE: usize = 5;

/// One rule and what is known about it.
#[derive(Debug, Clone, PartialEq)]
pub struct Row {
    pub rule: Rule,
    /// `None` until a scan (this one or a remembered one) reported on it.
    pub measured: Option<Measured>,
    /// The numbers are the last launch's, not this scan's.
    pub from_cache: bool,
    pub files: Option<Vec<TopFile>>,
}

impl Row {
    fn listed(rule: Rule) -> Row {
        Row { rule, measured: None, from_cache: false, files: None }
    }
    pub fn size(&self) -> Option<u64> {
        self.measured.as_ref()?.size_bytes
    }
    /// Prune would tick it: nothing is lost by it, and there is something to take.
    pub fn recommended(&self) -> bool {
        self.rule.recommended && !self.rule.risky && !self.rule.confirm_every_time && self.cleanable()
    }
    /// `false` only once a scan said so.
    pub fn present(&self) -> bool {
        self.measured.as_ref().is_none_or(|m| m.present)
    }
    pub fn accessible(&self) -> bool {
        self.measured.as_ref().is_none_or(|m| m.accessible)
    }
    /// Worth ticking: there is something to clean and Windows lets us look.
    pub fn cleanable(&self) -> bool {
        self.present() && self.accessible()
    }
    /// Ticking it asks first: it loses data and nobody said to stop asking, or
    /// (the free-space wipe) it is asked about every single time.
    pub fn needs_warning(&self, acknowledged: &[String]) -> bool {
        self.rule.confirm_every_time || (self.rule.risky && !acknowledged.contains(&self.rule.id))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub category: String,
    pub rows: Vec<Row>,
}

/// A group as the tree draws it.
#[derive(Debug, Clone, PartialEq)]
pub struct Shown<'a> {
    pub category: &'a str,
    pub rows: Vec<&'a Row>,
    /// How many rows the group has when nothing filters it.
    pub of: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tick {
    None,
    Some,
    All,
}

/// What is about to happen to the files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Quarantine,
    Recycle,
    Delete,
}

/// `removalModeFrom`: only the exact word deletes, and only an explicit `false`
/// turns Quarantine off.
pub fn saved_mode(settings: &Settings) -> Mode {
    if settings.rest.get("deepCleanRemoval").and_then(Value::as_str) == Some("delete") {
        Mode::Delete
    } else if settings.rest.get("autoQuarantine") == Some(&Value::Bool(false)) {
        Mode::Recycle
    } else {
        Mode::Quarantine
    }
}

/// A running (or finished) scan or clean.
#[derive(Debug, Clone, PartialEq)]
pub struct Run<T> {
    pub done: usize,
    pub total: usize,
    /// The rule that reported last: the row the tree highlights.
    pub current: Option<String>,
    pub progress: Option<(String, RuleProgress)>,
    /// What each rule reported, worded when drawn, so a line is always in the
    /// language on screen.
    pub log: Vec<T>,
}

impl<T> Default for Run<T> {
    fn default() -> Self {
        Run { done: 0, total: 0, current: None, progress: None, log: Vec::new() }
    }
}

impl<T> Run<T> {
    fn reported(&mut self, id: &str, line: T) {
        self.done += 1;
        self.current = Some(id.to_owned());
        self.progress = None;
        self.log.push(line);
    }
    fn ended(&mut self) {
        self.current = None;
        self.progress = None;
    }
}

/// A clean's size and its clock: what says how much is done and how long is
/// left. A rule of a few files and one of thousands are not the same wait.
#[derive(Debug, Clone, Default)]
struct Pace {
    files: BTreeMap<String, u64>,
    /// The rules that wipe free space, whose time their files say nothing about.
    wipes: BTreeSet<String>,
    began: u64,
    now: u64,
}

/// Before this much of a clean, or of its time, a guess is noise.
const GUESS_AFTER_MS: u64 = 3_000;
const GUESS_AFTER_SHARE: f64 = 0.02;
/// The guess is said in steps of this, so that it does not flicker.
const GUESS_STEP_MS: u64 = 5_000;
/// A measurement older than this is taken again when the screen opens: Simple
/// mode says "nothing needs cleaning right now" from it.
const OLD_SCAN_MS: u64 = 24 * 60 * 60 * 1000;

/// What a clean came to. Freed and moved stay two numbers: only the first is
/// space on the drive.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct CleanResult {
    pub freed_bytes: u64,
    pub moved_bytes: u64,
    pub results: Vec<RuleResult>,
    /// Stopped before every rule was cleaned.
    pub stopped: bool,
}

impl CleanResult {
    pub fn of(results: Vec<RuleResult>, stopped: bool) -> CleanResult {
        CleanResult {
            freed_bytes: results.iter().map(|r| r.freed_bytes).sum(),
            moved_bytes: results.iter().map(|r| r.moved_bytes).sum(),
            results,
            stopped,
        }
    }
    /// Where the moved files went: the Recycle Bin only when some rule says so
    /// and none made a Quarantine batch (`cleanOutcome`).
    pub fn moved_to_recycle_bin(&self) -> bool {
        self.results.iter().all(|r| r.quarantine_batch.is_none()) && self.results.iter().any(|r| r.recycled)
    }
    /// The Quarantine batches it made, one per rule that moved files.
    pub fn batches(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for dir in self.results.iter().filter_map(|r| r.quarantine_batch.as_ref()) {
            if !dir.is_empty() && !out.contains(dir) {
                out.push(dir.clone());
            }
        }
        out
    }
}

/// The rows as they read before a clean, for the Undo on its toast.
#[derive(Debug, Clone, PartialEq)]
struct Before {
    /// Batch folder → the rule whose files went there.
    batches: Vec<(String, String)>,
    rows: BTreeMap<String, Row>,
    scanned_at: Option<u64>,
}

/// What the rule list and the remembered scan said, read off the UI thread.
#[derive(Debug, Clone)]
pub struct Listed {
    pub rules: Result<Vec<Rule>, String>,
    pub memory: Memory,
}

#[derive(Debug, Clone)]
pub enum Msg {
    Listed(Arc<Listed>),
    /// Category → its program's icon.
    Icons(Arc<HashMap<String, IconImage>>),
    /// An event of the scan (or clean) with this number.
    Scanning(u64, Event),
    Cleaning(u64, Event),
    Preview,
    StopScan,
    Toggle(String),
    ToggleCategory(String),
    SelectEverything,
    /// The ticks Prune would choose, in place of these.
    SelectRecommended,
    ClearSelection,
    Filter(String),
    /// Fold or unfold a category.
    Fold(String),
    /// Show or hide the files a rule would take.
    Files(String),
    /// The footer's Clean: opens the confirm bar.
    Ask,
    CancelAsk,
    /// The confirm bar's choice, for this one run.
    DeleteNow(bool),
    Clean,
    /// The Dashboard's clean: these rules, as the setting says, whatever is ticked.
    CleanThese(Vec<String>),
    /// What it came to has been read.
    SeenQuick,
    StopClean,
    /// The warning's "Enable anyway", and whether to stop asking about it.
    WarningYes(bool),
    /// Its "Remember my choice" was ticked or cleared.
    WarningRemember(bool),
    WarningNo,
    CleanElevated,
    ElevatedDone(u64, ElevatedClean),
    OpenQuarantine,
    OpenJunk,
    OpenShred,
    /// Simple mode: tick or untick a rule of the short list.
    LeaveOut(String),
    /// Simple mode's "Clean recommended": the same question, about the short list.
    AskRecommended,
    /// Simple mode: the whole tree instead of the short list, or back.
    ReviewEverything(bool),
    /// An Undo brought these Quarantine batches back.
    Restored(Vec<String>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Read the rules and the remembered scan.
    Load,
    /// Read the category icons, once.
    LoadIcons,
    StartScan(u64),
    StopScan,
    /// `removal`: the confirm bar's choice when it differs from the setting.
    StartClean {
        number: u64,
        ids: Vec<String>,
        removal: Option<&'static str>,
    },
    StopClean,
    CleanElevated {
        number: u64,
        ids: Vec<String>,
    },
    /// Save one setting.
    Set(&'static str, Value),
    /// Write what is remembered between launches.
    Remember(Memory),
    /// A finished clean's toast. `undo` is empty where nothing can be brought back.
    SayCleaned {
        result: CleanResult,
        undo: Vec<String>,
    },
    SayFailed(String),
    OpenQuarantine,
    OpenJunk,
    OpenShred,
}

/// What "Clean recommended" would clean (`recommendedPlan`): only what is
/// recommended, loses nothing, is never asked about, and was measured and is not
/// empty.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Plan {
    pub ids: Vec<String>,
    pub bytes: u64,
    /// One of the sizes is from an earlier scan.
    pub from_cache: bool,
}

/// What `update` needs to know about the rest of the app.
pub struct Env<'a> {
    pub settings: &'a Settings,
    pub catalog: Catalog,
    pub now_ms: u64,
}

impl Env<'_> {
    fn list(&self, key: &str) -> Vec<String> {
        let list = self.settings.rest.get(key).and_then(Value::as_array);
        list.into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()
    }
    fn acknowledged(&self) -> Vec<String> {
        self.list("acknowledgedCleanWarnings")
    }
    fn hide_unavailable(&self) -> bool {
        self.settings.rest.get("hideUnavailableRules") == Some(&Value::Bool(true))
    }
}

/// What the ticked rules add up to. Unmeasured ones are counted, never summed as 0.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Total {
    pub bytes: u64,
    pub measured: usize,
    pub unmeasured: usize,
}

#[derive(Debug, Default)]
pub struct DeepClean {
    /// `None` until the rules have been read.
    pub groups: Option<Vec<Group>>,
    pub load_error: Option<String>,
    pub selected: BTreeSet<String>,
    /// Simple mode: rules of the short list the person unticked.
    pub left_out: BTreeSet<String>,
    /// Simple mode: "Review everything" was pressed.
    pub everything: bool,
    /// Numbers each look through the drive, apart from scans and cleans.
    /// What a clean asked about from the short list takes, so that the ticks of
    /// Full mode are neither used nor changed.
    short: Option<BTreeSet<String>>,
    pub folded: BTreeSet<String>,
    pub query: String,
    /// Rules whose file list is open.
    pub open_files: BTreeSet<String>,

    pub scan: Run<RuleScan>,
    pub scanning: bool,
    /// A scan finished, now or remembered: the sizes on screen mean something.
    pub has_scanned: bool,
    /// When the sizes on screen were measured, in milliseconds since 1970.
    pub scanned_at: Option<u64>,
    /// The tree is the remembered scan and nothing was scanned since.
    pub restored: bool,
    pub scan_error: Option<String>,

    pub clean: Run<RuleResult>,
    /// How far the clean has got, by the files each of its rules holds.
    pace: Pace,
    pub cleaning: bool,
    /// Stop was pressed: the rule being cleaned finishes, nothing after it starts.
    pub stopping: bool,
    /// What was ticked when the clean began: the tree shows only this meanwhile.
    pub receipt: Option<BTreeSet<String>>,
    pub clean_error: Option<String>,

    /// The confirm bar is open.
    pub confirming: bool,
    delete_now: bool,
    /// Rules waiting to be asked about, one dialog at a time.
    pub warnings: VecDeque<String>,
    /// "Remember my choice" on the open one. Each opens with it clear: a tick
    /// carried over would silence a warning nobody read.
    pub remember: bool,
    pub result: Option<CleanResult>,
    /// How far the result's figures have counted up, from 0 to 1; `None` once
    /// they stand at their totals, and where nothing may move.
    pub counted: Option<f32>,
    /// The clean that runs is the Dashboard's.
    quick: bool,
    /// What the Dashboard's clean came to, until it was read there.
    pub quick_result: Option<Result<CleanResult, String>>,
    pub elevating: bool,
    pub elevated_error: Option<String>,

    /// Decoded once: a handle made on every frame would hash its pixels each time.
    pub icons: HashMap<String, IconHandle>,
    icons_asked: bool,
    seeded: bool,
    /// The screen was opened, not only its rules read for the Dashboard.
    opened: bool,
    /// The scan that the first opening starts by itself is still owed.
    owes_scan: bool,
    /// The rules are being read because the screen was opened.
    opening: bool,
    /// Numbers each scan and clean, so a late answer is dropped.
    number: u64,
    /// What the sizes on screen depend on, to remember them under.
    fingerprint: String,
    remembered: Option<Scan>,
    undoable: VecDeque<Before>,
}

impl DeepClean {
    /// The screen was opened: the rules are read again each time, because
    /// Settings may have added or removed some.
    pub fn opened(&mut self) -> Vec<Effect> {
        self.owes_scan |= !self.opened;
        self.opened = true;
        self.opening = true;
        if self.busy() { Vec::new() } else { vec![Effect::Load] }
    }

    /// Reads the rules and the remembered scan for the Dashboard. No scan starts
    /// by itself: that is this screen's.
    pub fn preload(&self) -> Vec<Effect> {
        if self.groups.is_some() || self.busy() { Vec::new() } else { vec![Effect::Load] }
    }

    /// The recommended rules that were measured, and what they add up to (3.x
    /// `useJunkMeasure`): bytes and rules.
    pub fn junk(&self) -> (u64, usize) {
        let sizes = self.rows().filter(|r| r.rule.recommended && r.cleanable()).filter_map(Row::size);
        sizes.fold((0, 0), |(bytes, n), size| (bytes + size, n + 1))
    }

    pub fn plan(&self) -> Plan {
        let mut plan = Plan::default();
        if !self.has_scanned {
            return plan;
        }
        for row in self.safe_rows() {
            let bytes = row.size().unwrap_or(0);
            plan.ids.push(row.rule.id.clone());
            plan.bytes += bytes;
            plan.from_cache |= row.from_cache;
        }
        plan
    }

    /// The rules that lose nothing, are never asked about and hold something.
    pub fn safe_rows(&self) -> impl Iterator<Item = &Row> {
        let safe = |r: &&Row| r.rule.recommended && !r.rule.risky && !r.rule.confirm_every_time && r.cleanable();
        self.rows().filter(move |r| self.has_scanned && safe(r) && r.size().is_some_and(|b| b > 0))
    }

    /// What "Clean recommended" takes in Simple mode: the plan less what was unticked.
    pub fn recommended_plan(&self) -> Plan {
        let mut plan = Plan::default();
        for row in self.safe_rows().filter(|r| !self.left_out.contains(&r.rule.id)) {
            plan.ids.push(row.rule.id.clone());
            plan.bytes += row.size().unwrap_or(0);
            plan.from_cache |= row.from_cache;
        }
        plan
    }

    /// The rules a question or a clean is about: the short list's, else the ticks.
    fn chosen(&self) -> &BTreeSet<String> {
        self.short.as_ref().filter(|_| self.confirming).unwrap_or(&self.selected)
    }

    pub fn busy(&self) -> bool {
        self.scanning || self.cleaning || self.elevating
    }

    pub fn rows(&self) -> impl Iterator<Item = &Row> {
        self.groups.iter().flatten().flat_map(|g| &g.rows)
    }

    fn row(&self, id: &str) -> Option<&Row> {
        self.rows().find(|r| r.rule.id == id)
    }

    fn row_mut(&mut self, id: &str) -> Option<&mut Row> {
        self.groups.iter_mut().flatten().flat_map(|g| &mut g.rows).find(|r| r.rule.id == id)
    }

    /// The rule the warning is about.
    pub fn warning(&self) -> Option<&Row> {
        self.row(self.warnings.front()?)
    }

    pub fn total(&self) -> Total {
        let mut t = Total::default();
        for row in self.rows().filter(|r| self.chosen().contains(&r.rule.id)) {
            match row.size() {
                Some(bytes) => {
                    t.bytes += bytes;
                    t.measured += 1;
                }
                None => t.unmeasured += 1,
            }
        }
        t
    }

    pub fn wipe_selected(&self) -> bool {
        self.rows().any(|r| r.rule.confirm_every_time && self.chosen().contains(&r.rule.id))
    }

    /// Clean needs a measured size among the ticked rules, or the wipe, which
    /// never has one.
    pub fn can_clean(&self) -> bool {
        self.groups.is_some()
            && self.has_scanned
            && !self.busy()
            && !self.chosen().is_empty()
            && (self.total().measured > 0 || self.wipe_selected())
    }

    /// A ticked size is from an earlier scan: the confirm bar says so.
    pub fn selected_from_cache(&self) -> bool {
        self.rows().any(|r| r.from_cache && self.chosen().contains(&r.rule.id))
    }

    /// The rules Windows would not let the scan look into.
    pub fn unreadable(&self) -> Vec<String> {
        self.rows().filter(|r| !r.accessible()).map(|r| r.rule.id.clone()).collect()
    }

    /// The biggest files among the ticked rules: named where a clean cannot be undone.
    pub fn biggest(&self, n: usize) -> Vec<&TopFile> {
        let ticked = self.rows().filter(|r| self.chosen().contains(&r.rule.id));
        let mut files: Vec<&TopFile> = ticked.filter_map(|r| r.files.as_ref()).flatten().collect();
        files.sort_by_key(|f| std::cmp::Reverse(f.size_bytes));
        files.truncate(n);
        files
    }

    /// What this run would do with the files: the setting, or the confirm bar's choice.
    pub fn mode(&self, settings: &Settings) -> Mode {
        match (self.delete_now && self.confirming, saved_mode(settings)) {
            (true, _) => Mode::Delete,
            (false, Mode::Delete) if self.confirming => Mode::Quarantine,
            (false, saved) => saved,
        }
    }

    /// Rules left out because they do not apply to this PC.
    pub fn hidden(&self, env: &Env) -> usize {
        if env.hide_unavailable() { self.rows().filter(|r| !r.present()).count() } else { 0 }
    }

    /// A filter is narrowing the tree. It is a view: it changes no tick.
    pub fn filtering(&self) -> bool {
        !self.cleaning && !self.query.trim().is_empty()
    }

    /// The rows the tree draws. While a clean runs, only what is being cleaned.
    pub fn shown(&self, env: &Env) -> Vec<Shown<'_>> {
        let hide = env.hide_unavailable();
        let needle = self.query.trim().to_lowercase();
        let mut out = Vec::new();
        for group in self.groups.iter().flatten() {
            let applies: Vec<&Row> = group.rows.iter().filter(|r| !hide || r.present()).collect();
            let of = applies.len();
            let rows: Vec<&Row> = if let (true, Some(receipt)) = (self.cleaning, &self.receipt) {
                applies.into_iter().filter(|r| receipt.contains(&r.rule.id)).collect()
            } else if !self.filtering() || words::category_matches(&env.catalog, &group.category, &needle) {
                applies
            } else {
                applies.into_iter().filter(|r| words::rule_matches(&env.catalog, &r.rule, &needle)).collect()
            };
            if !rows.is_empty() {
                out.push(Shown { category: &group.category, rows, of });
            }
        }
        let order = self.categories(env);
        out.sort_by_key(|g| order.iter().position(|c| *c == g.category));
        out
    }

    /// Every category, in the order Edit layout has them.
    pub fn categories(&self, env: &Env) -> Vec<&str> {
        let own: Vec<&str> = self.groups.iter().flatten().map(|g| g.category.as_str()).collect();
        crate::layout::group_order(env.settings, crate::screen::Screen::DeepClean, &own)
    }

    pub fn tick(&self, rows: &[&Row]) -> Tick {
        match rows.iter().filter(|r| self.selected.contains(&r.rule.id)).count() {
            0 => Tick::None,
            n if n == rows.len() => Tick::All,
            _ => Tick::Some,
        }
    }

    pub fn update(&mut self, msg: Msg, env: &Env) -> Vec<Effect> {
        let before = self.selected.clone();
        let asked = self.warnings.front().cloned();
        let mut out = Vec::new();
        self.apply(msg, env, &mut out);
        if self.warnings.front() != asked.as_ref() {
            self.remember = false;
        }
        if self.selected != before {
            self.save_selection(env, &mut out);
        }
        out
    }

    fn apply(&mut self, msg: Msg, env: &Env, out: &mut Vec<Effect>) {
        match msg {
            Msg::Listed(listed) => {
                self.listed(&listed, env, out);
                if self.groups.is_some() && !self.icons_asked {
                    self.icons_asked = true;
                    out.push(Effect::LoadIcons);
                }
            }
            Msg::Icons(found) => {
                let handle = |i: &IconImage| IconHandle::Raster(Handle::from_rgba(i.width, i.height, i.rgba.clone()));
                self.icons = found.iter().map(|(category, i)| (category.clone(), handle(i))).collect();
            }
            Msg::Scanning(number, event) if self.scanning && number == self.number => self.scan_event(event, env, out),
            Msg::Cleaning(number, event) if self.cleaning && number == self.number => self.clean_event(event, env, out),
            Msg::ElevatedDone(number, done) if self.elevating && number == self.number => {
                self.elevated_done(done, env, out);
            }
            // Answers of a scan that was stopped or replaced.
            Msg::Scanning(..) | Msg::Cleaning(..) | Msg::ElevatedDone(..) => {}

            Msg::Preview => {
                if self.groups.is_some() && !self.busy() {
                    self.result = None;
                    self.start_scan(env, out);
                }
            }
            Msg::StopScan => {
                if self.scanning {
                    out.push(Effect::StopScan);
                    self.end_scan();
                    if self.has_scanned {
                        self.prune_selection();
                    }
                }
            }

            Msg::Toggle(id) => {
                if self.cleaning {
                    return;
                }
                let Some(row) = self.row(&id) else { return };
                if self.selected.contains(&id) {
                    self.selected.remove(&id);
                } else if row.needs_warning(&env.acknowledged()) {
                    self.warnings = VecDeque::from([id]);
                } else {
                    self.selected.insert(id);
                }
            }
            Msg::ToggleCategory(category) => self.toggle_category(&category, env),
            Msg::SelectEverything => {
                if !self.cleaning {
                    let known = env.acknowledged();
                    let ids = self.rows().filter(|r| r.cleanable() && !r.needs_warning(&known));
                    self.selected = ids.map(|r| r.rule.id.clone()).collect();
                }
            }
            Msg::SelectRecommended => {
                if !self.cleaning {
                    self.selected = self.rows().filter(|r| r.recommended()).map(|r| r.rule.id.clone()).collect();
                }
            }
            Msg::ClearSelection => {
                if !self.cleaning {
                    self.selected.clear();
                }
            }
            Msg::Filter(text) => self.query = text,
            Msg::Fold(category) => {
                // The chevron does nothing while a filter or a clean decides what is open.
                if !self.cleaning && !self.filtering() {
                    if !self.folded.remove(&category) {
                        self.folded.insert(category);
                    }
                    out.push(Effect::Remember(self.memory()));
                }
            }
            Msg::Files(id) => {
                if !self.open_files.remove(&id) {
                    self.open_files.insert(id);
                }
            }

            Msg::LeaveOut(id) => {
                if !self.cleaning {
                    if !self.left_out.remove(&id) {
                        self.left_out.insert(id);
                    }
                    // The question follows the list, and goes with the last tick.
                    if self.short.is_some() {
                        let ids: BTreeSet<String> = self.recommended_plan().ids.into_iter().collect();
                        self.confirming &= !ids.is_empty();
                        self.short = self.confirming.then_some(ids);
                    }
                }
            }
            Msg::AskRecommended => {
                let ids: BTreeSet<String> = self.recommended_plan().ids.into_iter().collect();
                if !ids.is_empty() && !self.busy() {
                    self.short = Some(ids);
                    self.confirming = true;
                    self.delete_now = saved_mode(env.settings) == Mode::Delete;
                }
            }
            Msg::ReviewEverything(yes) => {
                if !self.cleaning {
                    self.everything = yes;
                    self.confirming = false;
                    self.short = None;
                }
            }
            Msg::Ask => {
                self.short = None;
                if self.can_clean() {
                    self.confirming = true;
                    self.delete_now = saved_mode(env.settings) == Mode::Delete;
                }
            }
            Msg::CancelAsk => {
                if !self.cleaning {
                    self.confirming = false;
                    self.short = None;
                }
            }
            Msg::DeleteNow(yes) => {
                // Once it runs, the choice that mattered was already made.
                if self.confirming && !self.cleaning {
                    self.delete_now = yes;
                }
            }
            Msg::Clean => self.start_clean(env, out),
            Msg::CleanThese(ids) => {
                let ids: BTreeSet<String> = ids.into_iter().filter(|id| self.row(id).is_some()).collect();
                if !ids.is_empty() && !self.busy() {
                    self.confirming = false;
                    self.short = None;
                    self.quick = true;
                    self.quick_result = None;
                    self.run_clean(ids, None, out);
                }
            }
            Msg::SeenQuick => self.quick_result = None,
            Msg::StopClean => {
                if self.cleaning && !self.stopping {
                    self.stopping = true;
                    out.push(Effect::StopClean);
                }
            }

            Msg::WarningYes(remember) => {
                let Some(id) = self.warnings.pop_front() else { return };
                let every_time = self.row(&id).is_some_and(|r| r.rule.confirm_every_time);
                let mut known = env.acknowledged();
                if remember && !every_time && !known.contains(&id) {
                    known.push(id.clone());
                    out.push(Effect::Set("acknowledgedCleanWarnings", known.into()));
                }
                self.selected.insert(id);
            }
            Msg::WarningRemember(yes) => self.remember = yes,
            Msg::WarningNo => {
                self.warnings.pop_front();
            }

            Msg::CleanElevated => {
                let ids = self.unreadable();
                if !ids.is_empty() && !self.busy() {
                    self.elevating = true;
                    self.elevated_error = None;
                    self.number += 1;
                    out.push(Effect::CleanElevated { number: self.number, ids });
                }
            }
            Msg::OpenQuarantine => out.push(Effect::OpenQuarantine),
            Msg::OpenJunk if !self.cleaning => out.push(Effect::OpenJunk),
            Msg::OpenShred if !self.cleaning => out.push(Effect::OpenShred),
            Msg::OpenJunk | Msg::OpenShred => {}
            Msg::Restored(dirs) => self.restored_batches(&dirs, out),
        }
    }

    // ------------------------------------------------------------ the rules

    fn listed(&mut self, listed: &Listed, env: &Env, out: &mut Vec<Effect>) {
        // One that lands while the rows are in use changes nothing under them.
        if self.busy() {
            return;
        }
        let rules = match &listed.rules {
            Ok(rules) => rules,
            Err(why) => {
                self.load_error = Some(why.clone());
                return;
            }
        };
        self.load_error = None;
        let first = self.groups.is_none();
        let ids: BTreeSet<&str> = rules.iter().map(|r| r.id.as_str()).collect();
        let same = !first && self.rows().map(|r| r.rule.id.as_str()).collect::<BTreeSet<_>>() == ids;
        let mut old: BTreeMap<String, Row> =
            if same { self.rows().map(|r| (r.rule.id.clone(), r.clone())).collect() } else { BTreeMap::new() };
        let mut groups: Vec<Group> = Vec::new();
        for rule in rules {
            let row = match old.remove(&rule.id) {
                Some(row) => Row { rule: rule.clone(), ..row },
                None => Row::listed(rule.clone()),
            };
            match groups.iter_mut().find(|g| g.category == rule.category) {
                Some(group) => group.rows.push(row),
                None => groups.push(Group { category: rule.category.clone(), rows: vec![row] }),
            }
        }
        self.groups = Some(groups);
        let owed = std::mem::take(&mut self.owes_scan);
        let opening = std::mem::take(&mut self.opening);
        let old = |at: Option<u64>| opening && at.is_some_and(|at| env.now_ms.saturating_sub(at) >= OLD_SCAN_MS);
        if same {
            if (owed && !self.has_scanned) || old(self.scanned_at) {
                self.start_scan(env, out);
            }
            return;
        }
        // A rule was added or removed since the scan: it would hide the new one
        // or keep one that is gone, so the rows wait, unmeasured, for a Preview.
        self.has_scanned = false;
        self.scanned_at = None;
        self.restored = false;
        self.fingerprint = fingerprint(rules, env.settings, VERSION);
        if !first {
            if owed {
                self.start_scan(env, out);
            }
            return;
        }

        self.folded.clone_from(&listed.memory.folded);
        self.remembered.clone_from(&listed.memory.scan);
        self.seed_selection(env);
        match listed.memory.fresh_scan(&self.fingerprint) {
            Some(scan) if self.lay_over(scan) => {
                self.has_scanned = true;
                self.restored = true;
                self.scanned_at = Some(scan.saved_at);
                self.prune_selection();
                if old(self.scanned_at) {
                    self.start_scan(env, out);
                }
            }
            _ if owed => self.start_scan(env, out),
            _ => {}
        }
    }

    /// Puts a remembered scan's sizes on the rows. `false` when it knows none of them.
    fn lay_over(&mut self, scan: &Scan) -> bool {
        let mut any = false;
        for row in self.groups.iter_mut().flatten().flat_map(|g| &mut g.rows) {
            if let Some(m) = scan.rules.get(&row.rule.id) {
                row.measured = Some(m.clone());
                row.from_cache = true;
                any = true;
            }
        }
        any
    }

    // -------------------------------------------------------- the selection

    fn recommended(&self) -> BTreeSet<String> {
        self.rows().filter(|r| r.rule.recommended && r.cleanable()).map(|r| r.rule.id.clone()).collect()
    }

    /// The first ticks: what was saved, else what Prune recommends.
    fn seed_selection(&mut self, env: &Env) {
        if self.seeded {
            return;
        }
        self.seeded = true;
        if !self.selected.is_empty() {
            return;
        }
        let saved = env.list("deepCleanSelection");
        self.selected =
            if saved.is_empty() { self.recommended() } else { self.without_every_time(saved.into_iter().collect()) };
    }

    /// The wipe is chosen each time or not at all: no saved tick may hold it.
    fn without_every_time(&self, mut ids: BTreeSet<String>) -> BTreeSet<String> {
        for row in self.rows().filter(|r| r.rule.confirm_every_time) {
            ids.remove(&row.rule.id);
        }
        ids
    }

    fn save_selection(&self, env: &Env, out: &mut Vec<Effect>) {
        // Read for the Dashboard, nobody has seen what is ticked.
        if self.groups.is_none() || !self.opened {
            return;
        }
        let ids = self.without_every_time(self.selected.clone());
        let saved: BTreeSet<String> = env.list("deepCleanSelection").into_iter().collect();
        if ids != saved {
            out.push(Effect::Set("deepCleanSelection", ids.into_iter().collect::<Vec<_>>().into()));
        }
    }

    /// After a scan: what turned out not to be here, or not readable, is unticked.
    fn prune_selection(&mut self) {
        let valid: BTreeSet<String> = self.rows().filter(|r| r.cleanable()).map(|r| r.rule.id.clone()).collect();
        if valid.is_empty() {
            return;
        }
        self.selected.retain(|id| valid.contains(id));
        if self.selected.is_empty() {
            self.selected = self.recommended();
        }
    }

    /// Ticks a whole application, or clears it: only the rows on screen. A rule
    /// that loses data is asked about, one after another, and the wipe is never
    /// reached from here.
    fn toggle_category(&mut self, category: &str, env: &Env) {
        if self.cleaning {
            return;
        }
        let known = env.acknowledged();
        let shown = self.shown(env);
        let Some(group) = shown.iter().find(|g| g.category == category) else { return };
        let mut tick = Vec::new();
        let mut ask = VecDeque::new();
        let clear = self.tick(&group.rows) != Tick::None;
        for row in &group.rows {
            let id = row.rule.id.clone();
            if clear {
                tick.push(id);
            } else if row.rule.confirm_every_time {
                continue;
            } else if row.needs_warning(&known) {
                ask.push_back(id);
            } else {
                tick.push(id);
            }
        }
        if clear {
            self.selected.retain(|id| !tick.contains(id));
            self.warnings.clear();
        } else {
            self.selected.extend(tick);
            if !ask.is_empty() {
                self.warnings = ask;
            }
        }
    }

    // ------------------------------------------------------------- the scan

    fn start_scan(&mut self, env: &Env, out: &mut Vec<Effect>) {
        self.number += 1;
        self.scan = Run::default();
        self.scanning = true;
        self.scan_error = None;
        self.restored = false;
        self.confirming = false;
        // Taken now: its sizes belong to the settings it started under, even if
        // they change before it ends.
        let rules: Vec<Rule> = self.rows().map(|r| r.rule.clone()).collect();
        self.fingerprint = fingerprint(&rules, env.settings, VERSION);
        out.push(Effect::StartScan(self.number));
    }

    fn end_scan(&mut self) {
        self.scanning = false;
        self.scan.ended();
    }

    fn scan_event(&mut self, event: Event, env: &Env, out: &mut Vec<Effect>) {
        match event {
            Event::Start { total } => self.scan.total = total,
            Event::Scanned(mut found) => {
                let files = found.files.take();
                if let Some(row) = self.row_mut(&found.id) {
                    row.measured = Some(Measured::from(&*found));
                    row.from_cache = false;
                    row.files = files;
                }
                let id = found.id.clone();
                self.scan.reported(&id, *found);
            }
            Event::Progress { id, progress } => self.scan.progress = Some((id, progress)),
            Event::ScanDone(done) => {
                self.end_scan();
                // Only a complete scan is worth remembering: a short one leaves
                // rows that would look measured and never were.
                if !done.aborted && self.scan.done > 0 && self.scan.done >= self.scan.total {
                    self.has_scanned = true;
                    self.scanned_at = Some(env.now_ms);
                    self.remember(out);
                }
                if self.has_scanned {
                    self.prune_selection();
                }
            }
            Event::Error(why) => {
                self.end_scan();
                self.scan_error = Some(why);
                self.has_scanned = true;
                self.prune_selection();
            }
            Event::Cleaned { .. } | Event::CleanDone(_) => {}
        }
    }

    fn memory(&self) -> Memory {
        Memory { scan: self.remembered.clone(), folded: self.folded.clone() }
    }

    fn remember(&mut self, out: &mut Vec<Effect>) {
        let Some(saved_at) = self.scanned_at else { return };
        let rules = self.rows().filter_map(|r| Some((r.rule.id.clone(), r.measured.clone()?))).collect();
        self.remembered = Some(Scan { saved_at, fingerprint: self.fingerprint.clone(), rules });
        out.push(Effect::Remember(self.memory()));
    }

    // ------------------------------------------------------------ the clean

    fn start_clean(&mut self, env: &Env, out: &mut Vec<Effect>) {
        if !self.confirming || !self.can_clean() {
            return;
        }
        let removal = match (self.mode(env.settings), saved_mode(env.settings)) {
            (Mode::Delete, _) => Some("delete"),
            (_, Mode::Delete) => Some("quarantine"),
            _ => None,
        };
        self.quick = false;
        self.run_clean(self.chosen().clone(), removal, out);
    }

    fn run_clean(&mut self, chosen: BTreeSet<String>, removal: Option<&'static str>, out: &mut Vec<Effect>) {
        // In the tree's order, so the log reads down the list.
        let ids = self.rows().map(|r| r.rule.id.clone()).filter(|id| chosen.contains(id)).collect();
        self.number += 1;
        self.clean = Run { total: chosen.len(), ..Run::default() };
        let files = |id: &String| self.row(id).and_then(|r| r.measured.as_ref()?.file_count).unwrap_or(0).max(1);
        let wipes = |id: &&String| {
            self.row(id).is_some_and(|r| r.rule.actions.iter().any(|a| matches!(a, Action::WipeFreespace)))
        };
        self.pace = Pace {
            files: chosen.iter().map(|id| (id.clone(), files(id))).collect(),
            wipes: chosen.iter().filter(wipes).cloned().collect(),
            ..Pace::default()
        };
        self.cleaning = true;
        self.stopping = false;
        self.clean_error = None;
        self.receipt = Some(chosen);
        out.push(Effect::StartClean { number: self.number, ids, removal });
    }

    /// Of the running clean, 0 to 1.
    fn cleaned_share(&self) -> f64 {
        let all: u64 = self.pace.files.values().sum();
        if all == 0 {
            return 0.0;
        }
        let done: u64 = self.clean.log.iter().filter_map(|r| self.pace.files.get(&r.id)).sum();
        // The rule under way, as far as it says it is.
        let inside = match &self.clean.progress {
            Some((id, RuleProgress::Remove { done, total })) if *total > 0 => {
                self.pace.files.get(id).map_or(0.0, |n| *n as f64 * (*done as f64 / *total as f64))
            }
            _ => 0.0,
        };
        ((done as f64 + inside) / all as f64).min(1.0)
    }

    pub fn cleaned_percent(&self) -> u32 {
        (self.cleaned_share() * 100.0) as u32
    }

    /// The share as a bar draws it.
    pub fn cleaned_permille(&self) -> usize {
        (self.cleaned_share() * 1000.0) as usize
    }

    /// At the pace so far; `None` while there is too little to go by, and when
    /// there is nothing left to wait for.
    pub fn time_left_ms(&self) -> Option<u64> {
        let (share, spent) = (self.cleaned_share(), self.pace.now.saturating_sub(self.pace.began));
        let wiping = self.pace.wipes.iter().any(|id| self.clean.log.iter().all(|r| &r.id != id));
        if !self.cleaning || wiping || spent < GUESS_AFTER_MS || !(GUESS_AFTER_SHARE..1.0).contains(&share) {
            return None;
        }
        let left = (spent as f64 * (1.0 - share) / share) as u64;
        Some(left.div_ceil(GUESS_STEP_MS).max(1) * GUESS_STEP_MS)
    }

    fn clean_event(&mut self, event: Event, env: &Env, out: &mut Vec<Effect>) {
        self.pace.now = env.now_ms;
        if matches!(event, Event::Start { .. }) {
            self.pace.began = env.now_ms;
        }
        match event {
            Event::Start { total } => self.clean.total = total,
            Event::Cleaned { result, .. } => {
                let id = result.id.clone();
                self.clean.reported(&id, *result);
            }
            Event::Progress { id, progress } => self.clean.progress = Some((id, progress)),
            Event::CleanDone(done) => {
                let result = CleanResult::of(done.results, done.aborted);
                let deletes = self.mode(env.settings) == Mode::Delete;
                let short = self.short.take().is_some();
                self.end_clean();
                self.settle(&result, deletes, out);
                if std::mem::take(&mut self.quick) {
                    self.quick_result = Some(Ok(result));
                    return;
                }
                if !result.stopped && !short {
                    self.selected.clear();
                }
                self.result = Some(result);
            }
            Event::Error(why) => {
                // What the earlier rules did is done: the rows must not still
                // offer it.
                let result = CleanResult::of(std::mem::take(&mut self.clean.log), true);
                self.end_clean();
                if std::mem::take(&mut self.quick) {
                    self.quick_result = Some(Err(why));
                } else {
                    self.clean_error = Some(why);
                }
                self.settle_rows(&result, out);
            }
            Event::Scanned(_) | Event::ScanDone(_) => {}
        }
    }

    fn end_clean(&mut self) {
        self.cleaning = false;
        self.stopping = false;
        self.confirming = false;
        self.receipt = None;
        self.clean.ended();
    }

    /// Brings the rows up to date with what a clean reported, remembers that, and
    /// says how it went, with an Undo where the files can come back.
    fn settle(&mut self, result: &CleanResult, deletes: bool, out: &mut Vec<Effect>) {
        // "Delete now" keeps nothing; a batch a rule made beside it (a registry
        // backup) is not the files.
        let undo = if deletes { Vec::new() } else { result.batches() };
        if !undo.is_empty() {
            let pairs = result.results.iter().filter_map(|r| Some((r.quarantine_batch.clone()?, r.id.clone())));
            let batches: Vec<(String, String)> = pairs.collect();
            let rows = batches.iter().filter_map(|(_, id)| Some((id.clone(), self.row(id)?.clone()))).collect();
            self.undoable.push_back(Before { batches, rows, scanned_at: self.scanned_at });
            if self.undoable.len() > UNDOABLE {
                self.undoable.pop_front();
            }
        }
        self.settle_rows(result, out);
        out.push(Effect::SayCleaned { result: result.clone(), undo });
    }

    fn settle_rows(&mut self, result: &CleanResult, out: &mut Vec<Effect>) {
        let mut changed = false;
        for r in &result.results {
            let Some(row) = self.row_mut(&r.id) else { continue };
            let Some(old) = &row.measured else { continue };
            let new = old.settled(&row.rule, r);
            if new != *old {
                row.measured = Some(new);
                row.from_cache = false;
                row.files = None;
                changed = true;
            }
        }
        // Files this clean sent to the Recycle Bin are in it now, whether or not it
        // was emptied first.
        if result.results.iter().any(|r| r.recycled) {
            for row in self
                .groups
                .iter_mut()
                .flatten()
                .flat_map(|g| &mut g.rows)
                .filter(|r| r.rule.actions.contains(&Action::RecycleBinEmpty))
            {
                if let Some(old) = &row.measured {
                    row.measured = Some(old.unmeasured());
                    row.from_cache = false;
                    changed = true;
                }
            }
        }
        if changed {
            self.remember(out);
        }
    }

    /// Puts the rows an Undo has just brought back to how they read before that
    /// clean, unless a scan has measured the real disk since.
    fn restored_batches(&mut self, dirs: &[String], out: &mut Vec<Effect>) {
        let mut changed = false;
        for before in std::mem::take(&mut self.undoable) {
            let back: Vec<&String> =
                before.batches.iter().filter(|(dir, _)| dirs.contains(dir)).map(|(_, id)| id).collect();
            if back.is_empty() {
                self.undoable.push_back(before);
                continue;
            }
            if before.scanned_at != self.scanned_at {
                continue;
            }
            for id in back {
                if let (Some(old), Some(row)) = (before.rows.get(id), self.row_mut(id)) {
                    *row = old.clone();
                    changed = true;
                }
            }
        }
        if changed {
            self.remember(out);
        }
    }

    // ------------------------------------------------------ as administrator

    fn elevated_done(&mut self, done: ElevatedClean, env: &Env, out: &mut Vec<Effect>) {
        self.elevating = false;
        match done {
            ElevatedClean::Done { results, .. } => {
                let result = CleanResult::of(results, false);
                self.settle(&result, saved_mode(env.settings) == Mode::Delete, out);
            }
            // Saying no to Windows is an answer, not an error.
            ElevatedClean::Cancelled => {}
            ElevatedClean::Failed(why) => {
                out.push(Effect::SayFailed(why.clone()));
                self.elevated_error = Some(why);
            }
        }
    }
}
