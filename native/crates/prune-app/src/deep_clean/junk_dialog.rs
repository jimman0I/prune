//! Deep Clean's Junk files (3.x `JunkFilesDialog.jsx`): the person's own list of
//! junk names, looked for on the drives and folders they pick here.
//!
//! Only what a pattern that is safe by definition found starts ticked (scratch
//! files, caches that rebuild themselves); the rest waits for the person. What
//! is ticked is asked about once more, on the spot, before it goes.
use crate::density;
use std::collections::{BTreeSet, HashSet};

use iced::widget::{Row, button, column, container, responsive, row, space, text_input};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Size, font};
use prune_core::clean::jobs::JunkEvent;
use prune_core::clean::junk::{JunkFile, JunkProgress, JunkRemoval, JunkScan, RefusedRoot};
use prune_core::clean::junk_patterns::{JunkPattern, is_preselected, normalize_patterns};
use prune_core::clean::local_drives::LocalDrive;
use prune_core::i18n::{FluentValue, grouped_count};
use prune_core::programs::view::{format_bytes, format_short_date_time};
use prune_core::settings::Settings;

use super::motion::spinner;
use super::parts;
use super::shred_dialog::clean_line;
use super::state::{Mode, Tick, saved_mode};
use super::tree::tick_box;
use crate::applications::widgets::{fit, ghost, mono_label, plain};
use crate::measure;
use crate::screen::{geist, mono};
use crate::soft::{Face, Look, SoftButton};
use crate::uninstall::view::{Ctx, danger, label, primary};

const WIDTH: f32 = 880.0;
/// Files of a group shown before "Show all".
pub const ROWS_PER_GROUP: usize = 50;
/// One file: its name, its folder, 6 px above and below.
pub const ROW: f32 = 48.0;
const GROUP_HEAD: f32 = 42.0;
const GROUP_FOOT: f32 = 34.0;
const GROUP_GAP: f32 = 12.0;
const LIST_PAD: f32 = 4.0;
/// The row Scan and Stop stand in.
const ACT: f32 = 72.0;
const SIZE_WIDTH: f32 = 72.0;
const WHEN_WIDTH: f32 = 124.0;
const FOLDER: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/></svg>"##;

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Drives(u64, Vec<LocalDrive>),
    ToggleDrive(String),
    Typed(String),
    AddTyped,
    Browse,
    Picked(u64, Result<Option<String>, String>),
    RemoveFolder(String),
    EditPatterns,
    Scan,
    Stop,
    Event(u64, JunkEvent),
    ToggleFile(String),
    ToggleGroup(String),
    /// Show all of a group's files, or the first ones again.
    Expand(String),
    Reveal(String),
    RevealFailed(String),
    Scrolled(f32),
    Ask,
    CancelAsk,
    Remove,
    /// An Undo brought these Quarantine batches back.
    Restored(Vec<String>),
    Close,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    LoadDrives {
        generation: u64,
    },
    Pick {
        generation: u64,
    },
    Scan {
        generation: u64,
        roots: Vec<String>,
        patterns: Vec<JunkPattern>,
    },
    Stop,
    Remove {
        generation: u64,
        paths: Vec<String>,
        patterns: Vec<JunkPattern>,
    },
    /// What a removal came to: a toast, with Undo where it can be undone.
    SayRemoved(Box<JunkRemoval>),
    SayFailed(String),
    Reveal(String),
    SayRevealFailed(String),
    OpenSettings,
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Scanning,
    Done,
}

/// The files one pattern found, biggest first.
#[derive(Debug, Clone, PartialEq)]
pub struct Group {
    pub pattern: String,
    pub files: Vec<JunkFile>,
    pub bytes: u64,
    pub ticked: usize,
}

impl Group {
    pub fn tick(&self) -> Tick {
        match self.ticked {
            0 => Tick::None,
            n if n == self.files.len() => Tick::All,
            _ => Tick::Some,
        }
    }
    fn shown(&self, all: bool) -> usize {
        if all { self.files.len() } else { self.files.len().min(ROWS_PER_GROUP) }
    }
    fn height(&self, all: bool) -> f32 {
        let foot = if self.files.len() > ROWS_PER_GROUP { GROUP_FOOT } else { 0.0 };
        2.0 + GROUP_HEAD + 2.0 * LIST_PAD + self.shown(all) as f32 * density::row(ROW) + foot
    }
}

