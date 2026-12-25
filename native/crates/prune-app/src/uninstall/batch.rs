//! Batch uninstall (3.x `BatchUninstallModal.jsx` + `batchOrder.js`): the
//! chosen programs' own uninstallers one after another (Store apps through
//! Windows), Stop between programs, one scan of what they all left, one
//! review, one removal, one Undo, and a history line per program.
//!
//! Like the single dialog, `update` answers `Effect`s and every worker's
//! answer carries the dialog's `generation`.
use super::dialog::Protect;
use prune_core::uninstall::model::RestorePointResult;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use iced::widget::{Space, column, container, row, scrollable, text};
use iced::{Alignment, Border, Element, Length, Padding};
use prune_core::i18n::Catalog;
use prune_core::i18n::{FluentValue, count};
use prune_core::leftovers::model::{Confidence, ScanResult};
use prune_core::programs::model::{Program, Source};
use prune_core::programs::view::{batch_summary, format_bytes};
use prune_core::removal::leftovers::RemovalOutcome;
use prune_core::removal::model::{Destination, RemovalRequest};
use prune_core::uninstall::model::UninstallEvent;
use prune_core::uninstall::options::UninstallOptions;
use prune_core::uninstall::wizard::WizardEvent;
use serde_json::json;

use super::dialog::{ScanJob, group_key};
use super::flow::{
    anchors_for, batch_dir_of, derive_search_term, merge_leftovers, preselect_keys, selection_to_removal,
};
use super::result::Ink;
use super::view::label;
use super::view::{Ctx, primary, warning};
use crate::applications::widgets::{ghost, mono_label, plain};
use crate::deep_clean::motion::slide;

// ---------------------------------------------------------------- order

fn normalize_path(path: &str) -> String {
    let mut out = String::new();
    for c in path.trim().chars() {
        let c = if c == '/' { '\\' } else { c };
        if !(c == '\\' && out.ends_with('\\')) {
            out.push(c);
        }
    }
    out.to_lowercase().trim_end_matches('\\').to_owned()
}

/// The uninstaller's own file: a quoted path, or an unquoted one cut at a
/// real switch (` /x`, ` -x`) or a URL-scheme argument (` steam://...`).
pub fn uninstaller_executable(uninstall: &str) -> Option<String> {
    let trimmed = uninstall.trim();
    if trimmed.is_empty() {
        return None;
    }
    let executable = if let Some(rest) = trimmed.strip_prefix('"') {
        rest.split('"').next().unwrap_or("").to_owned()
    } else {
        let chars: Vec<(usize, char)> = trimmed.char_indices().collect();
        let cut = chars.iter().enumerate().find_map(|(k, &(i, c))| {
            if !c.is_whitespace() {
                return None;
            }
            let rest = &trimmed[i + c.len_utf8()..];
            let switch = rest.starts_with(['/', '-']);
            let scheme = {
                let name: String =
                    rest.chars().take_while(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '.' | '-')).collect();
                rest.chars().next().is_some_and(|f| f.is_ascii_alphabetic()) && rest[name.len()..].starts_with("://")
            };
            let _ = k;
            (switch || scheme).then_some(i)
        });
        cut.map_or(trimmed, |i| &trimmed[..i]).to_owned()
    };
    let n = normalize_path(&executable);
    (!n.is_empty()).then_some(n)
}

pub use prune_core::leftovers::anchors::delegates;

/// The folder a program lives in: its install location, else its own
/// uninstaller's folder; unknown for one that delegates or an MSI entry.
pub fn own_folder(p: &Program) -> Option<String> {
    let recorded = p.install_location.as_deref().map(normalize_path).unwrap_or_default();
    if recorded.len() > 3 {
        return Some(recorded);
    }
    let uninstall = p.uninstall_string.as_deref().unwrap_or("");
    if delegates(uninstall) {
        return None;
    }
    let exe = uninstaller_executable(uninstall)?;
    let name = exe.rsplit('\\').next().unwrap_or("");
    if name == "msiexec" || name == "msiexec.exe" {
        return None;
    }
    let cut = exe.rfind('\\')?;
    (cut > 2).then(|| exe[..cut].to_owned())
}

