//! Shred files and folders (3.x `ShredDialog.jsx`): choose, confirm, shred,
//! report.
//!
//! Nothing here can be undone, so nothing is ticked for the person, nothing is
//! remembered, and the red button only follows a count of exactly what is in the
//! list. The list is therefore locked while it is being counted: in 3.x a file
//! dropped in that moment was shredded without having been counted.
use iced::widget::{Column, column, container, row, text_editor};
use iced::{Alignment, Background, Border, Element, Length, Padding, font};
use prune_core::clean::guards::normalize_passes;
use prune_core::clean::shred_tool::{Listed, ShredPreview, ShredReport};
use prune_core::i18n::{FluentValue, grouped};
use prune_core::programs::view::format_bytes;
use prune_core::removal::shred::ShredProgress;
use prune_core::settings::Settings;

use super::parts;
use crate::applications::widgets::{LINE, fit, ghost, mono_label};
use crate::screen::{geist, mono};
use crate::uninstall::view::{Ctx, danger, label, primary};

const WIDTH: f32 = 560.0;
/// The room for one line inside the sheet's padding.
const INNER: f32 = WIDTH - 48.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    ChooseFiles,
    ChooseFolders,
    /// The chooser closed: what was picked, nothing if cancelled.
    Picked(u64, Result<Vec<String>, String>),
    Typed(text_editor::Action),
    /// All of it at once, from a screen reader.
    Write(String),
    AddTyped,
    Drag(bool),
    Dropped(String),
    Remove(String),
    Passes(u32),
    Continue,
    Previewed(u64, Result<ShredPreview, String>),
    Back,
    Shred,
    Progress(u64, ShredProgress),
    Finished(u64, Result<Box<ShredReport>, String>),
    Stop,
    /// File Explorer's "Shred with Prune".
    Requested(Vec<String>),
    Close,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Pick { generation: u64, folders: bool },
    Preview { generation: u64, paths: Vec<String> },
    Start { generation: u64, paths: Vec<String>, passes: u32 },
    Stop,
    Close,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stage {
    Choose,
    Checking,
    Confirm(ShredPreview),
    Running,
    Done(Result<Box<ShredReport>, String>),
}

#[derive(Debug, Clone)]
pub struct Shred {
    pub generation: u64,
    pub stage: Stage,
    pub paths: Vec<String>,
    typed: text_editor::Content,
    pub passes: u32,
    pub progress: ShredProgress,
    pub error: Option<String>,
    pub dragging: bool,
    pub picking: bool,
    pub stopping: bool,
    /// Asked for by Explorer while a count or a shred was running.
    waiting: Option<Vec<String>>,
    pub from_explorer: bool,
}

/// Windows' "Copy as path" puts a path in quotes; the same file typed either
/// way is one entry.
pub fn clean_line(line: &str) -> &str {
    let line = line.trim();
    line.strip_prefix('"').and_then(|l| l.strip_suffix('"')).unwrap_or(line).trim()
}

impl Shred {
    pub fn new(settings: &Settings, generation: u64) -> Shred {
        Shred {
            generation,
            stage: Stage::Choose,
            paths: Vec::new(),
            typed: text_editor::Content::new(),
            // The setting is where it starts; a choice made here wins.
            passes: normalize_passes(settings.rest.get("overwritePasses")),
            progress: ShredProgress::default(),
            error: None,
            dragging: false,
            picking: false,
            stopping: false,
            waiting: None,
            from_explorer: false,
        }
    }

    /// Destroying files, or with Windows' chooser open.
    /// What is in the box and not on the list yet.
    pub fn typed(&self) -> String {
        self.typed.text()
    }

    pub fn busy(&self) -> bool {
        self.stage == Stage::Running || self.picking
    }

    /// Whether a file held over the window would be added.
    pub fn takes_drops(&self) -> bool {
        self.stage == Stage::Choose
    }