#[derive(Debug, Clone)]
pub struct Junk {
    pub generation: u64,
    patterns: Vec<JunkPattern>,
    pub mode: Mode,
    recent_hours: u64,
    pub drives: Vec<LocalDrive>,
    /// "C:", in letter order.
    pub picked: BTreeSet<String>,
    pub folders: Vec<String>,
    pub typed: String,
    pub picking: bool,
    pub pick_error: Option<String>,
    pub phase: Phase,
    pub stopping: bool,
    pub progress: JunkProgress,
    pub summary: Option<JunkScan>,
    pub refused: Vec<RefusedRoot>,
    pub error: Option<ScanError>,
    pub groups: Vec<Group>,
    pub selected: HashSet<String>,
    expanded: HashSet<String>,
    pub confirming: bool,
    pub removing: bool,
    /// What each Quarantine batch took out of the list, for an Undo.
    taken: Vec<(String, Vec<JunkFile>)>,
    scroll: f32,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ScanError {
    /// `noPatterns` or `noUsableRoots`: the catalog says it.
    Nothing(&'static str),
    Failed(String),
}

/// Quotes, slashes and a trailing separator aside, a folder is itself however it
/// was typed. Whether it can be searched is the scan's to say.
pub fn add_folder(folders: &mut Vec<String>, raw: &str) {
    let path = clean_line(raw).replace('/', r"\");
    let end = path.trim_end_matches('\\');
    let path = if end.is_empty() { path.get(..1).unwrap_or_default() } else { end };
    let known = folders.iter().any(|f| f.to_lowercase() == path.to_lowercase());
    if !path.is_empty() && !known {
        folders.push(path.to_owned());
    }
}

/// The catalog's name for a built-in pattern; one the person added means what
/// they say it means.
pub fn describe(pattern: &str) -> Option<&'static str> {
    Some(match pattern.to_lowercase().as_str() {
        "*.tmp" => "tmp",
        "*.temp" => "temp",
        "~*.*" => "tilde",
        "*.~*" => "tildeExt",
        "*.chk" => "chk",
        "*.old" => "old",
        "*.gid" => "gid",
        "*.dmp" => "dmp",
        "thumbs.db" => "thumbs",
        "*.bak" => "bak",
        "*.log" => "log",
        _ => return None,
    })
}

/// A file's name, the start of its folder and the folder it sits in. The end of
/// a folder path is what says which one it is, so the cut goes in the middle.
pub fn split_path(path: &str) -> (&str, &str, &str) {
    let Some(cut) = path.rfind(['\\', '/']) else { return (path, "", "") };
    let (dir, name) = (&path[..cut], &path[cut + 1..]);
    match dir.rfind(['\\', '/']) {
        Some(inner) if inner > 0 => (name, &dir[..inner], &dir[inner..]),
        _ => (name, dir, ""),
    }
}

/// The folder in `room` px, cut in the middle.
pub(crate) fn folder_line(head: &str, tail: &str, room: f32) -> String {
    let whole = format!("{head}{tail}");
    if tail.is_empty() || measure::width(&whole, 11.0, true) <= room {
        return fit(&whole, room, 11.0, true);
    }
    let left = room - measure::width(tail, 11.0, true);
    if left < 24.0 { fit(tail, room, 11.0, true) } else { format!("{}{tail}", fit(head, left, 11.0, true)) }
}

impl Junk {
    pub fn new(settings: &Settings, generation: u64) -> (Junk, Vec<Effect>) {
        let hours = settings.rest.get("skipRecentHours").and_then(serde_json::Value::as_f64).unwrap_or(0.0);
        let junk = Junk {
            generation,
            patterns: normalize_patterns(settings.rest.get("junkPatterns")),
            mode: saved_mode(settings),
            recent_hours: hours.max(0.0) as u64,
            drives: Vec::new(),
            picked: BTreeSet::new(),
            folders: Vec::new(),
            typed: String::new(),
            picking: false,
            pick_error: None,
            phase: Phase::Idle,
            stopping: false,
            progress: JunkProgress::default(),
            summary: None,
            refused: Vec::new(),
            error: None,
            groups: Vec::new(),
            selected: HashSet::new(),
            expanded: HashSet::new(),
            confirming: false,
            removing: false,
            taken: Vec::new(),
            scroll: 0.0,
        };
        (junk, vec![Effect::LoadDrives { generation }])
    }

    /// Taking files away, or with Windows' chooser open. A scan is not busy:
    /// closing stops it, since nobody is waiting for it any more.
    pub fn busy(&self) -> bool {
        self.removing || self.picking
    }

    /// Where to look can be changed.
    /// Whether all of this group's files are listed.
    pub fn shows_all(&self, pattern: &str) -> bool {
        self.expanded.contains(pattern)
    }

    pub(super) fn free(&self) -> bool {
        self.phase != Phase::Scanning && !self.busy()
    }

    pub fn enabled_patterns(&self) -> impl Iterator<Item = &JunkPattern> {
        self.patterns.iter().filter(|p| p.enabled)
    }

    /// Drives first, by letter, then folders as they were added.
    pub fn roots(&self) -> Vec<String> {
        self.picked.iter().map(|d| format!(r"{d}\")).chain(self.folders.iter().cloned()).collect()
    }

    pub fn can_scan(&self) -> bool {
        self.free() && self.enabled_patterns().next().is_some() && !(self.picked.is_empty() && self.folders.is_empty())
    }

    pub fn found(&self) -> (usize, u64) {
        self.groups.iter().fold((0, 0), |(n, bytes), g| (n + g.files.len(), bytes + g.bytes))
    }

    /// The ticked files still in the list.
    pub fn chosen(&self) -> (usize, u64) {
        let ticked = self.groups.iter().filter(|g| g.ticked > 0).flat_map(|g| &g.files);
        ticked.filter(|f| self.selected.contains(&f.path)).fold((0, 0), |(n, bytes), f| (n + 1, bytes + f.size_bytes))
    }

    pub fn can_remove(&self) -> bool {
        self.phase != Phase::Scanning && !self.busy() && self.groups.iter().any(|g| g.ticked > 0)
    }

    fn put(&mut self, files: Vec<JunkFile>) {
        let mut touched = BTreeSet::new();
        for file in files {
            let at = self.groups.iter().position(|g| g.pattern == file.pattern).unwrap_or_else(|| {
                let pattern = file.pattern.clone();
                self.groups.push(Group { pattern, files: Vec::new(), bytes: 0, ticked: 0 });
                self.groups.len() - 1
            });
            self.groups[at].files.push(file);
            touched.insert(at);
        }
        for at in touched {
            let by_size =
                |a: &JunkFile, b: &JunkFile| b.size_bytes.cmp(&a.size_bytes).then_with(|| a.path.cmp(&b.path));
            self.groups[at].files.sort_by(by_size);
        }
        // In the order of the person's own list.
        let place = |g: &Group| self.patterns.iter().position(|p| p.pattern == g.pattern).unwrap_or(usize::MAX);
        self.groups.sort_by_key(place);
        self.recount();
    }

    fn recount(&mut self) {
        self.groups.retain(|g| !g.files.is_empty());
        for g in &mut self.groups {
            g.bytes = g.files.iter().map(|f| f.size_bytes).sum();
            g.ticked = g.files.iter().filter(|f| self.selected.contains(&f.path)).count();
        }
    }

    fn start(&mut self) -> Vec<Effect> {
        self.phase = Phase::Scanning;
        self.stopping = false;
        self.progress = JunkProgress::default();
        self.summary = None;
        self.refused.clear();
        self.error = None;
        self.groups.clear();
        self.selected.clear();
        self.expanded.clear();
        self.confirming = false;
        self.taken.clear();
        vec![Effect::Scan { generation: self.generation, roots: self.roots(), patterns: self.patterns.clone() }]
    }

    fn event(&mut self, event: JunkEvent) -> Vec<Effect> {
        match event {
            JunkEvent::Start(prepared) => self.refused = prepared.refused,
            JunkEvent::Files(files) => {
                let safe = files.iter().filter(|f| is_preselected(&f.pattern)).map(|f| f.path.clone());
                self.selected.extend(safe);
                self.put(files);
            }
            JunkEvent::Progress(progress) => self.progress = progress,
            JunkEvent::ScanDone(summary) => {
                self.summary = Some(summary);
                self.phase = Phase::Done;
            }
            JunkEvent::Nothing { reason, refused } => {
                self.refused = refused;
                self.error = Some(ScanError::Nothing(reason));
                self.phase = Phase::Done;
            }
            JunkEvent::Removed(removal, _) => return self.removed(removal),
            // One job at a time: an error is about the one that is running.
            JunkEvent::Error(why) if self.removing => {
                self.removing = false;
                return vec![Effect::SayFailed(why)];
            }
            JunkEvent::Error(why) => {
                self.error = Some(ScanError::Failed(why));
                self.phase = Phase::Done;
            }
        }
        vec![]
    }

    /// What is gone leaves the list; what was kept stays, still ticked.
    fn removed(&mut self, removal: Box<JunkRemoval>) -> Vec<Effect> {
        self.removing = false;
        let kept: HashSet<String> = removal.result.skipped.iter().map(|h| h.path.to_lowercase()).collect();
        let mut gone = Vec::new();
        for g in &mut self.groups {
            for file in std::mem::take(&mut g.files) {
                if self.selected.contains(&file.path) && !kept.contains(&file.path.to_lowercase()) {
                    gone.push(file);
                } else {
                    g.files.push(file);
                }
            }
        }
        for file in &gone {
            self.selected.remove(&file.path);
        }
        self.recount();
        if let Some(batch) = &removal.result.quarantine_batch {
            self.taken.push((batch.clone(), gone));
        }
        vec![Effect::SayRemoved(removal)]
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        let generation = self.generation;
        match msg {
            Msg::Drives(g, drives) if g == generation => self.drives = drives,
            Msg::ToggleDrive(drive) if self.free() => {
                if !self.picked.remove(&drive) {
                    self.picked.insert(drive);
                }
            }
            Msg::Typed(text) if self.free() => self.typed = text,
            Msg::AddTyped if self.free() && !self.typed.trim().is_empty() => {
                add_folder(&mut self.folders, &std::mem::take(&mut self.typed));
            }
            Msg::Browse if self.free() => {
                self.pick_error = None;
                self.picking = true;
                return vec![Effect::Pick { generation }];
            }
            Msg::Picked(g, answer) if g == generation && self.picking => {
                self.picking = false;
                match answer {
                    Ok(Some(path)) => add_folder(&mut self.folders, &path),
                    Ok(None) => {}
                    Err(why) => self.pick_error = Some(why),
                }
            }
            Msg::RemoveFolder(path) if self.free() => self.folders.retain(|f| *f != path),
            Msg::Scan if self.can_scan() => return self.start(),
            Msg::Stop if self.phase == Phase::Scanning && !self.stopping => {
                self.stopping = true;
                return vec![Effect::Stop];
            }
            Msg::Event(g, event) if g == generation => return self.event(event),
            Msg::ToggleFile(path) if !self.removing => {
                if !self.selected.remove(&path) {
                    self.selected.insert(path);
                }
                self.settle();
            }
            Msg::ToggleGroup(pattern) if !self.removing => {
                let Some(g) = self.groups.iter().find(|g| g.pattern == pattern) else { return vec![] };
                let paths: Vec<String> = g.files.iter().map(|f| f.path.clone()).collect();
                if g.tick() == Tick::All {
                    for path in &paths {
                        self.selected.remove(path);
                    }
                } else {
                    self.selected.extend(paths);
                }
                self.settle();
            }
            Msg::Expand(pattern) => {
                if !self.expanded.remove(&pattern) {
                    self.expanded.insert(pattern);
                }
            }
            Msg::Scrolled(y) => self.scroll = y,
            Msg::Ask if self.can_remove() => self.confirming = true,
            Msg::CancelAsk => self.confirming = false,
            Msg::Remove if self.confirming && self.can_remove() => {
                self.confirming = false;
                self.removing = true;
                let files = self.groups.iter().flat_map(|g| &g.files);
                let paths = files.filter(|f| self.selected.contains(&f.path)).map(|f| f.path.clone()).collect();
                return vec![Effect::Remove { generation, paths, patterns: self.patterns.clone() }];
            }
            // They are back on disk: back in the list, unticked.
            Msg::Restored(batches) => {
                let (back, rest) = std::mem::take(&mut self.taken).into_iter().partition(|(b, _)| batches.contains(b));
                self.taken = rest;
                let back: Vec<(String, Vec<JunkFile>)> = back;
                self.put(back.into_iter().flat_map(|(_, files)| files).collect());
            }
            Msg::Reveal(path) => return vec![Effect::Reveal(path)],
            Msg::RevealFailed(why) => return vec![Effect::SayRevealFailed(why)],
            Msg::EditPatterns if !self.busy() => return self.leave(Effect::OpenSettings),
            Msg::Close if !self.busy() => return self.leave(Effect::Close),
            _ => {}
        }
        vec![]
    }

    /// After a tick: a question about another number of files is another
    /// question, and one about none is no question.
    fn settle(&mut self) {
        self.recount();
        self.confirming &= self.groups.iter().any(|g| g.ticked > 0);
    }

    fn leave(&self, how: Effect) -> Vec<Effect> {
        if self.phase == Phase::Scanning { vec![Effect::Stop, how] } else { vec![how] }
    }
}

/* ---------------------------------------------------------------- the words */

pub(super) fn sized(c: &Ctx, key: &str, name: &'static str, n: usize, bytes: u64) -> String {
    let size = FluentValue::from(format_bytes(Some(bytes), c.units));
    c.catalog.t(key, &[(name, grouped_count(n as u64)), ("size", size)])
}

/// The word Settings' choice has in the catalog.
pub(super) fn mode_key(mode: Mode) -> &'static str {
    match mode {
        Mode::Quarantine => "quarantine",
        Mode::Recycle => "recycle",
        Mode::Delete => "delete",
    }
}

pub fn question(s: &Junk, c: &Ctx) -> String {
    let (n, bytes) = s.chosen();
    sized(c, &format!("junkFiles.confirm.{}", mode_key(s.mode)), "n", n, bytes)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Strong,
    Plain,
    Quiet,
    Warning,
}

/// What a finished scan has to say, above the files.
pub fn outcome(s: &Junk, c: &Ctx) -> Vec<(Tone, String)> {
    if s.phase != Phase::Done || s.error.is_some() {
        return Vec::new();
    }
    let t = |key: &str| c.catalog.t(key, &[]);
    let (n, bytes) = s.found();
    let stopped = s.summary.as_ref().is_some_and(|r| r.truncated == Some("aborted"));
    let mut out = vec![match (n, stopped) {
        (0, true) => (Tone::Plain, t("junkFiles.stoppedEmpty")),
        // Emptied by a removal is not "nothing was found".
        (0, false) if s.summary.as_ref().is_some_and(|r| r.offered > 0) => return Vec::new(),
        (0, false) => (Tone::Plain, t("junkFiles.empty")),
        (n, stopped) => {
            let found = sized(c, "junkFiles.found", "count", n, bytes);
            (Tone::Strong, if stopped { format!("{found} \u{b7} {}", t("junkFiles.stopped")) } else { found })
        }
    }];
    let Some(r) = &s.summary else { return out };
    let k = &r.skipped;
    let kinds =
        [("recent", k.recent), ("protected", k.protected), ("excluded", k.excluded), ("executable", k.executable)];
    let kinds: Vec<_> = kinds.into_iter().filter(|(_, n)| *n > 0).collect();
    if !kinds.is_empty() {
        let lead = c.catalog.t("junkFiles.skipped.lead", &[("n", grouped_count(kinds.iter().map(|k| k.1).sum()))]);
        let parts: Vec<String> = kinds
            .iter()
            .map(|(kind, n)| {
                let args = [("n", grouped_count(*n)), ("hours", grouped_count(s.recent_hours))];
                c.catalog.t(&format!("junkFiles.skipped.{kind}"), &args)
            })
            .collect();
        out.push((Tone::Quiet, format!("{lead} {}", parts.join(" \u{b7} "))));
    }
    let folders = k.protected_folders + k.excluded_folders;
    if folders > 0 {
        out.push((Tone::Quiet, c.catalog.t("junkFiles.skipped.folders", &[("n", grouped_count(folders))])));
    }
    match r.truncated {
        None | Some("aborted" | "depth") => {}
        Some("matches") => out.push((Tone::Warning, t("junkFiles.truncatedMatches"))),
        Some(_) => out.push((Tone::Warning, t("junkFiles.truncated"))),
    }
    for path in &r.unreadable {
        let args = [("path", FluentValue::from(path.as_str()))];
        out.push((Tone::Warning, c.catalog.t("junkFiles.unreadable", &args)));
    }
    out
}

pub fn error_words(error: &ScanError, c: &Ctx) -> String {
    match error {
        ScanError::Nothing(reason) => c.catalog.t(&format!("junkFiles.errors.{reason}"), &[]),
        ScanError::Failed(why) => c.catalog.t("junkFiles.errors.failed", &[("m", FluentValue::from(why.as_str()))]),
    }
}

pub(super) fn refused_words(root: &RefusedRoot, c: &Ctx) -> String {
    c.catalog.t(&format!("junkFiles.refusedRoot.{}", root.reason), &[("p", FluentValue::from(root.path.as_str()))])
}

/* ----------------------------------------------------------------- the view */

pub fn view<'a>(s: &'a Junk, c: Ctx<'a>) -> Element<'a, Msg> {
    responsive(move |room| {
        let size = Size::new(room.width.min(WIDTH), room.height.min((room.height + 48.0) * 0.88));
        let p = c.palette;
        // Scan and Stop stand below the part that scrolls: with a few folders
        // added, Stop would otherwise be out of sight while it is needed.
        let top = container(places(s, &c, size.width - 48.0)).padding(Padding { bottom: 0.0, ..Padding::new(24.0) });
        let top = container(parts::scroll(top, p)).max_height((room.height + 48.0) * 0.46 - ACT);
        let act = container(act(s, &c)).padding([0.0, 24.0]).center_y(ACT);
        let list = parts::scroll(container(results(s, &c, size)).padding([16.0, 24.0]), p)
            .on_scroll(|v| Msg::Scrolled(v.absolute_offset().y));
        let bar = container(footer(s, &c)).padding([14.0, 24.0]);
        let lines = column![
            top,
            act,
            parts::hairline(p.border_subtle),
            container(list).height(Length::Fill),
            parts::hairline(p.border_subtle),
            bar
        ];
        container(parts::sheet(lines, WIDTH, size.height, c.glass)).center(Length::Fill).into()
    })
    .into()
}

fn heading<'a>(word: String, c: &Ctx<'a>) -> Element<'a, Msg> {
    mono_label(word, 11.0, c.palette.text_muted).into()
}

fn places<'a>(s: &'a Junk, c: &Ctx<'a>, room: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let free = s.free();
    let intro = container(label(t("junkFiles.intro"), 13.0, p.text_secondary)).max_width(640);
    let mut out = column![column![parts::title(t("junkFiles.title"), p), intro].spacing(8)].spacing(16);