fn host_of(p: &Program, all: &[Program]) -> Option<usize> {
    let uninstall = p.uninstall_string.as_deref().unwrap_or("");
    if !delegates(uninstall) {
        return None;
    }
    let exe = uninstaller_executable(uninstall)?;
    all.iter()
        .enumerate()
        .filter(|(_, c)| c.id != p.id)
        .filter_map(|(i, c)| own_folder(c).filter(|f| exe.starts_with(&format!("{f}\\"))).map(|f| (i, f.len())))
        .max_by_key(|(_, len)| *len)
        .map(|(i, _)| i)
}

/// Dependents before the program they uninstall through (a Steam game
/// before Steam), each group in its own order; and, for each program that
/// was moved ahead, the name of the one it runs before.
pub fn order_batch(programs: &[Program]) -> (Vec<Program>, BTreeMap<String, String>) {
    let hosts: Vec<Option<usize>> = programs.iter().map(|p| host_of(p, programs)).collect();
    let mut waiting = vec![0usize; programs.len()];
    for h in hosts.iter().flatten() {
        waiting[*h] += 1;
    }
    let mut placed = vec![false; programs.len()];
    let mut order = Vec::new();
    while order.len() < programs.len() {
        match (0..programs.len()).find(|&i| !placed[i] && waiting[i] == 0) {
            Some(i) => {
                placed[i] = true;
                order.push(i);
                if let Some(h) = hosts[i] {
                    waiting[h] -= 1;
                }
            }
            None => {
                // A cycle: the rest in their own order.
                for (i, done) in placed.iter_mut().enumerate() {
                    if !*done {
                        *done = true;
                        order.push(i);
                    }
                }
            }
        }
    }
    let position: BTreeMap<usize, usize> = order.iter().enumerate().map(|(at, &i)| (i, at)).collect();
    let runs_before = hosts
        .iter()
        .enumerate()
        .filter_map(|(i, h)| {
            h.filter(|&h| position[&i] < position[&h]).map(|h| (programs[i].id.clone(), programs[h].name.clone()))
        })
        .collect();
    (order.into_iter().map(|i| programs[i].clone()).collect(), runs_before)
}

// ---------------------------------------------------------------- state

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Confirm,
    Running,
    ReadyToScan,
    Scanning,
    Review,
    Removing,
    Done,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Pending,
    Running,
    Done,
    Failed(String),
    /// Its uninstaller ran and it is still in Windows' list. Never scanned:
    /// what a scan finds is the program itself.
    StillInstalled,
    Skipped,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Run one program's uninstaller (a Store app through Windows).
    RunProgram {
        program: Box<Program>,
        /// The dialog's tick: it wins over the setting for this run.
        restore_point: bool,
        generation: u64,
    },
    Stall {
        id: String,
        generation: u64,
    },
    TurnOnProtection {
        generation: u64,
    },
    /// Scan for each program's leftovers, one after another.
    ScanAll {
        jobs: Vec<(String, ScanJob)>,
        generation: u64,
    },
    Remove {
        request: RemovalRequest,
        generation: u64,
    },
    RecordHistory(serde_json::Value),
    OfferUndo {
        program_name: String,
        batch: PathBuf,
    },
    /// `finished`: programs were uninstalled (the list to read again).
    Close {
        finished: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    /// Whether this batch makes restore points; the setting is not touched.
    RestorePoint(bool),
    Start,
    Event(u64, String, UninstallEvent),
    ProgramDone(u64, String, Result<(), String>),
    Stall(u64, String),
    TurnOnProtection,
    ProtectionAnswer(u64, Result<(), String>),
    Stop,
    Scan,
    Scanned(u64, Result<Vec<(String, ScanResult)>, String>),
    Toggle(String),
    BulkSelect(Option<Confidence>),
    ToggleGroup(String),
    Confirm,
    Removed(u64, Result<Box<RemovalOutcome>, String>),
    Close,
}

