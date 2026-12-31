//! The Deep Clean tree (3.x `DeepCleanTree.jsx`): one line per rule under a
//! heading per program, the size and what the rule does on that same line. A
//! rule is only its name until it has been measured.
//!
//! iced has no negative margins, so where 3.x makes a small box's target bigger
//! without making its row taller, here the target is part of the row's own
//! padding: the drawn boxes and the row heights are 3.x's.
use crate::density;
use std::collections::HashMap;

use iced::widget::text::Wrapping;
use iced::widget::{
    button, column, container, image, mouse_area, responsive, row, scrollable, space, svg, text, text_input,
};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, font};

use prune_core::i18n::{Catalog, FluentValue, count, grouped};
use prune_core::programs::view::{TILE_INK, format_bytes, tile_color, tile_letter};
use prune_core::settings::{Settings, SizeUnits};

use super::motion::{arrive, wash};
use super::sections::Sections;
use super::state::{DeepClean, Env, Msg, Row, Shown, Tick};
use super::words::{category_name, rule_description, rule_name};
use crate::applications::view::scrollbar_style;
use crate::applications::widgets::{IconHandle, LINE, TICK, icon, label, mono_label, mono_plain, plain, with_alpha};
use crate::measure;
use crate::screen::geist;
use crate::soft::{Face, Look, SoftButton};
use crate::theme::Palette;

pub const FILTER_ID: &str = "deep-clean-filter";
pub const TREE_ID: &str = "deep-clean-tree";
/// A category heading, its two hairlines included.
pub const HEADING: f32 = 30.0;
/// A rule on one line.
pub const RULE: f32 = 24.0;
const GAP: f32 = 10.0;
/// Where a rule's name starts: past the heading's chevron and icon.
const INDENT: f32 = 38.0;
const SCROLLBAR: f32 = 10.0;
/// The box of a rule sits this far inside its 24 px target, and a heading's
/// this far inside its 28 px one.
const RULE_INSET: f32 = 5.0;
const HEADING_INSET: f32 = 6.0;
/// Under this, a name shares no line with its size, and a description is left out.
const NAME_MIN: f32 = 72.0;
const DESCRIPTION_MIN: f32 = 90.0;
/// 3.x's `leading-snug`.
const SNUG: f32 = 1.375;
const FILES_HEIGHT: f32 = 224.0;

const DASH: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="3.5" stroke-linecap="round"><line x1="5" y1="12" x2="19" y2="12"/></svg>"##;
const CLOSED: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><polyline points="9 18 15 12 9 6"/></svg>"##;
const OPEN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><polyline points="6 9 12 15 18 9"/></svg>"##;
const LOCK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><rect x="4" y="11" width="16" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/></svg>"##;

/// What the tree reads besides the screen's own state.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub catalog: &'a Catalog,
    pub palette: &'static Palette,
    pub settings: &'a Settings,
    pub units: SizeUnits,
    /// Prune runs as administrator, so a refused folder is Windows' own.
    pub elevated: bool,
    /// Category → its program's icon.
    pub icons: &'a HashMap<String, IconHandle>,
}

impl Ctx<'_> {
    pub(super) fn t(&self, key: &str) -> String {
        self.catalog.t(key, &[])
    }
    pub(super) fn size(&self, bytes: u64) -> String {
        format_bytes(Some(bytes), self.units)
    }
}

/// What stands where a rule's size goes.
#[derive(Debug, Clone, PartialEq)]
pub enum Figure {
    /// Not measured, which is not "empty".
    Unknown,
    /// Cleaned in a way that leaves no number until the next scan.
    Rescan(String),
    /// Windows refused the folder.
    Refused(String),
    NotInstalled(String),
    Size {
        text: String,
        empty: bool,
    },
}

impl Figure {
    pub fn words(&self) -> &str {
        match self {
            Figure::Unknown => "\u{2014}",
            Figure::Rescan(w) | Figure::Refused(w) | Figure::NotInstalled(w) | Figure::Size { text: w, .. } => w,
        }
    }
    fn width(&self) -> f32 {
        // The padlock: 10 px and a 4 px gap.
        let lock = if matches!(self, Figure::Refused(_)) { 14.0 } else { 0.0 };
        (measure::width(self.words(), 11.0, true) + lock).ceil()
    }
}