    fn add<'s>(&mut self, incoming: impl IntoIterator<Item = &'s str>) {
        for path in incoming.into_iter().map(clean_line) {
            let known = self.paths.iter().any(|p| p.to_lowercase() == path.to_lowercase());
            if !path.is_empty() && !known {
                self.paths.push(path.to_owned());
            }
        }
    }

    /// Puts what Explorer asked for in the list, once nothing is under way. What
    /// was read in the confirmation is no longer the list, so it is read again.
    fn take_request(&mut self) {
        if matches!(self.stage, Stage::Checking | Stage::Running) {
            return;
        }
        let Some(paths) = self.waiting.take() else { return };
        // A finished shred's list is about files that are gone.
        if matches!(self.stage, Stage::Done(_)) {
            self.paths.clear();
        }
        self.add(paths.iter().map(String::as_str));
        self.error = None;
        self.from_explorer = true;
        self.stage = Stage::Choose;
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        let choosing = self.stage == Stage::Choose;
        let generation = self.generation;
        let out = match msg {
            Msg::ChooseFiles | Msg::ChooseFolders if choosing && !self.picking => {
                self.picking = true;
                self.error = None;
                vec![Effect::Pick { generation, folders: msg == Msg::ChooseFolders }]
            }
            Msg::Picked(g, answer) if g == generation && self.picking => {
                self.picking = false;
                match answer {
                    Ok(paths) => self.add(paths.iter().map(String::as_str)),
                    Err(why) => self.error = Some(why),
                }
                vec![]
            }
            Msg::Typed(action) if choosing => {
                self.typed.perform(action);
                vec![]
            }
            Msg::Write(text) if choosing => {
                self.typed = text_editor::Content::with_text(&text);
                vec![]
            }
            Msg::AddTyped if choosing => {
                let typed = self.typed.text();
                self.add(typed.lines());
                self.typed = text_editor::Content::new();
                vec![]
            }
            Msg::Drag(over) => {
                self.dragging = over && choosing;
                vec![]
            }
            Msg::Dropped(path) => {
                self.dragging = false;
                if choosing {
                    self.add([path.as_str()]);
                }
                vec![]
            }
            Msg::Remove(path) if choosing => {
                self.paths.retain(|p| *p != path);
                vec![]
            }
            Msg::Passes(n) if choosing => {
                self.passes = n;
                vec![]
            }
            Msg::Continue if choosing && !self.picking && !self.paths.is_empty() => {
                self.error = None;
                self.stage = Stage::Checking;
                vec![Effect::Preview { generation, paths: self.paths.clone() }]
            }
            Msg::Previewed(g, answer) if g == generation && self.stage == Stage::Checking => {
                match answer {
                    Ok(preview) => self.stage = Stage::Confirm(preview),
                    Err(why) => {
                        self.error = Some(why);
                        self.stage = Stage::Choose;
                    }
                }
                vec![]
            }
            Msg::Back if matches!(self.stage, Stage::Confirm(_)) => {
                self.stage = Stage::Choose;
                vec![]
            }
            Msg::Shred => match &self.stage {
                Stage::Confirm(preview) if preview.files > 0 => {
                    self.stage = Stage::Running;
                    self.stopping = false;
                    self.progress = ShredProgress::default();
                    vec![Effect::Start { generation, paths: self.paths.clone(), passes: self.passes }]
                }
                _ => vec![],
            },
            Msg::Progress(g, progress) if g == generation && self.stage == Stage::Running => {
                self.progress = progress;
                vec![]
            }
            Msg::Finished(g, answer) if g == generation && self.stage == Stage::Running => {
                self.stage = Stage::Done(answer);
                vec![]
            }
            Msg::Stop if self.stage == Stage::Running && !self.stopping => {
                self.stopping = true;
                vec![Effect::Stop]
            }
            Msg::Requested(paths) => {
                let paths: Vec<String> =
                    paths.iter().map(|p| clean_line(p).to_owned()).filter(|p| !p.is_empty()).collect();
                if !paths.is_empty() {
                    self.waiting = Some(paths);
                }
                vec![]
            }
            Msg::Close if !self.busy() => vec![Effect::Close],
            _ => vec![],
        };
        self.take_request();
        out
    }
}

pub fn view<'a>(s: &'a Shred, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let mut body = column![parts::title(c.catalog.t("deepCleanV3.shred.title", &[]), p)].spacing(12);
    body = match &s.stage {
        Stage::Choose | Stage::Checking => body.extend(choosing(s, &c)),
        Stage::Confirm(preview) => body.extend(confirming(preview, &c)),
        Stage::Running => body.extend(running(s, &c)),
        Stage::Done(end) => body.extend(done(end, &c)),
    };
    parts::sheet(parts::scroll(container(body).padding(24), p), WIDTH, 720.0, c.glass)
}