#[derive(Debug, Clone)]
pub struct Batch {
    /// In the order they run.
    pub programs: Vec<Program>,
    pub runs_before: BTreeMap<String, String>,
    pub opts: UninstallOptions,
    restore_made: bool,
    restore_missing: Option<RestorePointResult>,
    pub protect: Protect,
    pub generation: u64,
    /// "Batch uninstall: N programs", the removal's and the Undo's name.
    pub history_label: String,
    pub phase: Phase,
    pub statuses: BTreeMap<String, Status>,
    pub wizard: BTreeMap<String, WizardEvent>,
    pub leftovers: Option<ScanResult>,
    pub selected: BTreeSet<String>,
    pub open_groups: BTreeMap<String, bool>,
    pub removal: Option<RemovalOutcome>,
    pub error: Option<String>,
    pub scannable: Vec<String>,
    pub scan_count: usize,
    pub stopping: bool,
    pub stalled: bool,
    failures: BTreeMap<String, String>,
    still_installed: BTreeSet<String>,
    traces: BTreeMap<String, PathBuf>,
}

impl Batch {
    pub fn new(programs: &[Program], opts: UninstallOptions, history_label: String, generation: u64) -> Self {
        let (ordered, runs_before) = order_batch(programs);
        let statuses = ordered.iter().map(|p| (p.id.clone(), Status::Pending)).collect();
        Batch {
            programs: ordered,
            runs_before,
            opts,
            restore_made: false,
            restore_missing: None,
            protect: Protect::Unasked,
            generation,
            history_label,
            phase: Phase::Confirm,
            statuses,
            wizard: BTreeMap::new(),
            leftovers: None,
            selected: BTreeSet::new(),
            open_groups: BTreeMap::new(),
            removal: None,
            error: None,
            scannable: Vec::new(),
            scan_count: 0,
            stopping: false,
            stalled: false,
            failures: BTreeMap::new(),
            still_installed: BTreeSet::new(),
            traces: BTreeMap::new(),
        }
    }

    /// The install monitor's records, by program id.
    pub fn with_traces(mut self, traces: BTreeMap<String, PathBuf>) -> Self {
        self.traces = traces;
        self
    }

    pub fn busy(&self) -> bool {
        matches!(self.phase, Phase::Running | Phase::Removing)
    }

    pub fn store_count(&self) -> usize {
        self.programs.iter().filter(|p| p.source == Source::Store).count()
    }

    pub fn count(&self, want: fn(&Status) -> bool) -> usize {
        self.statuses.values().filter(|s| want(s)).count()
    }

    pub fn removed_count(&self) -> usize {
        self.count(|s| *s == Status::Done)
    }

    pub(super) fn running_id(&self) -> Option<&str> {
        self.programs.iter().find(|p| self.statuses.get(&p.id) == Some(&Status::Running)).map(|p| p.id.as_str())
    }

    /// The next program to run, or the batch's end.
    fn advance(&mut self) -> Vec<Effect> {
        self.stalled = false;
        let next = self.programs.iter().position(|p| self.statuses.get(&p.id) == Some(&Status::Pending));
        match next {
            Some(i) if !self.stopping => {
                let program = self.programs[i].clone();
                self.statuses.insert(program.id.clone(), Status::Running);
                let id = program.id.clone();
                vec![
                    Effect::RunProgram {
                        program: Box::new(program),
                        restore_point: self.opts.restore_point_before_uninstall,
                        generation: self.generation,
                    },
                    Effect::Stall { id, generation: self.generation },
                ]
            }
            _ => {
                for s in self.statuses.values_mut() {
                    if *s == Status::Pending {
                        *s = Status::Skipped;
                    }
                }
                self.scannable = self
                    .programs
                    .iter()
                    .filter(|p| p.source != Source::Store && self.statuses.get(&p.id) == Some(&Status::Done))
                    .map(|p| p.id.clone())
                    .collect();
                if self.opts.scan_after && !self.scannable.is_empty() {
                    return vec![self.start_scan()];
                }
                self.scan_count = 0;
                self.leftovers = Some(merge_leftovers(&[]).0);
                self.selected.clear();
                self.phase = Phase::Review;
                vec![]
            }
        }
    }

