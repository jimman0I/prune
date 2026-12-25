//! The uninstall dialog's state (3.x `UninstallModal.jsx`): confirm, run
//! the program's own uninstaller, scan for what it left, review, remove,
//! and the summary.
//!
//! `update` changes the state and answers `Effect`s: the work to start (the
//! uninstaller, a scan, a removal), the history to write, the toast to show,
//! the dialog to close. The screen turns effects into background work, and
//! the work's answers come back as `Msg`s carrying the dialog's
//! `generation`: an answer for a dialog that was closed or replaced since
//! is dropped (3.x `alive`). Each step only accepts the message that starts
//! it, so a second click cannot start a second uninstall, scan or removal
//! (3.x `useSingleFlight`).
use std::collections::BTreeSet;
use std::path::PathBuf;

use prune_core::leftovers::model::{Anchors, Confidence, ScanMode, ScanResult};
use prune_core::programs::model::{Program, Source};
use prune_core::removal::leftovers::RemovalOutcome;
use prune_core::removal::model::{Destination, RemovalRequest};
use prune_core::uninstall::model::{PreStep, RestorePointResult, UninstallEvent};
use prune_core::uninstall::options::UninstallOptions;
use prune_core::uninstall::restore_point::PROTECTION_OFF;
use prune_core::uninstall::wizard::WizardEvent;
use serde_json::{Map, Value, json};

use super::flow::{
    anchors_for, batch_dir_of, derive_search_term, preselect_keys, removal_fields, selection_to_removal, tier_of,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    Confirm,
    Uninstalling,
    StillInstalled,
    NoScan,
    ReadyToScan,
    Scanning,
    Review,
    Removing,
    Done,
}

/// Turning System Protection on, offered where it being off cost a restore point.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Protect {
    #[default]
    Unasked,
    Turning,
    On,
    Failed(String),
}

impl Protect {
    /// Asks, when `point` is missing for that reason and nothing is under way.
    pub(super) fn ask(&mut self, point: Option<&RestorePointResult>) -> bool {
        let off = point.is_some_and(|p| p.reason.as_deref() == Some(PROTECTION_OFF));
        let free = matches!(self, Protect::Unasked | Protect::Failed(_));
        if off && free {
            *self = Protect::Turning;
        }
        off && free
    }

    pub(super) fn answer(&mut self, answer: Result<(), String>) {
        if *self == Protect::Turning {
            *self = answer.map_or_else(Protect::Failed, |()| Protect::On);
        }
    }
}

/// A leftover scan to run.
#[derive(Debug, Clone, PartialEq)]
pub struct ScanJob {
    pub name: String,
    pub publisher: String,
    pub mode: ScanMode,
    pub anchors: Anchors,
    pub self_id: Option<String>,
    /// The install monitor's record of this program, when there is one.
    pub trace: Option<PathBuf>,
}

