//! The Disk Map's dialogs: what something is (3.x `PropertiesDialog`), whether to
//! move it to Quarantine, and the scans kept on this PC (`SavedScansPanel.jsx`).
use std::sync::Arc;

use iced::widget::{column, container, row, space, text_input};
use iced::{Alignment, Background, Border, Color, Element, Length, font};
use prune_core::disk::Tree;
use prune_core::disk::compare::{Change, Comparison};
use prune_core::disk::saved::{Meta, Source};
use prune_core::i18n::{Catalog, FluentValue};
use prune_core::programs::view::{format_bytes, format_local_date};

use super::state::{Current, Said, Subject};
use super::words::{figure, moment, signed};
use crate::applications::widgets::{checkbox, chip_box, ghost, mono_label, plain, with_alpha};
use crate::deep_clean::parts::{ends, hairline, scroll, sheet};
use crate::measure;
use crate::screen::geist;
use crate::toast::Tone;
use crate::uninstall::view::{Ctx, danger, label, primary};

const NARROW: f32 = 520.0;
const WIDE: f32 = 720.0;
const PAD: f32 = 24.0;
/// 3.x's `maxLength`.
const LONGEST_NAME: usize = 120;
/// The two a comparison is of.
const PICKED: usize = 2;

pub enum Dialog {
    Properties(Subject),
    Move(Box<Subject>),
    Saved(Saved),
    /// Everything ticked, biggest first, and why any of it stayed last time.
    Ticked(Vec<Subject>, Vec<Option<String>>),
}