    let mut place = column![heading(t("junkFiles.where"), c)].spacing(10);
    if !s.drives.is_empty() {
        let chips = s.drives.iter().map(|d| drive_chip(d, s.picked.contains(&d.disk.drive), free, c));
        place = place.push(Row::with_children(chips).spacing(8).wrap().vertical_spacing(8));
    }
    let field = text_input(&t("junkFiles.folderPlaceholder"), &s.typed)
        .on_input_maybe(free.then_some(Msg::Typed))
        .on_submit(Msg::AddTyped)
        .padding([10.0, 14.0])
        .size(12.5)
        .font(mono(font::Weight::Normal))
        .style(move |_, status| text_input::Style {
            background: Background::Color(p.bg_panel),
            border: Border {
                color: if matches!(status, text_input::Status::Focused { .. }) {
                    p.accent_primary
                } else {
                    p.border_subtle
                },
                width: 1.0,
                radius: 12.0.into(),
            },
            icon: p.text_muted,
            placeholder: p.text_muted,
            value: p.text_primary,
            selection: p.accent_primary_soft,
        });
    let add = (free && !s.typed.trim().is_empty()).then_some(Msg::AddTyped);
    place = place.push(
        row![
            field,
            ghost(t("uninstallerV3.forced.browse"), 12.5, true, free.then_some(Msg::Browse), p),
            ghost(t("junkFiles.addFolder"), 12.5, true, add, p),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    );
    if let Some(why) = &s.pick_error {
        let words = c.catalog.t("uninstallerV3.forced.pickFailed", &[("m", FluentValue::from(why.as_str()))]);
        place = place.push(label(words, 12.0, p.danger));
    }
    if !s.folders.is_empty() {
        let chips = s.folders.iter().map(|folder| {
            let remove = free.then(|| Msg::RemoveFolder(folder.clone()));
            let word = mono_label(fit(folder, room - 60.0, 12.0, true), 12.0, p.text_secondary);
            chip(row![word, parts::cross(remove, p)].spacing(4).align_y(Alignment::Center), [2.0, 8.0], 8.0, c)
        });
        place = place.push(Row::with_children(chips).spacing(6).wrap().vertical_spacing(6));
    }
    out = out.push(place);

    let mut looking = vec![heading(t("junkFiles.lookingFor"), c)];
    if s.enabled_patterns().next().is_none() {
        looking.push(label(t("junkFiles.errors.noPatterns"), 12.0, p.warning).into());
    }
    looking.extend(
        s.enabled_patterns()
            .map(|one| chip(mono_label(one.pattern.as_str(), 11.5, p.text_secondary), [2.0, 7.0], 4.0, c)),
    );
    looking.push(link(t("junkFiles.editPatterns"), (!s.busy()).then_some(Msg::EditPatterns), c));
    out.push(Row::with_children(looking).spacing(8).align_y(Alignment::Center).wrap().vertical_spacing(6)).into()
}

/// Scan, or Stop with how far it is.
fn act<'a>(s: &'a Junk, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let mut act = row![].spacing(12).align_y(Alignment::Center);
    if s.phase == Phase::Scanning {
        let args = [("entries", grouped_count(s.progress.entries)), ("found", grouped_count(s.found().0 as u64))];
        act = act
            .push(parts::stop(t("deepClean.stop"), (!s.stopping).then_some(Msg::Stop), p))
            .push(spinner(12.0, p.accent_primary))
            .push(mono_label(c.catalog.t("junkFiles.progress", &args), 12.0, p.text_secondary));
    } else {
        let word = if s.phase == Phase::Done { "junkFiles.scanAgain" } else { "junkFiles.scan" };
        act = act.push(primary(t(word), s.can_scan().then_some(Msg::Scan), p));
        if s.picked.is_empty() && s.folders.is_empty() {
            act = act.push(label(t("junkFiles.noPlaces"), 12.0, p.text_muted));
        }
    }
    act.into()
}