/// A forced scan: by an edited name, for a program whose uninstaller cannot
/// run or did not remove it.
#[derive(Debug, Clone, PartialEq)]
pub struct ForcedJob {
    pub name: String,
    pub publisher: String,
    pub registry_key: Option<String>,
    pub mode: ScanMode,
    pub anchors: Anchors,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Uninstall {
        program_id: String,
        /// The dialog's tick: it wins over the setting for this run.
        restore_point: bool,
        generation: u64,
    },
    /// Wake the dialog after `STALL` while the uninstaller runs.
    Stall {
        generation: u64,
    },
    TurnOnProtection {
        generation: u64,
    },
    Scan {
        job: ScanJob,
        generation: u64,
    },
    ForcedScan {
        job: ForcedJob,
        generation: u64,
    },
    Remove {
        request: RemovalRequest,
        generation: u64,
    },
    /// A new history entry; its id comes back as `Msg::HistoryId`.
    RecordHistory {
        fields: Value,
        generation: u64,
    },
    PatchHistory {
        id: String,
        fields: Value,
    },
    SaveScanMode(ScanMode),
    /// Leftovers went to Quarantine: say so, with an Undo for this batch.
    OfferUndo {
        program_name: String,
        batch: PathBuf,
    },
    /// `uninstalled` when the program's own uninstaller ran (the list to
    /// read again).
    Close {
        uninstalled: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Start,
    Event(u64, UninstallEvent),
    Uninstalled(u64, Result<(), String>),
    Stall(u64),
    TurnOnProtection,
    ProtectionAnswer(u64, Result<(), String>),
    Scan,
    ForcedScan,
    Scanned(u64, Result<Box<ScanResult>, String>),
    Toggle(String),
    /// Select all of a tier's removable rows, or clear them when all are
    /// selected (`None`: an untiered scan's one list).
    BulkSelect(Option<Confidence>),
    /// Fold or unfold one group of one tier (`"<tier>:<group>"`).
    ToggleGroup(String),
    Confirm,
    Removed(u64, Result<Box<RemovalOutcome>, String>),
    HistoryId(u64, Option<String>),
    SearchTerm(String),
    AutoRemove(bool),
    /// Whether this run makes a restore point first; the setting is not touched.
    RestorePoint(bool),
    ChooseScanMode(ScanMode),
    Close,
}

#[derive(Debug, Clone)]
pub struct Uninstall {
    pub program: Program,
    pub running: bool,
    pub opts: UninstallOptions,
    pub trace: Option<PathBuf>,
    pub generation: u64,
    /// The program's uninstaller cannot run: a forced scan from the start.
    pub broken: bool,
    /// A folder Windows does not list (the forced-removal dialog).
    pub standalone: bool,
    pub step: Step,
    pub scan: Option<ScanResult>,
    pub selected: BTreeSet<String>,
    /// Groups folded or unfolded by hand; the rest follow the default
    /// (every tier open but Possible).
    pub open_groups: std::collections::BTreeMap<String, bool>,
    pub removal: Option<RemovalOutcome>,
    pub error: Option<String>,
    pub auto_remove: bool,
    pub search_term: String,
    pub mode_choice: Option<ScanMode>,
    /// A catalog key for the step running before the uninstaller.
    pub progress_title: Option<&'static str>,
    pub wizard: Option<WizardEvent>,
    pub stalled: bool,
    history_id: Option<String>,
    restore_point: Option<RestorePointResult>,
    pub protect: Protect,
    registry_backup: Option<String>,
    still_installed: bool,
    failure: Option<String>,
    uninstalled: bool,
    /// The scan in flight is a forced one (its failure goes back to the start).
    forced: bool,
}

impl Uninstall {
    /// The restore point this run asked for and did not get.
    pub fn restore_point_missing(&self) -> Option<&RestorePointResult> {
        self.restore_point.as_ref().filter(|r| !r.created)
    }

    pub fn new(
        program: Program,
        running: bool,
        opts: UninstallOptions,
        trace: Option<PathBuf>,
        generation: u64,
    ) -> Self {
        let broken = program.is_orphaned();
        let search_term = derive_search_term(&program.name);
        Uninstall {
            program,
            running,
            opts,
            trace,
            generation,
            broken,
            standalone: false,
            step: Step::Confirm,
            scan: None,
            selected: BTreeSet::new(),
            open_groups: Default::default(),
            removal: None,
            error: None,
            auto_remove: false,
            search_term,
            mode_choice: None,
            progress_title: None,
            wizard: None,
            stalled: false,
            history_id: None,
            restore_point: None,
            protect: Protect::Unasked,
            registry_backup: None,
            still_installed: false,
            failure: None,
            uninstalled: false,
            forced: false,
        }
    }

    /// A folder Windows does not list: always the forced path, scanned
    /// Advanced, and its mode never saved as the default.
    pub fn standalone(program: Program, opts: UninstallOptions, generation: u64) -> Self {
        Uninstall {
            broken: true,
            standalone: true,
            mode_choice: Some(ScanMode::Advanced),
            ..Uninstall::new(program, false, opts, None, generation)
        }
    }

    pub fn scan_mode(&self) -> ScanMode {
        self.mode_choice.unwrap_or(self.opts.scan_mode)
    }

    pub fn destination(&self) -> Destination {
        self.opts.destination
    }

    /// Only Quarantine can be undone, so only Quarantine may skip the review.
    pub fn auto_remove_offered(&self) -> bool {
        self.destination() == Destination::Quarantine
    }

    /// Working rather than waiting on the person: the uninstaller running
    /// (until it has run for `STALL`), a removal. Escape and Close do nothing
    /// while busy. A scan only reads, and starts by itself: it can be left,
    /// and its answer is dropped.
    pub fn busy(&self) -> bool {
        (self.step == Step::Uninstalling && !self.stalled) || self.step == Step::Removing
    }