/// The three answers 3.x once drew as one "0 B": not here, empty, and not
/// allowed to look.
pub fn figure(row: &Row, c: &Ctx) -> Figure {
    let Some(m) = &row.measured else { return Figure::Unknown };
    if m.rescan_needed {
        return Figure::Rescan(c.t("deepCleanV3.cache.cleanedRescan"));
    }
    let Some(bytes) = m.size_bytes else { return Figure::Unknown };
    if !m.accessible {
        let key = if c.elevated { "deepCleanV3.protected.item" } else { "deepClean.tree.needsAdmin" };
        return Figure::Refused(c.t(key));
    }
    if !m.present {
        return Figure::NotInstalled(c.t("deepClean.tree.notInstalled"));
    }
    let size = c.size(bytes);
    let text = if m.incomplete.is_some() {
        // The search stopped short: a floor, not a total.
        c.catalog.t("deepClean.tree.atLeast", &[("size", FluentValue::from(size))])
    } else {
        size
    };
    Figure::Size { text, empty: bytes == 0 }
}

/// What a rule's file list can show.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Files {
    None,
    Listed,
    /// The numbers are an earlier launch's and lists are not kept: scan again.
    AfterRescan,
}

pub fn files_of(row: &Row) -> Files {
    let Some(size) = row.size() else { return Files::None };
    if row.files.as_ref().is_some_and(|f| !f.is_empty()) {
        Files::Listed
    } else if row.from_cache && size > 0 && row.measured.as_ref().is_some_and(|m| m.files_listed) {
        Files::AfterRescan
    } else {
        Files::None
    }
}

/// The words beside a rule's name. None is a warning colour: every one of
/// these rules still goes to Quarantine first.
pub fn tags(row: &Row, c: &Ctx) -> Vec<String> {
    let mut out = Vec::new();
    if row.rule.risky {
        out.push(c.t("deepClean.tree.losesData"));
    }
    if row.rule.imported {
        out.push(c.t("deepCleanV3.imported.badge"));
    }
    if row.rule.confirm_every_time {
        out.push(c.t("deepClean.tree.longRunning"));
    }
    out
}

/// "12 of 129 selected · 3.4 GB".
pub fn summary(s: &DeepClean, c: &Ctx) -> String {
    let total = s.total();
    let picked = c
        .catalog
        .t("deepClean.tree.selectedOfTotal", &[("n", count(s.selected.len())), ("total", count(s.rows().count()))]);
    if total.measured > 0 { format!("{picked} \u{b7} {}", c.size(total.bytes)) } else { picked }
}

/// How a rule's line is shared out, in px, for a tree `width` wide.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Share {
    pub name: f32,
    /// `None`: no room to say what the rule does.
    pub description: Option<f32>,
    /// The size goes under the name instead of beside it.
    pub stacked: bool,
}

pub fn share(width: f32, name: f32, tags: f32, figure: f32, expander: bool) -> Share {
    // Left of the name; the target, its gap and what is right of it.
    let ends = INDENT + (GAP - RULE_INSET) + RULE + (12.0 - RULE_INSET);
    let expander = if expander { RULE + GAP } else { 0.0 };
    let beside = width - ends - tags - expander - figure - GAP;
    if beside < NAME_MIN {
        return Share { name: (beside + figure + GAP).max(24.0), description: None, stacked: true };
    }
    let name = name.min(beside);
    let left = beside - name - GAP;
    Share { name, description: (left >= DESCRIPTION_MIN).then_some(left), stacked: false }
}

fn ink_box<'a>(
    content: impl Into<Element<'a, Msg>>,
    fill: Color,
    edge: Color,
    radius: f32,
) -> container::Container<'a, Msg> {
    container(content).style(move |_| container::Style {
        background: Some(Background::Color(fill)),
        border: Border { color: edge, width: 1.0, radius: radius.into() },
        ..container::Style::default()
    })
}

fn hairline<'a>(color: Color) -> Element<'a, Msg> {
    container(space().height(1))
        .width(Length::Fill)
        .style(move |_| container::Style { background: Some(Background::Color(color)), ..container::Style::default() })
        .into()
}