fn chip<'a>(content: impl Into<Element<'a, Msg>>, padding: [f32; 2], radius: f32, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    container(content)
        .padding(padding)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.surface_subtle)),
            border: Border { color: p.border_subtle, width: 1.0, radius: radius.into() },
            ..container::Style::default()
        })
        .into()
}

/// A word that is a button, in the accent colour.
fn link<'a>(word: String, on_press: Option<Msg>, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let face = |ink: Color| Face { fill: Color::TRANSPARENT, border: Color::TRANSPARENT, ink };
    let dim = Color { a: p.accent_primary.a * 0.5, ..p.accent_primary };
    let look = Look {
        rest: face(if on_press.is_some() { p.accent_primary } else { dim }),
        hover: face(p.accent_primary_deep),
        press: face(p.accent_primary_deep),
        selected: None,
        border_width: 0.0,
        radius: 4.0,
    };
    let word = container(plain(word, 12.0).font(geist(font::Weight::Medium))).center_y(24);
    SoftButton::new(word, look).padding([0.0, 4.0]).on_press_maybe(on_press).into()
}

/// A drive that can be ticked: its letter, its name, and how full it is.
fn drive_chip<'a>(d: &'a LocalDrive, on: bool, free: bool, c: &Ctx<'a>) -> Element<'a, Msg> {
    const CHIP: f32 = 200.0;
    const INNER: f32 = CHIP - 26.0;
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let badge = |word: String| {
        container(plain(word, 11.0).color(p.text_secondary)).padding([1.0, 6.0]).style(move |_| container::Style {
            border: Border { color: p.control_border, width: 1.0, radius: 10.0.into() },
            ..container::Style::default()
        })
    };
    let badges: Vec<String> = [(d.system, "system"), (d.removable, "removable")]
        .into_iter()
        .filter(|(is, _)| *is)
        .map(|(_, key)| t(&format!("diskMapV3.drives.{key}")))
        .collect();
    let taken: f32 = badges.iter().map(|b| measure::width(b, 11.0, false) + 14.0 + 8.0).sum();
    let letter = plain(d.disk.drive.as_str(), 13.0).font(mono(font::Weight::Semibold)).color(p.text_primary);
    let name = fit(&d.disk.label, (INNER - 30.0 - taken).max(0.0), 12.0, false);
    let mut line = row![letter].spacing(8).align_y(Alignment::Center);
    if !name.is_empty() {
        line = line.push(plain(name, 12.0).color(p.text_secondary));
    }
    for word in badges {
        line = line.push(badge(word));
    }
    let used = d.disk.total_bytes.saturating_sub(d.disk.free_bytes);
    let share = (used as f64 / d.disk.total_bytes.max(1) as f64) as f32;
    let bar = |width: f32, fill: Color| {
        container(space()).width(width).height(5).style(move |_| container::Style {
            background: Some(Background::Color(fill)),
            border: Border { radius: 2.5.into(), ..Border::default() },
            ..container::Style::default()
        })
    };
    let bar = iced::widget::stack![bar(INNER, p.surface_strong), bar(INNER * share.max(0.02), p.accent_primary)];
    let size = |bytes: u64| FluentValue::from(format_bytes(Some(bytes), c.units));
    let usage = c.catalog.t("diskMapV3.drives.usage", &[("a", size(used)), ("b", size(d.disk.total_bytes))]);
    let lines = column![line, bar, mono_label(fit(&usage, INNER, 11.0, true), 11.0, p.text_muted)].spacing(6);
    let face = |fill: Color, border: Color| Face { fill, border, ink: p.text_primary };
    let look = Look {
        rest: face(Color::TRANSPARENT, p.border_subtle),
        hover: face(p.surface_hover, p.border_hover),
        press: face(p.surface_hover, p.border_hover),
        selected: Some(face(p.surface_hover, p.accent_primary)),
        border_width: 1.0,
        radius: 12.0,
    };
    let press = free.then(|| Msg::ToggleDrive(d.disk.drive.clone()));
    SoftButton::new(container(lines).width(INNER), look).padding([9.0, 13.0]).selected(on).on_press_maybe(press).into()
}