    pub fn is_group_open(&self, tier: Option<Confidence>, group: &str) -> bool {
        super::review::is_group_open(&self.open_groups, tier, group)
    }

    fn go(&mut self, step: Step) {
        if self.step == Step::Uninstalling && step != Step::Uninstalling {
            self.stalled = false;
        }
        self.step = step;
    }

    fn select_everything_in(&mut self, scan: &ScanResult) {
        self.selected = if self.opts.preselect { preselect_keys(scan) } else { BTreeSet::new() };
    }

    fn scan_job(&self) -> ScanJob {
        ScanJob {
            name: derive_search_term(&self.program.name),
            publisher: self.program.publisher.clone(),
            mode: self.scan_mode(),
            anchors: anchors_for(&self.program),
            self_id: Some(self.program.id.clone()),
            trace: self.trace.clone(),
        }
    }

    fn start_scan(&mut self) -> Effect {
        self.error = None;
        self.go(Step::Scanning);
        Effect::Scan { job: self.scan_job(), generation: self.generation }
    }

    fn removal_request(&self, scan: &ScanResult, selected: &BTreeSet<String>) -> RemovalRequest {
        let (files, registry_keys, scheduled_tasks) = selection_to_removal(scan, selected);
        RemovalRequest {
            program_name: self.program.name.clone(),
            files,
            registry_keys,
            scheduled_tasks,
            destination: self.destination(),
        }
    }

    fn uninstall_fields(&self) -> Value {
        let mut f = Map::new();
        let kind = if self.program.source == Source::Store { "store" } else { "uninstall" };
        f.insert("kind".into(), kind.into());
        f.insert("programName".into(), self.program.name.clone().into());
        f.insert("publisher".into(), self.program.publisher.clone().into());
        f.insert("version".into(), self.program.version.clone().into());
        if let Some(size) = self.program.size_bytes {
            f.insert("sizeBytes".into(), size.into());
        }
        if self.opts.scan_after {
            f.insert("scanMode".into(), scan_mode_word(self.scan_mode()).into());
        }
        if let Some(rp) = &self.restore_point {
            let mut point = Map::new();
            point.insert("created".into(), rp.created.into());
            if let Some(reason) = &rp.reason {
                point.insert("reason".into(), reason.clone().into());
            }
            f.insert("restorePoint".into(), Value::Object(point));
        }
        if let Some(dir) = &self.registry_backup {
            f.insert("registryBackup".into(), dir.clone().into());
        }
        f.insert("outcome".into(), "uninstalled".into());
        Value::Object(f)
    }

    fn record_removal(&self, outcome: &RemovalOutcome, scan: &ScanResult) -> Effect {
        let fields = removal_fields(outcome, scan);
        match &self.history_id {
            Some(id) => Effect::PatchHistory { id: id.clone(), fields },
            None => {
                let mut f = json!({
                    "kind": "forced",
                    "programName": self.program.name,
                    "publisher": self.program.publisher,
                    "version": self.program.version,
                    "scanMode": scan_mode_word(self.scan_mode()),
                });
                if let Some(size) = self.program.size_bytes {
                    f["sizeBytes"] = size.into();
                }
                if let (Some(obj), Value::Object(more)) = (f.as_object_mut(), fields) {
                    obj.extend(more);
                }
                Effect::RecordHistory { fields: f, generation: self.generation }
            }
        }
    }