    fn start_scan(&mut self) -> Effect {
        self.error = None;
        self.phase = Phase::Scanning;
        let jobs = self
            .programs
            .iter()
            .filter(|p| self.scannable.contains(&p.id))
            .map(|p| {
                let job = ScanJob {
                    name: derive_search_term(&p.name),
                    publisher: p.publisher.clone(),
                    mode: self.opts.scan_mode,
                    anchors: anchors_for(p),
                    self_id: Some(p.id.clone()),
                    trace: self.traces.get(&p.id).cloned(),
                };
                (p.name.clone(), job)
            })
            .collect();
        Effect::ScanAll { jobs, generation: self.generation }
    }

    /// Store apps are removed by Windows itself, with no restore point.
    pub fn restore_point_offered(&self) -> bool {
        self.programs.iter().any(|p| p.source != Source::Store)
    }

    /// Why there is none, when no program of the batch got one.
    pub fn restore_point_missing(&self) -> Option<&RestorePointResult> {
        self.restore_missing.as_ref().filter(|_| !self.restore_made)
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        let current = self.generation;
        match msg {
            Msg::RestorePoint(on) if self.phase == Phase::Confirm => {
                self.opts.restore_point_before_uninstall = on;
                Vec::new()
            }
            Msg::TurnOnProtection => {
                let point = self.restore_missing.as_ref().filter(|_| !self.restore_made);
                if self.protect.ask(point) { vec![Effect::TurnOnProtection { generation: current }] } else { vec![] }
            }
            Msg::ProtectionAnswer(g, answer) if g == current => {
                self.protect.answer(answer);
                vec![]
            }
            Msg::Start if self.phase == Phase::Confirm => {
                self.phase = Phase::Running;
                self.advance()
            }
            Msg::Event(g, id, event) if g == current && self.running_id() == Some(id.as_str()) => {
                match event {
                    UninstallEvent::RestorePoint(r) => {
                        self.restore_made |= r.created;
                        if !r.created {
                            self.restore_missing = Some(r);
                        }
                    }
                    UninstallEvent::Wizard(w) => {
                        self.wizard.insert(id, w);
                    }
                    UninstallEvent::Error(m) => {
                        self.failures.insert(id, m);
                    }
                    UninstallEvent::Done { still_installed: Some(true), .. } => {
                        self.still_installed.insert(id);
                    }
                    _ => {}
                }
                vec![]
            }
            Msg::ProgramDone(g, id, result) if g == current && self.running_id() == Some(id.as_str()) => {
                let failure = result.err().or_else(|| self.failures.remove(&id));
                let mut effects = Vec::new();
                match failure {
                    Some(m) => {
                        self.statuses.insert(id, Status::Failed(m));
                    }
                    None if self.still_installed.contains(&id) => {
                        self.statuses.insert(id, Status::StillInstalled);
                    }
                    None => {
                        if let Some(p) = self.programs.iter().find(|p| p.id == id) {
                            let mut fields = json!({
                                "kind": if p.source == Source::Store { "store" } else { "batch" },
                                "programName": p.name,
                                "publisher": p.publisher,
                                "version": p.version,
                                "outcome": "uninstalled",
                            });
                            if let Some(size) = p.size_bytes {
                                fields["sizeBytes"] = size.into();
                            }
                            effects.push(Effect::RecordHistory(fields));
                        }
                        self.statuses.insert(id, Status::Done);
                    }
                }
                effects.extend(self.advance());
                effects
            }
            Msg::Stall(g, id) if g == current && self.running_id() == Some(id.as_str()) => {
                self.stalled = true;
                vec![]
            }
            Msg::Stop if self.phase == Phase::Running => {
                self.stopping = true;
                vec![]
            }
            Msg::Scan if self.phase == Phase::ReadyToScan => vec![self.start_scan()],
            Msg::Scanned(g, result) if g == current && self.phase == Phase::Scanning => {
                match result {
                    Ok(scans) => {
                        self.scan_count = scans.len();
                        let merged = merge_leftovers(&scans).0;
                        self.selected = if self.opts.preselect { preselect_keys(&merged) } else { BTreeSet::new() };
                        self.leftovers = Some(merged);
                        self.phase = Phase::Review;
                    }
                    Err(e) => {
                        self.error = Some(e);
                        self.phase = Phase::ReadyToScan;
                    }
                }
                vec![]
            }
            Msg::Toggle(key) if self.phase == Phase::Review => {
                if !self.selected.remove(&key) {
                    self.selected.insert(key);
                }
                vec![]
            }
            Msg::BulkSelect(tier) if self.phase == Phase::Review => {
                if let Some(scan) = &self.leftovers {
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
                let open = self.open_groups.get(&key).copied().unwrap_or(!key.starts_with("possible:"));
                self.open_groups.insert(key, !open);
                vec![]
            }
            Msg::Confirm if self.phase == Phase::Review => {
                let Some(scan) = self.leftovers.clone() else { return vec![] };
                let (files, registry_keys, scheduled_tasks) = selection_to_removal(&scan, &self.selected);
                if files.is_empty() && registry_keys.is_empty() && scheduled_tasks.is_empty() {
                    return vec![Effect::Close { finished: true }];
                }
                self.phase = Phase::Removing;
                self.error = None;
                let request = RemovalRequest {
                    program_name: self.history_label.clone(),
                    files,
                    registry_keys,
                    scheduled_tasks,
                    destination: self.opts.destination,
                };
                vec![Effect::Remove { request, generation: current }]
            }
            Msg::Removed(g, result) if g == current && self.phase == Phase::Removing => match result {
                Ok(outcome) => {
                    let mut effects = Vec::new();
                    if let Some(batch) = batch_dir_of(&outcome) {
                        effects.push(Effect::OfferUndo { program_name: self.history_label.clone(), batch });
                    }
                    self.removal = Some(*outcome);
                    self.phase = Phase::Done;
                    effects
                }
                Err(e) => {
                    self.error = Some(e);
                    self.phase = Phase::Review;
                    vec![]
                }
            },
            Msg::Close if !self.busy() => vec![Effect::Close { finished: self.phase != Phase::Confirm }],
            _ => vec![],
        }
    }
}

// ----------------------------------------------------------------- view

pub(super) fn status_word(s: &Status, ctx: &Ctx) -> String {
    let key = match s {
        Status::Pending => "batchUninstallModal.status.waiting",
        Status::Running => "batchUninstallModal.status.uninstalling",
        Status::Done => "batchUninstallModal.status.removed",
        Status::Failed(_) | Status::StillInstalled => "batchUninstallModal.status.failed",
        Status::Skipped => "batchUninstallModal.statusSkipped",
    };
    ctx.catalog.t(key, &[])
}

/// The words of each step, for the page and for a screen reader.
impl Batch {
    /// Everything about the Store apps in it is the warning's.
    pub(super) fn intro_words(&self, ctx: &Ctx) -> Vec<String> {
        let t = |k: &str| ctx.catalog.t(k, &[]);
        let stores = self.store_count();
        if stores == self.programs.len() {
            return vec![t("batchUninstallModal.registryOnlyIntro")];
        }
        if let [one] = self.programs.as_slice() {
            let name = FluentValue::from(one.name.as_str());
            return vec![ctx.catalog.t("uninstallModal.normalIntro", &[("name", name)])];
        }
        let has_store = if stores > 0 { "true" } else { "false" };
        let mixed = ctx.catalog.t("batchUninstallModal.mixedIntro", &[("hasStore", FluentValue::from(has_store))]);
        vec![mixed, t("batchUninstallModal.oneAtATime")]
    }