/// A tick box: `size` px drawn in a `hit` px target. A dash is "some of them",
/// the one shape that is neither of the other two.
pub(super) fn tick_box<'a, M: Clone + 'a>(
    tick: Tick,
    size: f32,
    hit: f32,
    on: Option<M>,
    p: &'static Palette,
) -> Element<'a, M> {
    let mark: Element<'a, M> = match tick {
        Tick::None => space().into(),
        Tick::Some => icon(DASH, size - 6.0, p.accent_ink),
        Tick::All => icon(TICK, size - 6.0, p.accent_ink),
    };
    let boxed = button(container(mark).center_x(size).center_y(size))
        .padding(0)
        .width(size)
        .height(size)
        .on_press_maybe(on.clone())
        .style(move |_, status| {
            let hot = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let (fill, edge) = match (tick, hot) {
                (Tick::None, true) => (p.surface_subtle, p.control_border_hover),
                (Tick::None, false) => (p.surface_subtle, p.control_border),
                _ => (p.accent_primary, p.accent_primary),
            };
            button::Style {
                background: Some(Background::Color(fill)),
                border: Border { color: edge, width: 1.0, radius: 4.0.into() },
                ..button::Style::default()
            }
        });
    let target = container(boxed).center_x(hit).center_y(hit);
    match on {
        Some(msg) => mouse_area(target).on_press(msg).into(),
        None => target.into(),
    }
}

/// The category's icon at 18 px, or its lettered tile.
fn category_icon<'a>(category: &str, found: Option<&IconHandle>) -> Element<'a, Msg> {
    match found {
        Some(IconHandle::Raster(h)) => image(h.clone()).width(18).height(18).into(),
        Some(IconHandle::Svg(h)) => svg(h.clone()).width(18).height(18).into(),
        None => {
            let [r, g, b] = tile_color(category);
            let [ir, ig, ib] = TILE_INK;
            let letter = text(tile_letter(category, "").to_string())
                .size(11)
                .line_height(1.0)
                .color(Color::from_rgb8(ir, ig, ib))
                .font(geist(font::Weight::Bold));
            container(letter)
                .center_x(18)
                .center_y(18)
                .style(move |_| container::Style {
                    background: Some(Background::Color(Color::from_rgb8(r, g, b))),
                    border: Border { radius: 4.0.into(), ..Border::default() },
                    ..container::Style::default()
                })
                .into()
        }
    }
}

/// A button with nothing drawn but a tint under the pointer.
fn quiet<'a>(content: impl Into<Element<'a, Msg>>, msg: Msg, p: &'static Palette) -> button::Button<'a, Msg> {
    button(content).padding(0).on_press(msg).style(move |_, status| button::Style {
        background: matches!(status, button::Status::Hovered | button::Status::Pressed)
            .then_some(Background::Color(p.surface_hover)),
        border: Border { radius: 4.0.into(), ..Border::default() },
        text_color: p.text_secondary,
        ..button::Style::default()
    })
}

pub fn view<'a>(s: &'a DeepClean, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let panel = responsive(move |size| {
        // Inside the panel's border, beside its scrollbar.
        let width = (size.width - SCROLLBAR).max(0.0);
        let mut col = column![];
        if !s.cleaning {
            col = col.push(filter_row(s, &c, size.width)).push(picks(s, &c)).push(hairline(p.border_subtle));
        }
        col.push(list(s, &c, width)).into()
    });
    container(panel)
        .padding(1)
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.glass_bg)),
            border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .into()
}