/// The scans kept on this PC.
#[derive(Debug, Default)]
pub struct Saved {
    /// Answers to an earlier opening of this dialog are late.
    pub number: u64,
    /// The scan on the page, which can be kept.
    pub current: Option<Current>,
    pub name: String,
    pub scans: Option<Vec<Meta>>,
    pub error: Option<String>,
    pub saving: bool,
    pub opening: bool,
    /// The scan whose deletion is being asked about.
    pub asking: Option<String>,
    pub picked: Vec<String>,
    pub comparing: Option<Comparing>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Comparing {
    Working,
    Done(Arc<Compared>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Compared {
    pub older: Meta,
    pub newer: Meta,
    pub comparison: Comparison,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Close,
    /// Move it to Quarantine.
    Confirm,
    /// Take one off the list being reviewed.
    Untick(String),
    Listed(u64, Vec<Meta>),
    Name(String),
    Save,
    Kept(u64, Result<String, String>),
    Pick(String),
    AskDelete(String),
    KeepIt,
    Delete(String),
    Compare,
    Compared(u64, Option<Arc<Compared>>),
    Back,
    Open(String),
    Opened(u64, Option<Arc<(Meta, Tree)>>),
}

#[derive(Debug, Clone)]
pub enum Effect {
    Close,
    Move(Box<Subject>),
    Untick(String),
    MoveTicked,
    Save { number: u64, current: Current, name: String },
    Delete { number: u64, id: String },
    Compare { number: u64, ids: [String; 2] },
    Open { number: u64, id: String },
    Show(Arc<(Meta, Tree)>),
    Say(Said),
}

impl Saved {
    pub fn new(number: u64, current: Option<Current>, now_ms: u64) -> Saved {
        let name = current.as_ref().map_or_else(String::new, |c| {
            format!("{}: {}", c.letter, format_local_date(now_ms).unwrap_or_default()).trim_end().to_owned()
        });
        Saved { number, current, name, ..Saved::default() }
    }

    fn update(&mut self, msg: Msg, catalog: &Catalog) -> Vec<Effect> {
        let number = self.number;
        match msg {
            Msg::Listed(n, scans) if n == number => {
                self.picked.retain(|id| scans.iter().any(|m| m.id == *id));
                self.scans = Some(scans);
            }
            Msg::Name(name) => self.name = name.chars().take(LONGEST_NAME).collect(),
            Msg::Save if !self.saving => {
                if let Some(current) = self.current.clone() {
                    (self.saving, self.error) = (true, None);
                    return vec![Effect::Save { number, current, name: self.name.trim().to_owned() }];
                }
            }
            Msg::Kept(n, result) if n == number => {
                self.saving = false;
                match result {
                    Ok(name) => {
                        let words = catalog.t("diskMapV3.saved.saved", &[("a", FluentValue::from(name))]);
                        return vec![Effect::Say(Said { tone: Tone::Success, words, ..Said::default() })];
                    }
                    Err(why) => self.error = Some(why),
                }
            }
            Msg::Pick(id) => {
                if let Some(at) = self.picked.iter().position(|p| *p == id) {
                    self.picked.remove(at);
                } else {
                    // A third takes the place of the first.
                    if self.picked.len() == PICKED {
                        self.picked.remove(0);
                    }
                    self.picked.push(id);
                }
            }
            Msg::AskDelete(id) => self.asking = Some(id),
            Msg::KeepIt => self.asking = None,
            Msg::Delete(id) => {
                (self.asking, self.error) = (None, None);
                self.picked.retain(|p| *p != id);
                return vec![Effect::Delete { number, id }];
            }
            Msg::Compare => {
                if let [a, b] = self.picked.as_slice() {
                    let ids = [a.clone(), b.clone()];
                    (self.comparing, self.error) = (Some(Comparing::Working), None);
                    return vec![Effect::Compare { number, ids }];
                }
            }
            Msg::Compared(n, result) if n == number && self.comparing.is_some() => {
                self.error = result.is_none().then(|| GONE.to_owned());
                self.comparing = result.map(Comparing::Done);
            }
            Msg::Back => self.comparing = None,
            Msg::Open(id) if !self.opening => {
                (self.opening, self.error) = (true, None);
                return vec![Effect::Open { number, id }];
            }
            Msg::Opened(n, found) if n == number => {
                self.opening = false;
                match found {
                    Some(found) => return vec![Effect::Show(found), Effect::Close],
                    None => self.error = Some(GONE.to_owned()),
                }
            }
            _ => {}
        }
        Vec::new()
    }
}

/// 3.x's own words, which it does not translate either.
const GONE: &str = "That saved scan could not be read.";

impl Dialog {
    pub fn update(&mut self, msg: Msg, catalog: &Catalog) -> Vec<Effect> {
        if msg == Msg::Close {
            return vec![Effect::Close];
        }
        match self {
            Dialog::Properties(_) => Vec::new(),
            Dialog::Move(subject) if msg == Msg::Confirm => vec![Effect::Close, Effect::Move(subject.clone())],
            Dialog::Move(_) => Vec::new(),
            Dialog::Ticked(list, why) => match msg {
                Msg::Confirm => vec![Effect::Close, Effect::MoveTicked],
                Msg::Untick(path) => {
                    if let Some(at) = list.iter().position(|s| s.path == path) {
                        list.remove(at);
                        why.remove(at);
                    }
                    let mut effects = vec![Effect::Untick(path)];
                    if list.is_empty() {
                        effects.push(Effect::Close);
                    }
                    effects
                }
                Msg::Close => vec![Effect::Close],
                _ => Vec::new(),
            },
            Dialog::Saved(s) => s.update(msg, catalog),
        }
    }

    pub fn label(&self, catalog: &Catalog) -> String {
        match self {
            Dialog::Properties(s) => s.name.clone(),
            Dialog::Move(_) => catalog.t("diskMap.removeModal.label", &[]),
            Dialog::Ticked(..) => catalog.t("diskMap.ticks.title", &[]),
            Dialog::Saved(_) => catalog.t("diskMapV3.saved.title", &[]),
        }
    }
}

pub fn kind(subject: &Subject, catalog: &Catalog) -> String {
    let key = if subject.is_folder { "folder" } else { "file" };
    catalog.t(&format!("diskMap.removeModal.{key}"), &[])
}

/// What is known of a thing: each fact's name and its value.
pub fn facts(s: &Subject, c: &Ctx) -> Vec<(String, String)> {
    let t = |key: &str| c.catalog.t(key, &[]);
    let size = |b: Option<u64>| b.map_or_else(|| figure(None), |b| format_bytes(Some(b), c.units));
    let mut out = vec![
        (t("diskMapV3.props.path"), s.path.clone()),
        (t("diskMapV3.props.type"), kind(s, c.catalog)),
        (t("diskMap.folderTable.columns.size"), size(s.scanned.then_some(s.size))),
        (t("diskMapV3.columns.allocated"), size(s.allocated)),
    ];
    if s.is_folder {
        out.push((t("diskMap.folderTable.columns.files"), figure(s.counts.map(|c| c.files))));
        out.push((t("diskMap.folderTable.columns.folders"), figure(s.counts.map(|c| c.folders))));
    }
    out.push((t("diskMap.folderTable.columns.modified"), moment(s.modified)));
    out
}

pub fn view<'a>(d: &'a Dialog, c: Ctx<'a>) -> Element<'a, Msg> {
    let (body, width) = match d {
        Dialog::Properties(s) => (properties(s, &c), NARROW),
        Dialog::Move(s) => (moving(s, &c), NARROW),
        Dialog::Saved(s) => (saved(s, &c), WIDE),
        Dialog::Ticked(list, why) => (ticked(list, why, &c), WIDE),
    };
    sheet(scroll(container(body).padding(PAD), c.palette), width, 680.0, c.glass)
}

fn heading<'a>(word: String, size: f32, c: &Ctx<'a>) -> Element<'a, Msg> {
    label(word, size, c.palette.text_primary).font(geist(font::Weight::Semibold)).into()
}

fn properties<'a>(s: &'a Subject, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let mut list = column![].spacing(8);
    for (name, value) in facts(s, c) {
        list = list.push(row![
            container(label(name, 12.5, p.text_muted)).width(120),
            mono_label(value, 12.0, p.text_primary)
                .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
                .width(Length::Fill),
        ]);
    }
    let close = ghost(c.catalog.t("diskMapV3.props.close", &[]), 12.5, true, Some(Msg::Close), p);
    column![heading(s.name.clone(), 20.0, c), space().height(16), list, space().height(12), ends(vec![close])].into()
}