    pub(super) fn store_words(&self, ctx: &Ctx) -> Option<String> {
        let stores = self.store_count();
        (stores > 0).then(|| ctx.catalog.t("batchUninstallModal.storeWarning", &[("count", count(stores))]))
    }

    pub(super) fn size_words(&self, ctx: &Ctx) -> String {
        let refs: Vec<&Program> = self.programs.iter().collect();
        let (_, total, unknown) = batch_summary(&refs);
        let bytes = FluentValue::from(format_bytes(Some(total), ctx.units));
        let mut size = ctx.catalog.t("batchUninstallModal.reported", &[("bytes", bytes)]);
        if unknown > 0 {
            size.push_str(&ctx.catalog.t("batchUninstallModal.unknownSizeSuffix", &[("n", count(unknown))]));
        }
        size
    }

    pub(super) fn uninstalled_words(&self, ctx: &Ctx) -> String {
        let of = [("removed", count(self.removed_count())), ("total", count(self.programs.len()))];
        ctx.catalog.t("batchUninstallModal.uninstalledOf", &of)
    }

    /// The programs still here, and why.
    pub(super) fn failed(&self, catalog: &Catalog) -> Vec<(&Program, String)> {
        let why = |p: &Program| match self.statuses.get(&p.id) {
            Some(Status::Failed(why)) => Some(why.clone()),
            Some(Status::StillInstalled) => {
                Some(catalog.t("uninstallModal.stillInstalledWarning", &[("name", p.name.clone().into())]))
            }
            _ => None,
        };
        self.programs.iter().filter_map(|p| Some((p, why(p)?))).collect()
    }