    fn removed(&mut self, outcome: RemovalOutcome, scan: &ScanResult) -> Vec<Effect> {
        let mut effects = vec![self.record_removal(&outcome, scan)];
        if let Some(batch) = batch_dir_of(&outcome) {
            effects.push(Effect::OfferUndo { program_name: self.program.name.clone(), batch });
        }
        self.removal = Some(outcome);
        self.go(Step::Done);
        effects
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        let current = self.generation;
        match msg {
            Msg::Start if self.step == Step::Confirm && !self.broken => {
                let has_command = self.program.uninstall_string.as_deref().is_some_and(|u| !u.trim().is_empty());
                if !has_command {
                    return vec![];
                }
                self.error = None;
                self.wizard = None;
                self.failure = None;
                self.go(Step::Uninstalling);
                vec![
                    Effect::Uninstall {
                        program_id: self.program.id.clone(),
                        restore_point: self.opts.restore_point_before_uninstall,
                        generation: current,
                    },
                    Effect::Stall { generation: current },
                ]
            }
            Msg::Event(g, event) if g == current && self.step == Step::Uninstalling => {
                match &event {
                    UninstallEvent::Wizard(w) => {
                        self.wizard = Some(w.clone());
                        return vec![];
                    }
                    UninstallEvent::PreUninstall(step) => {
                        self.progress_title = Some(match step {
                            PreStep::RegistryBackup => "uninstallModal.progress.backingUpRegistry",
                            PreStep::RestorePoint => "uninstallModal.progress.creatingRestorePoint",
                        });
                    }
                    UninstallEvent::RestorePoint(_) | UninstallEvent::RegistryBackup(_) => {}
                    _ => self.progress_title = None,
                }
                match event {
                    UninstallEvent::RestorePoint(r) => self.restore_point = Some(r),
                    UninstallEvent::RegistryBackup(b) if b.ok => self.registry_backup = b.dir,
                    UninstallEvent::Done { still_installed: Some(true), .. } => self.still_installed = true,
                    UninstallEvent::Error(m) => self.failure = Some(m),
                    _ => {}
                }
                vec![]
            }
            Msg::Uninstalled(g, result) if g == current && self.step == Step::Uninstalling => {
                if let Some(message) = result.err().or_else(|| self.failure.take()) {
                    self.error = Some(message);
                    self.go(Step::Confirm);
                    return vec![];
                }
                self.uninstalled = true;
                if self.still_installed {
                    // Nothing was uninstalled, so the history has nothing to
                    // say; a forced removal from here writes its own line.
                    self.go(Step::StillInstalled);
                    return vec![];
                }
                let record = Effect::RecordHistory { fields: self.uninstall_fields(), generation: current };
                if !self.opts.scan_after {
                    self.go(Step::NoScan);
                    return vec![record];
                }
                // 3.x asked for a click here, because an uninstaller's exit
                // does not prove it has finished. By now the program's entry
                // has been watched until it was gone (`Settle`), which does.
                vec![record, self.start_scan()]
            }
            Msg::Stall(g) if g == current && self.step == Step::Uninstalling => {
                self.stalled = true;
                vec![]
            }
            Msg::HistoryId(g, id) if g == current => {
                self.history_id = id;
                // The scan can have finished before the line was written.
                match (&self.history_id, &self.scan) {
                    (Some(id), Some(scan)) => vec![Effect::PatchHistory {
                        id: id.clone(),
                        fields: json!({ "leftoversFound": found_count(scan) }),
                    }],
                    _ => vec![],
                }
            }
            Msg::Scan if self.step == Step::ReadyToScan => vec![self.start_scan()],
            Msg::ForcedScan if (self.step == Step::Confirm && self.broken) || self.step == Step::StillInstalled => {
                let name = self.search_term.trim().to_owned();
                if name.is_empty() {
                    return vec![];
                }
                self.error = None;
                // A failed forced scan goes back to the start: 3.x's catch.
                self.go(Step::Scanning);
                let job = ForcedJob {
                    name,
                    publisher: self.program.publisher.clone(),
                    registry_key: self.program.registry_key.clone(),
                    mode: self.scan_mode(),
                    anchors: anchors_for(&self.program),
                };
                self.forced = true;
                vec![Effect::ForcedScan { job, generation: current }]
            }
            Msg::Scanned(g, result) if g == current && self.step == Step::Scanning => {
                let forced = std::mem::take(&mut self.forced);
                let scan = match result {
                    Ok(scan) => *scan,
                    Err(e) => {
                        self.error = Some(e);
                        self.go(if forced { Step::Confirm } else { Step::ReadyToScan });
                        return vec![];
                    }
                };
                let mut effects = Vec::new();
                if !forced && let Some(id) = &self.history_id {
                    effects.push(Effect::PatchHistory {
                        id: id.clone(),
                        fields: json!({ "leftoversFound": found_count(&scan) }),
                    });
                }
                if !forced && self.auto_remove && self.auto_remove_offered() {
                    self.selected = preselect_keys(&scan);
                    let request = self.removal_request(&scan, &self.selected);
                    self.scan = Some(scan);
                    self.go(Step::Removing);
                    effects.push(Effect::Remove { request, generation: current });
                    return effects;
                }
                self.select_everything_in(&scan);
                self.scan = Some(scan);
                self.go(Step::Review);
                effects
            }
            Msg::Toggle(key) if self.step == Step::Review => {
                if !self.selected.remove(&key) {
                    self.selected.insert(key);
                }
                vec![]
            }
            Msg::BulkSelect(tier) if self.step == Step::Review => {
                if let Some(scan) = &self.scan {
                    let keys = super::review::tier_keys(scan, tier);
                    if keys.iter().all(|k| self.selected.contains(k)) {
                        for k in &keys {
                            self.selected.remove(k);
                        }
                    } else {
                        self.selected.extend(keys);
                    }
                }
                vec![]
            }
            Msg::ToggleGroup(key) => {
                let (tier, group) = key.split_once(':').unwrap_or(("", key.as_str()));
                let tier = parse_tier(tier);
                let open = self.is_group_open(tier, group);
                self.open_groups.insert(group_key(tier, group), !open);
                vec![]
            }
            Msg::Confirm if self.step == Step::Review => {
                let Some(scan) = self.scan.clone() else { return vec![] };
                let request = self.removal_request(&scan, &self.selected);
                if request.files.is_empty() && request.registry_keys.is_empty() && request.scheduled_tasks.is_empty() {
                    return vec![Effect::Close { uninstalled: self.uninstalled }];
                }
                self.error = None;
                self.go(Step::Removing);
                vec![Effect::Remove { request, generation: current }]
            }
            Msg::Removed(g, result) if g == current && self.step == Step::Removing => {
                let scan = self.scan.clone().unwrap_or_default();
                match result {
                    Ok(outcome) => {
                        // A forced removal of a broken entry never ran the
                        // program's uninstaller, yet it deletes the Uninstall key:
                        // the list has to be read again when this closes (3.x's
                        // `closeDialog` always refreshes).
                        self.uninstalled = true;
                        self.removed(*outcome, &scan)
                    }
                    // A failed removal, automatic or not, lands on the review.
                    Err(e) => {
                        self.error = Some(e);
                        self.go(Step::Review);
                        vec![]
                    }
                }
            }
            Msg::SearchTerm(term) => {
                self.search_term = term;
                vec![]
            }
            Msg::AutoRemove(on) => {
                self.auto_remove = on && self.auto_remove_offered();
                vec![]
            }
            Msg::RestorePoint(on) => {
                if self.step == Step::Confirm {
                    self.opts.restore_point_before_uninstall = on;
                }
                vec![]
            }
            Msg::TurnOnProtection => {
                let point = self.restore_point.as_ref().filter(|r| !r.created);
                if self.protect.ask(point) { vec![Effect::TurnOnProtection { generation: current }] } else { vec![] }
            }
            Msg::ProtectionAnswer(g, answer) if g == current => {
                self.protect.answer(answer);
                vec![]
            }
            Msg::ChooseScanMode(mode) => {
                self.mode_choice = Some(mode);
                if self.standalone { vec![] } else { vec![Effect::SaveScanMode(mode)] }
            }
            Msg::Close if !self.busy() => vec![Effect::Close { uninstalled: self.uninstalled }],
            _ => vec![],
        }
    }
}

fn found_count(scan: &ScanResult) -> usize {
    scan.files.items.len() + scan.registry_keys.items.len() + scan.scheduled_tasks.items.len()
}

pub fn scan_mode_word(mode: ScanMode) -> &'static str {
    match mode {
        ScanMode::Safe => "safe",
        ScanMode::Moderate => "moderate",
        ScanMode::Advanced => "advanced",
    }
}

fn tier_word(tier: Option<Confidence>) -> &'static str {
    match tier {
        Some(Confidence::Certain) => "certain",
        Some(Confidence::Likely) => "likely",
        Some(Confidence::Possible) => "possible",
        None => "all",
    }
}

fn parse_tier(word: &str) -> Option<Confidence> {
    match word {
        "certain" => Some(Confidence::Certain),
        "likely" => Some(Confidence::Likely),
        "possible" => Some(Confidence::Possible),
        _ => None,
    }
}

/// `"<tier>:<group>"`, the key `Msg::ToggleGroup` carries.
pub fn group_key(tier: Option<Confidence>, group: &str) -> String {
    format!("{}:{group}", tier_word(tier))
}

/// An item's tier for the review, as `tier_of` reads it.
pub fn item_tier(confidence: Option<Confidence>) -> Confidence {
    tier_of(confidence)
}