/// The rows of a group near the part of the list that is on screen: how many are
/// skipped above, and up to which one is drawn. `top` is the group's own place
/// below whatever text stands above the groups, which is at most `lead` high.
pub fn window(shown: usize, top: f32, scroll: f32, lead: f32, view: f32) -> (usize, usize) {
    let first = ((scroll - lead - view - top) / density::row(ROW)).floor().max(0.0) as usize;
    let last = ((scroll + 2.0 * view - top) / density::row(ROW)).ceil().max(0.0) as usize;
    let last = last.min(shown);
    (first.min(last), last)
}

fn results<'a>(s: &'a Junk, c: &Ctx<'a>, size: Size) -> Element<'a, Msg> {
    let p = c.palette;
    let mut said = column![].spacing(4);
    let mut lines = 0;
    let mut say = |said: iced::widget::Column<'a, Msg>, words: String, size: f32, ink: Color| {
        lines += 1;
        said.push(label(words, size, ink))
    };
    if let Some(error) = &s.error {
        let words = label(error_words(error, c), 12.5, p.danger);
        said = said.push(container(words).padding([12.0, 14.0]).width(Length::Fill).style(move |_| container::Style {
            background: Some(Background::Color(p.danger_soft)),
            border: Border { color: Color { a: 0.25, ..p.danger }, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        }));
    }
    for root in &s.refused {
        said = say(said, refused_words(root, c), 12.0, p.warning);
    }
    if s.phase == Phase::Idle && s.error.is_none() {
        said = say(said, c.catalog.t("junkFiles.idle", &[]), 12.5, p.text_muted);
    }
    for (tone, words) in outcome(s, c) {
        let (size, ink) = match tone {
            Tone::Strong => (12.5, p.text_primary),
            Tone::Plain => (13.0, p.text_secondary),
            Tone::Quiet => (12.0, p.text_muted),
            Tone::Warning => (12.0, p.warning),
        };
        said = say(said, words, size, ink);
    }
    // More than those lines can take, wrapped: drawing a few rows too many
    // costs nothing, one too few is a hole in the list.
    let lead = 300.0 + 80.0 * lines as f32;
    let whole: f32 = s.groups.iter().map(|g| g.height(s.expanded.contains(&g.pattern)) + GROUP_GAP).sum();
    let scroll = s.scroll.min(whole + lead);
    let mut groups = column![].spacing(GROUP_GAP);
    let mut top = 0.0;
    for g in &s.groups {
        let all = s.expanded.contains(&g.pattern);
        let seen = window(g.shown(all), top + GROUP_HEAD, scroll, lead, size.height);
        groups = groups.push(group(s, g, all, seen, c, size.width - 48.0));
        top += g.height(all) + GROUP_GAP;
    }
    if s.groups.is_empty() { said.into() } else { column![said, groups].spacing(12).into() }
}