    pub(super) fn no_scan_key(&self) -> &'static str {
        if self.opts.scan_after { "batchUninstallModal.noScanStore" } else { "batchUninstallModal.noScanSettingsOff" }
    }

    pub(super) fn review(&self) -> Option<super::review::Review<'_, Msg>> {
        Some(super::review::Review {
            scan: self.leftovers.as_ref().filter(|_| self.scan_count > 0)?,
            selected: &self.selected,
            open_groups: &self.open_groups,
            destination: self.opts.destination,
            on: super::review::On {
                toggle: Msg::Toggle,
                bulk: Msg::BulkSelect,
                group: Msg::ToggleGroup,
                confirm: Msg::Confirm,
                skip: Msg::Close,
            },
        })
    }

    pub(super) fn summary_words(&self, removal: &RemovalOutcome, ctx: &Ctx) -> String {
        let part = |key: &str, n: usize| FluentValue::from(ctx.catalog.t(key, &[("n", count(n))]));
        let args = [
            ("programs", part("batchUninstallModal.summary.programs", self.removed_count())),
            ("items", part("batchUninstallModal.summary.items", removal.files.len())),
            ("freed", FluentValue::from(format_bytes(Some(removal.total_size_bytes), ctx.units))),
        ];
        let w = super::result::destination_word(removal.destination);
        ctx.catalog.t(&format!("batchUninstallModal.summary.{w}"), &args)
    }

    /// What the summary leaves out: no restore point, keys that stayed, the tasks.
    pub(super) fn done_notes(&self, removal: &RemovalOutcome, ctx: &Ctx) -> Vec<(String, Ink)> {
        let t = |k: &str| ctx.catalog.t(k, &[]);
        let mut out = Vec::new();
        if !removal.restore_point.created {
            let reason = removal.restore_point.reason.clone().filter(|r| !r.trim().is_empty());
            let reason = reason.unwrap_or_else(|| t("batchUninstallModal.restorePointFallback"));
            let mut words =
                ctx.catalog.t("batchUninstallModal.noRestorePoint", &[("reason", FluentValue::from(reason))]);
            if removal.destination == Destination::Quarantine {
                words = format!("{words} {}", t("batchUninstallModal.quarantineNote"));
            }
            out.push((words, Ink::Muted));
        }
        if !removal.failed_registry_keys.is_empty() {
            let n = count(removal.failed_registry_keys.len());
            out.push((ctx.catalog.t("batchUninstallModal.failedRegistryKeys", &[("n", n)]), Ink::Warning));
        }
        out.extend(super::result::task_words(removal, ctx));
        out
    }
}