fn filter_row<'a>(s: &'a DeepClean, c: &Ctx<'a>, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let input = text_input(&c.t("deepClean.tree.filterPlaceholder"), &s.query)
        .on_input(Msg::Filter)
        .id(FILTER_ID)
        .padding([7.0, 13.0])
        .size(12.5)
        .line_height(LINE)
        .font(geist(font::Weight::Normal))
        .style(move |_, status| {
            let focused = matches!(status, text_input::Status::Focused { .. });
            text_input::Style {
                background: Background::Color(p.surface_hover),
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
    // At least 160 px stays for the box; a long language's summary is cut.
    let words = measure::fit(&summary(s, c), width - 24.0 - 12.0 - 160.0, 11.5, true);
    row![container(input).width(Length::Fill), mono_label(words, 11.5, p.text_secondary)]
        .spacing(12)
        .padding([8.0, 12.0])
        .align_y(Alignment::Center)
        .into()
}

/// Whether each of the three choices can be pressed now.
pub fn choices(s: &DeepClean, c: &Ctx) -> [(String, Option<Msg>); 3] {
    let idle = !s.cleaning;
    [
        (c.t("guide.recommended"), idle.then_some(Msg::SelectRecommended)),
        (c.t("deepClean.footer.selectEverything"), idle.then_some(Msg::SelectEverything)),
        (c.t("applications.clearSelection"), (idle && !s.selected.is_empty()).then_some(Msg::ClearSelection)),
    ]
}

/// What to tick, in one press. Right above the boxes it ticks: as words in the
/// bar at the foot of the window, nobody saw them.
fn picks<'a>(s: &'a DeepClean, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let [(recommended, take), (everything, all), (clear, none)] = choices(s, c);
    let quiet = |fill: Color, border: Color| Face { fill, border, ink: p.text_primary };
    let other = Look {
        rest: quiet(p.surface_subtle, p.control_border),
        hover: quiet(p.surface_hover, p.control_border_hover),
        press: quiet(p.surface_strong, p.control_border_hover),
        selected: None,
        border_width: 1.0,
        radius: 8.0,
    };
    // The colours of the mark its rows carry.
    let ours = |fill: Color| Face { fill, border: p.accent_primary, ink: p.accent_primary };
    let strong = with_alpha(p.accent_primary, (p.accent_primary_soft.a * 1.8).min(1.0));
    let first = Look { rest: ours(p.accent_primary_soft), hover: ours(strong), press: ours(strong), ..other };
    let off = |look: Look| {
        let dim = |f: Face| Face {
            fill: Color::TRANSPARENT,
            border: f.border.scale_alpha(0.45),
            ink: f.ink.scale_alpha(0.45),
        };
        Look { rest: dim(look.rest), ..look }
    };
    let one = |word: String, look: Look, says: Option<Msg>| {
        let look = if says.is_some() { look } else { off(look) };
        let word = container(plain(word, 12.5).font(geist(font::Weight::Medium))).center_y(28);
        SoftButton::new(word, look).padding([1.0, 13.0]).on_press_maybe(says)
    };
    let buttons = row![one(recommended, first, take), one(everything, other, all), one(clear, other, none)].spacing(8);
    container(buttons.wrap().vertical_spacing(8)).padding(Padding { bottom: 10.0, ..[0.0, 12.0].into() }).into()
}

fn list<'a>(s: &'a DeepClean, c: &Ctx<'a>, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let env = Env { settings: c.settings, catalog: *c.catalog, now_ms: 0 };
    let shown = s.shown(&env);
    if shown.is_empty() && s.filtering() {
        let none = plain(c.t("deepClean.tree.filterNone"), 12.5).wrapping(Wrapping::Word).color(p.text_muted);
        return container(none.align_x(Alignment::Center)).padding([24.0, 16.0]).center_x(Length::Fill).into();
    }
    let sections = shown.into_iter().map(|group| section(s, c, group, width)).collect();
    scrollable(Sections::new(sections))
        .id(TREE_ID)
        .direction(scrollable::Direction::Vertical(
            scrollable::Scrollbar::new().width(SCROLLBAR).scroller_width(SCROLLBAR).spacing(0),
        ))
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |theme, status| scrollbar_style(theme, status, p))
        .into()
}

fn section<'a>(s: &'a DeepClean, c: &Ctx<'a>, group: Shown<'a>, width: f32) -> (Element<'a, Msg>, Element<'a, Msg>) {
    // A clean, or a filter with matches here, opens it without forgetting that
    // the person had folded it.
    let open = s.cleaning || s.filtering() || !s.folded.contains(group.category);
    let heading = heading(s, c, &group, open, width);
    let rows: Element<'a, Msg> =
        if open { column(group.rows.into_iter().map(|row| rule(s, c, row, width))).into() } else { space().into() };
    (heading, rows)
}