fn moving<'a>(s: &'a Subject, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let what = column![
        row![
            plain(kind(s, c.catalog), 12.0).color(p.text_muted),
            space().width(Length::Fill),
            mono_label(format_bytes(Some(s.size), c.units), 12.5, p.text_primary)
        ],
        mono_label(s.path.clone(), 12.0, p.text_primary).wrapping(iced::widget::text::Wrapping::WordOrGlyph),
    ]
    .spacing(6);
    let what = container(what).padding([10.0, 12.0]).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.surface_subtle)),
        border: Border { color: p.border_subtle, width: 1.0, radius: 10.0.into() },
        ..container::Style::default()
    });
    let buttons = vec![
        ghost(t("diskMap.removeModal.cancel"), 12.5, true, Some(Msg::Close), p),
        danger(t("diskMap.removeModal.label"), 12.5, [9.0, 17.0], Some(Msg::Confirm), p),
    ];
    column![
        heading(t("diskMap.removeModal.heading"), 20.0, c),
        what,
        label(t("diskMap.removeModal.note"), 13.0, p.text_secondary),
        ends(buttons),
    ]
    .spacing(14)
    .into()
}

/// How many are on the list, and how big they are together.
pub fn ticked_total(list: &[Subject], c: &Ctx) -> String {
    let bytes = list.iter().map(|s| s.size).sum();
    let args = [
        ("count", prune_core::i18n::grouped_count(list.len() as u64)),
        ("size", FluentValue::from(format_bytes(Some(bytes), c.units))),
    ];
    c.catalog.t("diskMap.ticks.bar", &args)
}

fn ticked<'a>(list: &'a [Subject], why: &'a [Option<String>], c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let mut rows = column![].spacing(0);
    for (i, (s, why)) in list.iter().zip(why).enumerate() {
        if i > 0 {
            rows = rows.push(hairline(p.border_subtle));
        }
        let mut words = column![
            mono_label(s.path.clone(), 11.5, p.text_primary).wrapping(iced::widget::text::Wrapping::WordOrGlyph)
        ]
        .spacing(2);
        if let Some(why) = why {
            words = words.push(label(why.clone(), 12.0, p.danger_ink));
        }
        let untick = ghost(t("diskMap.ticks.untick"), 12.0, true, Some(Msg::Untick(s.path.clone())), p);
        let line = row![
            container(mono_label(format_bytes(Some(s.size), c.units), 12.0, p.text_primary))
                .width(80)
                .align_x(Alignment::End),
            words.width(Length::Fill),
            untick,
        ];
        rows = rows.push(line.spacing(12).padding([8.0, 0.0]).align_y(Alignment::Center));
    }
    let buttons = vec![
        ghost(t("diskMap.removeModal.cancel"), 12.5, true, Some(Msg::Close), p),
        danger(t("diskMap.removeModal.label"), 12.5, [9.0, 17.0], Some(Msg::Confirm), p),
    ];
    column![
        heading(t("diskMap.ticks.title"), 20.0, c),
        mono_label(ticked_total(list, c), 12.5, p.text_secondary),
        rows,
        label(t("diskMap.ticks.note"), 13.0, p.text_secondary),
        ends(buttons),
    ]
    .spacing(14)
    .into()
}