fn group<'a>(
    s: &'a Junk,
    g: &'a Group,
    all: bool,
    (first, last): (usize, usize),
    c: &Ctx<'a>,
    width: f32,
) -> Element<'a, Msg> {
    let p = c.palette;
    let tick = (!s.removing).then(|| Msg::ToggleGroup(g.pattern.clone()));
    let mut name = row![mono_label(g.pattern.as_str(), 12.5, p.text_primary).font(mono(font::Weight::Medium))]
        .spacing(8)
        .align_y(Alignment::Center);
    if let Some(key) = describe(&g.pattern) {
        name = name.push(plain(c.catalog.t(&format!("junkFiles.describe.{key}"), &[]), 12.0).color(p.text_muted));
    }
    let total = sized(c, "junkFiles.found", "count", g.files.len(), g.bytes);
    let head = row![
        tick_box(g.tick(), 15.0, 24.0, tick, p),
        container(name).width(Length::Fill).clip(true),
        plain(total, 12.0).color(p.text_secondary)
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let head = container(head).padding([0.0, 12.0]).center_y(GROUP_HEAD - 1.0);

    let shown = g.shown(all);
    let mut rows = column![space().height(first as f32 * density::row(ROW))];
    for file in &g.files[first..last] {
        rows = rows.push(file_row(s, file, c, width - 2.0));
    }
    rows = rows.push(space().height((shown - last) as f32 * density::row(ROW)));
    let mut lines = column![head, parts::hairline(p.border_subtle), container(rows).padding([LIST_PAD, 0.0])];
    if g.files.len() > ROWS_PER_GROUP {
        let word = if all {
            c.catalog.t("junkFiles.group.showFewer", &[])
        } else {
            c.catalog.t("junkFiles.group.showAll", &[("n", grouped_count(g.files.len() as u64))])
        };
        let more = link(word, Some(Msg::Expand(g.pattern.clone())), c);
        lines = lines.push(container(more).padding([0.0, 8.0]).height(GROUP_FOOT));
    }
    container(lines)
        .padding(1)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.surface_subtle)),
            border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .into()
}