fn heading<'a>(s: &'a DeepClean, c: &Ctx<'a>, group: &Shown<'a>, open: bool, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let number = group.of.to_string();
    // Everything on the line but the name: ends, chevron, icon, number, target.
    let taken = 12.0 + 12.0 + 8.0 + 18.0 + 8.0 + 8.0 + measure::width(&number, 11.0, true).ceil() + 4.0 + 28.0 + 6.0;
    let name = measure::fit(&category_name(c.catalog, group.category), width - taken - 4.0, 12.5, false);
    let words = row![
        icon(if open { OPEN } else { CLOSED }, 12.0, p.text_muted),
        category_icon(group.category, c.icons.get(group.category)),
        label(name, 12.5, p.text_primary).font(geist(font::Weight::Medium)),
        mono_label(number, 11.0, p.text_muted),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let fold = button(container(words).center_y(HEADING - 2.0))
        .padding(Padding { left: 12.0, ..Padding::ZERO })
        .width(Length::Fill)
        .on_press(Msg::Fold(group.category.to_owned()))
        .style(|_, _| button::Style::default());
    let tick = (!s.cleaning).then(|| Msg::ToggleCategory(group.category.to_owned()));
    let boxed = tick_box(s.tick(&group.rows), 16.0, 28.0, tick, p);
    let line = row![fold, boxed]
        .spacing(GAP - HEADING_INSET)
        .padding(Padding { right: 12.0 - HEADING_INSET, ..Padding::ZERO });
    // Opaque: rows pass under it.
    container(column![hairline(p.border_subtle), line, hairline(p.border_subtle)])
        .width(Length::Fill)
        .height(HEADING)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.bg_panel)),
            ..container::Style::default()
        })
        .into()
}

fn figure_view<'a>(figure: &Figure, p: &'static Palette) -> Element<'a, Msg> {
    let words = mono_plain(figure.words().to_owned(), 11.0);
    match figure {
        // Nothing has arrived yet, so nothing moves.
        Figure::Unknown => words.color(p.text_muted).into(),
        Figure::Refused(_) => arrive(
            row![icon(LOCK, 10.0, p.text_secondary), words].spacing(4).align_y(Alignment::Center),
            p.text_secondary,
        ),
        Figure::Size { empty: false, .. } => arrive(words, p.text_secondary),
        Figure::Rescan(_) | Figure::NotInstalled(_) | Figure::Size { .. } => arrive(words, p.text_muted),
    }
}

fn rule<'a>(s: &'a DeepClean, c: &Ctx<'a>, item: &'a Row, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let id = &item.rule.id;
    let receipt = s.cleaning;
    let files = if receipt { Files::None } else { files_of(item) };
    let open = files != Files::None && s.open_files.contains(id);
    let figure = figure(item, c);
    let tags = tags(item, c);
    let tag_width = |w: &String| measure::width(w, 11.0, true).ceil() + 10.0;
    let recommended = item.recommended().then(|| c.t("guide.recommended"));
    let taken: f32 = tags.iter().chain(&recommended).map(|w| tag_width(w) + GAP).sum();
    let name = rule_name(c.catalog, &item.rule);
    let own = measure::width(&name, 12.0, false).ceil() + 1.0;
    let share = share(width, own, taken, figure.width(), files != Files::None);

    let ink = if item.present() { p.text_primary } else { p.text_muted };
    let name = container(label(name, 12.0, ink).wrapping(Wrapping::WordOrGlyph)).max_width(share.name);
    let name: Element<'a, Msg> =
        if share.stacked { column![name, figure_view(&figure, p)].into() } else { name.into() };
    let mut line = row![container(name).padding([density::pad(3.0), 0.0])].align_y(Alignment::Center);
    for word in tags {
        // As tall as the name's line, so a badge never makes its row taller.
        let tag = ink_box(mono_label(word, 11.0, p.text_secondary), p.surface_hover, p.border_subtle, 4.0);
        line = line.push(tag.padding([0.75, 5.0]));
    }
    if let Some(word) = recommended {
        let tag = ink_box(mono_label(word, 11.0, p.accent_primary), p.accent_primary_soft, p.accent_primary, 4.0);
        line = line.push(tag.padding([0.75, 5.0]));
    }
    // Held back until this rule is measured: a wall of explanations before
    // anything is known about the PC is one nobody asked to read.
    let words = item.size().map(|_| rule_description(c.catalog, &item.rule)).filter(|d| !d.is_empty());
    let mut middle: Element<'a, Msg> = space().width(Length::Fill).into();
    if let (Some(words), Some(room)) = (words, share.description) {
        let two = measure::clamp(&words, room, 11.0, SNUG, 2);
        let words = plain(two, 11.0).line_height(SNUG).wrapping(Wrapping::Word).width(room);
        middle = container(arrive(words, p.text_muted)).padding([density::pad(3.0), 0.0]).width(Length::Fill).into();
    }
    line = line.push(middle);
    if files != Files::None {
        let chevron = icon(if open { OPEN } else { CLOSED }, 11.0, p.text_muted);
        line = line.push(quiet(container(chevron).center_x(RULE).center_y(RULE), Msg::Files(id.clone()), p));
    }
    if !share.stacked {
        line = line.push(figure_view(&figure, p));
    }
    let toggle = (!receipt).then(|| Msg::Toggle(id.clone()));
    let tick = if s.selected.contains(id) { Tick::All } else { Tick::None };
    let line = row![line.spacing(GAP).width(Length::Fill), tick_box(tick, 14.0, RULE, toggle.clone(), p)]
        .spacing(GAP - RULE_INSET)
        .align_y(Alignment::Center)
        .padding(Padding { left: INDENT, right: 12.0 - RULE_INSET, ..Padding::ZERO });

    let run = if s.cleaning { s.clean.current.as_ref() } else { s.scan.current.as_ref() };
    let active = (s.cleaning || s.scanning) && run == Some(id);
    // The whole line ticks the rule: the box alone is 14 px.
    let line = button(line).padding(0).width(Length::Fill).on_press_maybe(toggle).style(move |_, status| {
        let hot = matches!(status, button::Status::Hovered | button::Status::Pressed);
        let fill = if active { Some(with_alpha(p.accent_primary, 0.08)) } else { hot.then_some(p.surface_subtle) };
        button::Style { background: fill.map(Background::Color), ..button::Style::default() }
    });
    let line: Element<'a, Msg> = if active { wash(line, p.accent_primary_soft) } else { line.into() };
    if !open {
        return line;
    }
    column![line, if files == Files::Listed { file_list(item, c) } else { needs_rescan(c) }].into()
}