/// When, how and how much: the line under a saved scan's name.
pub fn about(m: &Meta, c: &Ctx) -> String {
    let source = match m.source {
        Source::Crawl => "diskMap.driveRootPrompt.crawlTitle",
        Source::Fast => "diskMap.driveRootPrompt.fastTitle",
    };
    let mut parts = vec![
        moment(i64::try_from(m.saved_at).ok()),
        c.catalog.t(source, &[]),
        format_bytes(Some(m.total_bytes), c.units),
    ];
    if m.truncated {
        parts.push(c.catalog.t("diskMapV3.saved.partial", &[]));
    }
    parts.join(" \u{b7} ")
}

pub fn error_words(s: &Saved, c: &Ctx) -> Option<String> {
    let why = s.error.as_deref()?;
    Some(c.catalog.t("diskMapV3.saved.failed", &[("a", FluentValue::from(why))]))
}

fn saved<'a>(s: &'a Saved, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let mut out = column![heading(t("diskMapV3.saved.title"), 20.0, c), space().height(16)];
    if let Some(why) = error_words(s, c) {
        out = out.push(label(why, 12.5, p.danger_ink)).push(space().height(12));
    }
    out = match &s.comparing {
        Some(Comparing::Working) => out.push(label(t("diskMapV3.compare.loading"), 12.5, p.text_muted)),
        Some(Comparing::Done(d)) => out.push(compared(d, c)),
        None => out.push(list(s, c)),
    };
    let close = ghost(t("diskMapV3.props.close"), 12.5, true, Some(Msg::Close), p);
    out.push(space().height(12)).push(ends(vec![close])).into()
}

fn list<'a>(s: &'a Saved, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let mut out = column![];
    if s.current.is_some() {
        let input = text_input("", &s.name).on_input(Msg::Name).on_submit(Msg::Save).padding([8.0, 11.0]).size(12.5);
        let input = input.font(geist(font::Weight::Normal)).style(move |_, status| {
            let focused = matches!(status, text_input::Status::Focused { .. });
            text_input::Style {
                background: Background::Color(p.surface_subtle),
                border: Border {
                    color: if focused { with_alpha(p.accent_primary, 0.5) } else { p.border_subtle },
                    width: 1.0,
                    radius: 8.0.into(),
                },
                icon: p.text_muted,
                placeholder: p.text_muted,
                value: p.text_primary,
                selection: p.accent_primary_soft,
            }
        });
        let field = column![plain(t("diskMapV3.saved.nameField"), 11.5).color(p.text_muted), input]
            .spacing(4)
            .width(Length::Fill);
        let word = t(if s.saving { "diskMapV3.saved.saving" } else { "diskMapV3.saved.save" });
        let line = row![field, primary(word, (!s.saving).then_some(Msg::Save), p)].spacing(8);
        out = out.push(line.align_y(Alignment::End));
    } else {
        out = out.push(label(t("diskMapV3.saved.nothingToSave"), 12.5, p.text_secondary));
    }
    out = out.push(space().height(16));
    let scans = s.scans.as_deref().unwrap_or_default();
    if s.scans.is_some() && scans.is_empty() {
        out = out.push(label(t("diskMapV3.saved.empty"), 12.5, p.text_muted));
    }
    for (i, m) in scans.iter().enumerate() {
        if i > 0 {
            out = out.push(hairline(p.border_subtle));
        }
        out = out.push(scan_row(s, m, c));
    }
    if scans.len() > 1 {
        let ready = s.picked.len() == PICKED;
        let mut line =
            row![ghost(t("diskMapV3.saved.compare"), 12.5, true, ready.then_some(Msg::Compare), p)].spacing(12);
        if !ready {
            line = line.push(label(t("diskMapV3.saved.pickTwo"), 12.0, p.text_muted));
        }
        out = out.push(space().height(12)).push(line.align_y(Alignment::Center));
    }
    out.into()
}

pub fn delete_words(m: &Meta, catalog: &Catalog) -> String {
    catalog.t("diskMapV3.saved.deleteConfirm", &[("a", FluentValue::from(m.label.as_str()))])
}