fn program_list<'a>(b: &'a Batch, ctx: Ctx<'a>, with_status: bool) -> Element<'a, Msg> {
    let p = ctx.palette;
    let rows = b.programs.iter().map(|program| {
        let mut line = row![plain(program.name.as_str(), 13.0).color(p.text_primary).width(Length::Fill)]
            .spacing(10)
            .align_y(Alignment::Center);
        if let Some(host) = b.runs_before.get(&program.id).filter(|_| !with_status) {
            line = line.push(label(
                ctx.catalog.t("batchUninstallModal.runsBefore", &[("name", FluentValue::from(host.as_str()))]),
                11.5,
                p.text_muted,
            ));
        }
        if with_status {
            let status = b.statuses.get(&program.id).cloned().unwrap_or(Status::Pending);
            let colour = match status {
                Status::Done => p.success,
                Status::Failed(_) | Status::StillInstalled => p.danger,
                Status::Running => p.text_primary,
                _ => p.text_muted,
            };
            line = line.push(label(status_word(&status, &ctx), 12.0, colour));
        }
        container(line).padding([8.0, 12.0]).into()
    });
    container(column(rows))
        .width(Length::Fill)
        .style(move |_| container::Style {
            border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .into()
}

use super::view::restore_tick;

fn body<'a>(b: &'a Batch, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let t = |k: &str| ctx.catalog.t(k, &[]);
    match b.phase {
        Phase::Confirm => {
            let mut c = column![].spacing(14);
            for (i, words) in b.intro_words(&ctx).into_iter().enumerate() {
                let (size, ink) = if i == 0 { (13.0, p.text_secondary) } else { (12.0, p.text_muted) };
                c = c.push(label(words, size, ink));
            }
            if let Some(words) = b.store_words(&ctx) {
                c = c.push(warning(words, p));
            }
            c = c.push(program_list(b, ctx, false));
            c.push(label(b.size_words(&ctx), 12.0, p.text_muted))
                .push(if b.restore_point_offered() {
                    restore_tick(b.opts.restore_point_before_uninstall, Msg::RestorePoint, ctx)
                } else {
                    Space::new().into()
                })
                .push(
                    row![
                        ghost(t("batchUninstallModal.cancel"), 13.0, true, Some(Msg::Close), p),
                        primary(t("batchUninstallModal.startButton"), Some(Msg::Start), p)
                    ]
                    .spacing(10),
                )
                .into()
        }
        Phase::Running | Phase::Scanning | Phase::Removing => {
            let mut c = column![program_list(b, ctx, true)].spacing(12);
            let event = b.running_id().and_then(|id| b.wizard.get(id)).cloned();
            if let Some(note) = super::view::wizard_note(&event, ctx) {
                c = c.push(note);
            }
            let can_stop = b.phase == Phase::Running && b.count(|s| *s == Status::Pending) > 0;
            if b.phase == Phase::Running && b.stalled {
                let more = if can_stop { "true" } else { "false" };
                c = c.push(label(
                    ctx.catalog.t("batchUninstallModal.stillWaiting", &[("more", FluentValue::from(more))]),
                    12.0,
                    p.text_muted,
                ));
            }
            if can_stop {
                let word =
                    if b.stopping { t("batchUninstallModal.stopping") } else { t("batchUninstallModal.stopAfterThis") };
                c = c.push(ghost(word, 12.0, true, (!b.stopping).then_some(Msg::Stop), p));
            }
            if b.phase == Phase::Scanning {
                c = c.push(label(t("batchUninstallModal.scanningLine"), 12.0, p.text_secondary));
            }
            if b.phase == Phase::Removing {
                let w = super::result::destination_word(b.opts.destination);
                c = c.push(label(t(&format!("batchUninstallModal.removingLine.{w}")), 12.0, p.text_secondary));
            }
            c.push(slide(4.0, p.surface_hover, p.accent_primary)).into()
        }
        Phase::ReadyToScan => {
            let mut c = column![label(
                ctx.catalog.t("batchUninstallModal.readyToScan.body", &[("n", count(b.scannable.len()))]),
                13.0,
                p.text_secondary
            )]
            .spacing(14);
            if let Some(e) = &b.error {
                c = c.push(label(
                    ctx.catalog.t("uninstallModal.scanFailed", &[("error", FluentValue::from(e.as_str()))]),
                    12.0,
                    p.danger,
                ));
            }
            c.push(
                row![
                    primary(t("batchUninstallModal.readyToScan.scanButton"), Some(Msg::Scan), p),
                    ghost(t("batchUninstallModal.close"), 13.0, true, Some(Msg::Close), p)
                ]
                .spacing(10),
            )
            .into()
        }
        Phase::Review => {
            let mut c = column![label(b.uninstalled_words(&ctx), 13.0, p.text_primary)].spacing(12);
            let skipped = b.count(|s| *s == Status::Skipped);
            if skipped > 0 {
                c = c.push(label(
                    ctx.catalog.t("batchUninstallModal.stoppedNote", &[("n", count(skipped))]),
                    12.0,
                    p.text_muted,
                ));
            }
            let failed = b.failed(ctx.catalog);
            if !failed.is_empty() {
                let mut list = column![label(
                    ctx.catalog.t("batchUninstallModal.failedHeading", &[("n", count(failed.len()))]),
                    12.0,
                    p.danger
                )]
                .spacing(4);
                for (pr, m) in failed {
                    list = list.push(
                        mono_label(format!("{} \u{2014} {m}", pr.name), 11.0, p.text_muted)
                            .wrapping(text::Wrapping::WordOrGlyph),
                    );
                }
                c = c.push(list);
            }
            if let Some(e) = &b.error {
                c = c.push(label(
                    ctx.catalog
                        .t("batchUninstallModal.removeLeftoversFailed", &[("error", FluentValue::from(e.as_str()))]),
                    12.0,
                    p.danger,
                ));
            }
            match b.review() {
                Some(review) => c.push(super::review::view(review, ctx)).into(),
                None => c
                    .push(label(t(b.no_scan_key()), 12.0, p.text_muted))
                    .push(primary(t("batchUninstallModal.done"), Some(Msg::Close), p))
                    .into(),
            }
        }
        Phase::Done => {
            let mut c = column![].spacing(12);
            if let Some(removal) = &b.removal {
                c = c.push(label(b.summary_words(removal, &ctx), 13.0, p.text_primary));
                c = c.extend(super::result::lines(b.done_notes(removal, &ctx), 11.0, p));
            }
            c.push(primary(t("batchUninstallModal.done"), Some(Msg::Close), p)).into()
        }
    }
}

pub fn view<'a>(b: &'a Batch, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let title = ctx.catalog.t("batchUninstallModal.title", &[("n", count(b.programs.len()))]);
    let header = container(
        row![
            plain(title, 15.0).color(p.text_primary).width(Length::Fill),
            ghost(ctx.catalog.t("batchUninstallModal.close", &[]), 12.0, true, (!b.busy()).then_some(Msg::Close), p)
        ]
        .spacing(16)
        .align_y(Alignment::Center),
    )
    .padding([20.0, 24.0]);
    let content: Element<'a, Msg> = if b.phase == Phase::Review && b.scan_count > 0 {
        container(body(b, ctx)).padding(Padding::from([20.0, 24.0])).into()
    } else {
        scrollable(container(body(b, ctx)).width(Length::Fill).padding(Padding::from([20.0, 24.0]))).into()
    };
    let glass = ctx.glass;
    let mut parts = column![header];
    if let Some(note) = super::result::batch_missing_note(b, &ctx) {
        let note = super::result::note_view(note, Msg::TurnOnProtection, ctx);
        parts = parts.push(container(note).padding(Padding::from([0.0, 24.0])));
    }
    container(parts.push(content))
        .max_width(680)
        .width(Length::Fill)
        .max_height(720)
        .style(move |_| container::Style { border: Border { radius: 16.0.into(), ..glass.border }, ..glass })
        .into()
}

/// `"<tier>:<group>"` for the batch's review, as the single dialog's.
pub fn group(tier: Option<Confidence>, name: &str) -> String {
    group_key(tier, name)
}