/// How many of a rule's files are listed, and of how many.
pub fn files_heading(item: &Row, c: &Ctx) -> String {
    let listed = item.files.as_ref().map_or(0, Vec::len);
    let known = item.measured.as_ref().and_then(|m| m.file_count).unwrap_or(0);
    // "1,234": 3.x groups these two (`toLocaleString`).
    let many = |n: u64| FluentValue::from(grouped(n));
    c.catalog.t("deepCleanV3.files.heading", &[("a", many(listed as u64)), ("b", many(known.max(listed as u64)))])
}

/// The files a rule would take, biggest first. Whole paths, wrapped and never
/// cut: the folder is the part that says what a file is.
fn file_list<'a>(item: &'a Row, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let files = item.files.as_deref().unwrap_or_default();
    let heading = files_heading(item, c);
    let mut lines = column![];
    for (i, file) in files.iter().enumerate() {
        if i > 0 {
            lines = lines.push(hairline(p.border_subtle));
        }
        let path = mono_label(file.path.as_str(), 11.5, p.text_secondary).wrapping(Wrapping::Glyph);
        lines = lines.push(
            row![path.width(Length::Fill), mono_label(c.size(file.size_bytes), 11.5, p.text_primary)]
                .spacing(12)
                .padding([4.0, 10.0]),
        );
    }
    let bar = scrollable::Scrollbar::new().width(SCROLLBAR).scroller_width(SCROLLBAR).spacing(0);
    let scroll = scrollable(lines)
        .direction(scrollable::Direction::Vertical(bar))
        .width(Length::Fill)
        .style(move |theme, status| scrollbar_style(theme, status, p));
    let frame =
        ink_box(scroll, Color::TRANSPARENT, p.border_subtle, 8.0).padding(1).max_height(FILES_HEIGHT).clip(true);
    let heading = label(heading, 11.0, p.text_muted).wrapping(Wrapping::Word);
    container(column![heading, frame].spacing(4))
        .padding(Padding { left: INDENT, right: 12.0, bottom: 8.0, top: 0.0 })
        .width(Length::Fill)
        .into()
}

fn needs_rescan<'a>(c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let again =
        quiet(container(plain(c.t("deepClean.rescan"), 11.5)).padding([0.0, 8.0]).center_y(24), Msg::Preview, p);
    let words = label(c.t("deepCleanV3.cache.filesNeedRescan"), 11.0, p.text_muted);
    row![words, again]
        .spacing(12)
        .align_y(Alignment::Center)
        .padding(Padding { left: INDENT, right: 12.0, bottom: 8.0, top: 0.0 })
        .wrap()
        .into()
}