fn scan_row<'a>(s: &'a Saved, m: &'a Meta, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let badge = m.auto.then(|| t("diskMapQolV3.auto.badge"));
    let pick = checkbox(s.picked.contains(&m.id), true, Msg::Pick(m.id.clone()), p);
    if s.asking.as_ref() == Some(&m.id) {
        // The question takes the row's place: a name can be long.
        let buttons = row![
            ghost(t("diskMap.removeModal.cancel"), 12.0, true, Some(Msg::KeepIt), p),
            danger(t("diskMapV3.saved.delete"), 12.0, [9.0, 14.0], Some(Msg::Delete(m.id.clone())), p),
        ]
        .spacing(8);
        let words = label(delete_words(m, c.catalog), 12.5, p.text_primary).width(Length::Fill);
        return row![pick, words, buttons].spacing(10).padding([10.0, 0.0]).align_y(Alignment::Center).into();
    }
    let free = !s.opening;
    let (open, delete) = (t("diskMapV3.saved.load"), t("diskMapV3.saved.delete"));
    let buttons = measure::width(&open, 12.0, false) + measure::width(&delete, 12.0, false) + 2.0 * 34.0 + 8.0;
    let tag = badge.as_ref().map_or(0.0, |w| measure::width(w, 11.0, true) + 20.0);
    let room = WIDE - 2.0 * PAD - 24.0 - buttons - 3.0 * 10.0;
    let mut name = row![plain(measure::fit(&m.label, room - tag, 13.0, false), 13.0).color(p.text_primary)]
        .spacing(8)
        .align_y(Alignment::Center);
    if let Some(word) = badge {
        name = name.push(chip_box(word, Color::TRANSPARENT, p.text_secondary, p.control_border));
    }
    let words = column![name, mono_label(measure::fit(&about(m, c), room, 11.5, true), 11.5, p.text_muted)].spacing(2);
    row![
        pick,
        container(words).width(Length::Fill).clip(true),
        ghost(open, 12.0, true, free.then(|| Msg::Open(m.id.clone())), p),
        ghost(delete, 12.0, true, free.then(|| Msg::AskDelete(m.id.clone())), p),
    ]
    .spacing(10)
    .padding([10.0, 0.0])
    .align_y(Alignment::Center)
    .into()
}

/// The four groups of a comparison, each with its changes.
pub fn groups(d: &Comparison) -> [(&'static str, &[Change]); 4] {
    [
        ("diskMapV3.compare.grew", &d.grew),
        ("diskMapV3.compare.shrank", &d.shrank),
        ("diskMapV3.compare.added", &d.added),
        ("diskMapV3.compare.removed", &d.removed),
    ]
}

pub fn compared_title(d: &Compared, catalog: &Catalog) -> String {
    let args = [("a", FluentValue::from(d.older.label.as_str())), ("b", FluentValue::from(d.newer.label.as_str()))];
    catalog.t("diskMapV3.compare.title", &args)
}

pub fn compared_total(d: &Compared, c: &Ctx) -> String {
    let total = signed(d.comparison.delta(), c.units);
    c.catalog.t("diskMapV3.compare.total", &[("a", FluentValue::from(total))])
}

fn compared<'a>(d: &'a Compared, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let mut out = column![
        ghost(t("diskMapV3.compare.back"), 12.0, true, Some(Msg::Back), p),
        space().height(12),
        label(compared_title(d, c.catalog), 13.0, p.text_primary),
        space().height(2),
        mono_label(compared_total(d, c), 12.5, p.text_secondary),
        space().height(16),
    ];
    for (key, changes) in groups(&d.comparison) {
        out = out.push(mono_label(t(key), 11.0, p.text_muted)).push(space().height(6));
        if changes.is_empty() {
            out = out.push(label(t("diskMapV3.compare.none"), 12.0, p.text_muted));
        }
        for (i, change) in changes.iter().enumerate() {
            if i > 0 {
                out = out.push(hairline(p.border_subtle));
            }
            let path = measure::fit(&change.path, WIDE - 2.0 * PAD - 92.0 - 12.0 - 10.0, 11.5, true);
            let line = row![
                container(mono_label(signed(change.delta(), c.units), 12.0, p.text_primary))
                    .width(92)
                    .align_x(Alignment::End),
                mono_label(path, 11.5, p.text_secondary),
            ];
            out = out.push(line.spacing(12).padding([4.0, 0.0]).align_y(Alignment::Center));
        }
        out = out.push(space().height(16));
    }
    out.into()
}