/// "Files to shred: 1,234 (5 MB)" and its like.
pub(super) fn sum(c: &Ctx, key: &str, files: u64, bytes: u64) -> String {
    let size = format_bytes(Some(bytes), c.units);
    c.catalog.t(key, &[("a", FluentValue::from(grouped(files))), ("b", FluentValue::from(size))])
}

fn choosing<'a>(s: &'a Shred, c: &Ctx<'a>) -> Vec<Element<'a, Msg>> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let free = s.stage == Stage::Choose && !s.picking;
    let mut out = vec![label(t("deepCleanV3.shred.intro"), 13.0, p.text_secondary).into()];
    if s.from_explorer {
        out.push(label(t("explorerV3.shred.fromExplorer"), 12.5, p.text_secondary).into());
    }
    let choose = row![
        ghost(t("deepCleanV3.shred.chooseFiles"), 12.5, true, free.then_some(Msg::ChooseFiles), p),
        ghost(t("deepCleanV3.shred.chooseFolders"), 12.5, true, free.then_some(Msg::ChooseFolders), p),
        label(t("deepCleanV3.shred.dropHint"), 12.0, p.text_muted),
    ]
    .spacing(8)
    .align_y(Alignment::Center)
    .wrap()
    .vertical_spacing(8);
    let typed = text_editor(&s.typed)
        .placeholder(r"D:\Old\secrets.docx")
        .on_action(Msg::Typed)
        .font(mono(font::Weight::Normal))
        .size(12.5)
        .line_height(LINE)
        .padding([8.0, 12.0])
        .min_height(55.0)
        .max_height(130.0)
        .style(move |_, status| {
            let focused = matches!(status, text_editor::Status::Focused { .. });
            text_editor::Style {
                background: Background::Color(p.surface_hover),
                border: Border {
                    color: if focused { p.accent_primary } else { p.border_subtle },
                    width: 1.0,
                    radius: 8.0.into(),
                },
                placeholder: p.text_muted,
                value: p.text_primary,
                selection: p.accent_primary_soft,
            }
        });
    let add = (free && !s.typed.text().trim().is_empty()).then_some(Msg::AddTyped);
    let add = container(ghost(t("deepCleanV3.shred.add"), 12.5, true, add, p)).align_right(Length::Fill);
    let over = s.dragging;
    let words = label(t("deepCleanV3.shred.typeLabel"), 12.0, p.text_muted);
    out.push(
        container(column![choose, column![words, typed].spacing(4), add].spacing(10))
            .padding(17)
            .width(Length::Fill)
            .style(move |_| container::Style {
                background: over.then_some(Background::Color(p.accent_primary_soft)),
                border: Border {
                    color: if over { p.accent_primary } else { p.border_hover },
                    width: 1.0,
                    radius: 12.0.into(),
                },
                ..container::Style::default()
            })
            .into(),
    );
    out.push(if s.paths.is_empty() {
        label(t("deepCleanV3.shred.empty"), 12.5, p.text_muted).into()
    } else {
        chosen(s, c)
    });
    let passes = parts::passes(s.passes, t, |n| free.then_some(Msg::Passes(n)), p);
    out.push(iced::widget::Row::with_children(passes).spacing(20).wrap().vertical_spacing(4).into());
    out.push(label(t("deepCleanV3.shred.ssdNote"), 12.5, p.warning).into());
    out.extend(s.error.as_deref().map(|why| failed(why, c)));
    let go = (free && !s.paths.is_empty()).then_some(Msg::Continue);
    out.push(parts::ends(vec![
        ghost(t("deepClean.confirm.cancel"), 12.5, true, (!s.busy()).then_some(Msg::Close), p),
        primary(t("deepCleanV3.shred.continue"), go, p),
    ]));
    out
}

/// The list: whole paths, wrapped and never cut.
fn chosen<'a>(s: &'a Shred, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let mut lines = column![];
    for (i, path) in s.paths.iter().enumerate() {
        if i > 0 {
            lines = lines.push(parts::hairline(p.border_subtle));
        }
        let remove = (s.stage == Stage::Choose).then(|| Msg::Remove(path.clone()));
        lines = lines.push(
            row![whole(path, p.text_primary).width(Length::Fill), parts::cross(remove, p)]
                .spacing(8)
                .align_y(Alignment::Center)
                .padding([6.0, 12.0]),
        );
    }
    container(parts::scroll(lines, p))
        .padding(1)
        .max_height(160)
        .clip(true)
        .style(move |_| container::Style {
            border: Border { color: p.border_subtle, width: 1.0, radius: 8.0.into() },
            ..container::Style::default()
        })
        .into()
}