fn file_row<'a>(s: &'a Junk, file: &'a JunkFile, c: &Ctx<'a>, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let (name, head, tail) = split_path(&file.path);
    // The tick, the two columns, the folder button and the gaps between them.
    let room = width - (12.0 + 24.0 + 8.0) - (12.0 + SIZE_WIDTH) - (12.0 + WHEN_WIDTH) - (8.0 + 32.0 + 8.0);
    let names = column![
        plain(fit(name, room, 12.5, false), 12.5).color(p.text_primary),
        mono_label(folder_line(head, tail, room), 11.0, p.text_muted),
    ];
    let when = format_short_date_time(file.mtime_ms).unwrap_or_default();
    let tick = if s.selected.contains(&file.path) { Tick::All } else { Tick::None };
    let line = row![
        tick_box(tick, 15.0, 24.0, None, p),
        container(names).width(Length::Fill).padding(Padding { right: 4.0, ..Padding::ZERO }),
        container(plain(format_bytes(Some(file.size_bytes), c.units), 12.0).color(p.text_secondary))
            .align_right(SIZE_WIDTH),
        container(mono_label(when, 11.0, p.text_muted)).align_right(WHEN_WIDTH),
        parts::icon_button(FOLDER, 15.0, 32.0, Some(Msg::Reveal(file.path.clone())), p),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    // The whole row is the box's target.
    button(container(line).center_y(density::row(ROW)))
        .padding(Padding { left: 12.0, right: 8.0, ..Padding::ZERO })
        .width(Length::Fill)
        .height(density::row(ROW))
        .on_press_maybe((!s.removing).then(|| Msg::ToggleFile(file.path.clone())))
        .style(move |_, status| button::Style {
            background: matches!(status, button::Status::Hovered | button::Status::Pressed)
                .then_some(Background::Color(p.surface_hover)),
            border: Border { radius: 8.0.into(), ..Border::default() },
            ..button::Style::default()
        })
        .into()
}