fn whole<'a>(path: &'a str, ink: iced::Color) -> iced::widget::Text<'a> {
    mono_label(path, 12.0, ink).wrapping(iced::widget::text::Wrapping::Glyph)
}

fn failed<'a>(why: &str, c: &Ctx<'a>) -> Element<'a, Msg> {
    label(error_words(why, c), 12.5, c.palette.danger).into()
}

pub(super) fn error_words(why: &str, c: &Ctx) -> String {
    c.catalog.t("deepCleanV3.shred.error", &[("a", FluentValue::from(why))])
}

pub(super) fn result_words(r: &ShredReport, c: &Ctx) -> String {
    let key = if r.stopped { "deepCleanV3.shred.resultStopped" } else { "deepCleanV3.shred.resultDone" };
    sum(c, key, r.files, r.bytes)
}

fn confirming<'a>(preview: &'a ShredPreview, c: &Ctx<'a>) -> Vec<Element<'a, Msg>> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let ask = label(t("deepCleanV3.shred.confirmTitle"), 13.5, p.text_primary).font(geist(font::Weight::Medium));
    let body = sum(c, "deepCleanV3.shred.confirmBody", preview.files, preview.bytes);
    let mut out = vec![ask.into(), label(body, 13.0, p.text_secondary).into()];
    if preview.truncated {
        out.push(label(t("deepCleanV3.shred.truncated"), 12.5, p.warning).into());
    }
    out.push(label(t("deepCleanV3.shred.ssdNote"), 12.5, p.warning).into());
    out.extend(problems("deepCleanV3.shred.refusedHeading", &preview.refused, c));
    out.push(parts::ends(vec![
        ghost(t("deepClean.confirm.cancel"), 12.5, true, Some(Msg::Back), p),
        danger(t("deepCleanV3.shred.confirmButton"), 12.5, [9.0, 17.0], (preview.files > 0).then_some(Msg::Shred), p),
    ]));
    out
}

fn running<'a>(s: &'a Shred, c: &Ctx<'a>) -> Vec<Element<'a, Msg>> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let so_far = sum(c, "deepCleanV3.shred.progress", s.progress.files, s.progress.bytes);
    // The line is always there, so the sheet does not jump when the first name comes.
    let path = fit(&s.progress.path, INNER, 11.5, true);
    let lines = column![
        label(t("deepCleanV3.shred.running"), 13.0, p.text_primary),
        label(so_far, 12.5, p.text_primary).font(mono(font::Weight::Normal)),
        mono_label(path, 11.5, p.text_muted),
    ]
    .spacing(4);
    vec![lines.into(), parts::ends(vec![parts::stop(t("deepClean.stop"), (!s.stopping).then_some(Msg::Stop), p)])]
}

fn done<'a>(end: &'a Result<Box<ShredReport>, String>, c: &Ctx<'a>) -> Vec<Element<'a, Msg>> {
    let p = c.palette;
    let mut out = match end {
        Err(why) => vec![failed(why, c)],
        Ok(r) => {
            let mut out = vec![label(result_words(r, c), 13.0, p.text_primary).into()];
            out.extend(problems("deepCleanV3.shred.failedHeading", &r.failed, c));
            out.extend(problems("deepCleanV3.shred.refusedHeading", &r.held, c));
            out
        }
    };
    out.push(parts::ends(vec![primary(c.catalog.t("deepCleanV3.shred.done", &[]), Some(Msg::Close), p)]));
    out
}

/// A heading and its paths, each with why it is there. Nothing for none.
fn problems<'a>(heading: &str, list: &'a Listed, c: &Ctx<'a>) -> Option<Element<'a, Msg>> {
    if list.count == 0 {
        return None;
    }
    let p = c.palette;
    let heading = c.catalog.t(heading, &[("a", FluentValue::from(grouped(list.count as u64)))]);
    let lines = list
        .items
        .iter()
        .map(|held| column![whole(&held.path, p.text_primary), label(held.reason.as_str(), 12.0, p.text_muted)].into());
    let lines = container(Column::with_children(lines).spacing(6)).padding(Padding { right: 4.0, ..Padding::ZERO });
    let heading = label(heading, 12.5, p.text_primary).font(geist(font::Weight::Medium));
    Some(column![heading, container(parts::scroll(lines, p)).max_height(144)].spacing(6).into())
}