fn footer<'a>(s: &'a Junk, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let word = t(&format!("junkFiles.removeButton.{}", mode_key(s.mode)));
    let red = |word: String, press: Option<Msg>| danger(word, 12.5, [9.0, 17.0], press, p);
    let (words, buttons) = if s.confirming {
        // Red words only where nothing can bring the files back.
        let ink = if s.mode == Mode::Delete { p.danger } else { p.text_primary };
        let buttons = row![
            ghost(t("deepClean.confirm.cancel"), 12.5, true, Some(Msg::CancelAsk), p),
            red(word, Some(Msg::Remove))
        ];
        (label(question(s, c), 12.5, ink), buttons)
    } else {
        let (n, bytes) = s.chosen();
        let words = label(sized(c, "junkFiles.selected", "n", n, bytes), 12.5, p.text_primary);
        let word = if s.removing { t("junkFiles.removing") } else { word };
        let buttons = row![
            ghost(t("junkFiles.close"), 12.5, true, (!s.busy()).then_some(Msg::Close), p),
            red(word, s.can_remove().then_some(Msg::Ask))
        ];
        (words.font(geist(font::Weight::Medium)), buttons)
    };
    row![words.width(Length::Fill), buttons.spacing(10)].spacing(16).align_y(Alignment::Center).into()
}
