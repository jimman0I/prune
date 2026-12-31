//! The Duplicates screen put together (3.x `Duplicates.jsx`): the folder to look
//! through, then the sets of identical files, and under them what is ticked.
use crate::density;
use iced::widget::{Row, button, column, container, responsive, row, space, text, text_input};
use iced::{Alignment, Background, Border, Element, Length, Padding, font};
use prune_core::disk::duplicates::{Copy, Group, Keep};
use prune_core::i18n::{FluentValue, count, grouped_count};
use prune_core::programs::view::format_short_date_time;

use super::state::{Duplicates, Msg};
use crate::applications::view::{PAGE_PAD_X, page_padding};
use crate::applications::widgets::{
    checkbox, chip_box, ghost, mono_label, mono_plain, plain, recommended_mark, with_alpha,
};
use crate::breath;
use crate::deep_clean::ends::ends;
use crate::deep_clean::junk_dialog::{folder_line, split_path};
use crate::deep_clean::parts;
use crate::disk_map::Ctx;
use crate::disk_map::words::clock;
use crate::measure;
use crate::reading::reading;
use crate::screen::{geist, mono};
use crate::theme::Palette;
use crate::uninstall::view::{danger, label, primary};

pub const FOLDER_ID: &str = "duplicates-folder";
pub const PAGE_ID: &str = "duplicates-page";
const EXAMPLE: &str = r"C:\Users\you\Downloads";

const ROW: f32 = 48.0;
const HEAD: f32 = 30.0;
const WARNING: f32 = 26.0;
const PAD: f32 = 17.0;
const GAP: f32 = 12.0;
/// More than what stands above the sets can take, wrapped: drawing a few rows
/// too many costs nothing, one too few is a hole in the list.
const LEAD: f32 = 700.0;

fn group_height(g: &Group, emptied: bool) -> f32 {
    2.0 * PAD + HEAD + if emptied { WARNING } else { 0.0 } + g.files.len() as f32 * density::row(ROW)
}

/// Of `n` rows that start `top` px down the list, the ones between `from` and `to`.
pub fn in_sight(n: usize, top: f32, from: f32, to: f32) -> (usize, usize) {
    let last = (((to - top) / density::row(ROW)).ceil().max(0.0) as usize).min(n);
    let first = ((from - top) / density::row(ROW)).floor().max(0.0) as usize;
    (first.min(last), last)
}

pub fn view<'a>(s: &'a Duplicates, recent: &'a [String], c: Ctx<'a>) -> Element<'a, Msg> {
    responsive(move |size| {
        let width = size.width - 2.0 * PAGE_PAD_X;
        let page = container(body(s, recent, c, width, size.height)).padding(page_padding()).width(Length::Fill);
        let page = parts::scroll(page, c.palette)
            .id(PAGE_ID)
            .on_scroll(|v| Msg::Scrolled(v.absolute_offset().y))
            .height(Length::Fill);
        if !shows_groups(s) {
            return page.into();
        }
        // 3.x's bar sticks to the bottom of the window; here it stands under the
        // part that scrolls.
        let bar =
            container(footer(s, &c)).padding(Padding { top: 0.0, right: PAGE_PAD_X, bottom: 20.0, left: PAGE_PAD_X });
        column![page, bar].into()
    })
    .into()
}

pub fn shows_groups(s: &Duplicates) -> bool {
    !s.searching() && !s.groups().is_empty()
}

fn body<'a>(s: &'a Duplicates, recent: &'a [String], c: Ctx<'a>, width: f32, height: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let title = text(c.t("duplicates.title"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let about = reading(label(c.t("duplicates.subtitle"), 13.0, p.text_secondary), 780.0);
    let mut out = column![
        title,
        space().height(8),
        about,
        space().height(24),
        reading(folder(s, &c), 640.0),
        space().height(8),
        label(c.t("duplicates.compareNote"), 11.5, p.text_muted),
        space().height(24),
    ];
    if let Some(words) = pick_error(s, &c) {
        out = out.push(label(words, 12.5, p.danger_ink)).push(space().height(16));
    }
    if let Some(error) = &s.error {
        return out.push(panel(label(error.clone(), 13.0, p.danger_ink), p).padding(24)).into();
    }
    if s.searching() {
        return out.push(searching(s, &c, width)).into();
    }
    if s.stopped {
        let words = label(c.t("duplicates.stoppedNote"), 13.5, p.text_secondary);
        return out.push(panel(container(words).center_x(Length::Fill), p).padding(32)).into();
    }
    if s.offers_recent() && !recent.is_empty() {
        return out.push(recents(recent, &c, width)).into();
    }
    if s.found.is_none() {
        return out.into();
    }
    if s.groups().is_empty() {
        let lines = column![
            label(c.t("duplicates.empty.heading"), 13.5, p.text_secondary),
            label(scanned_words(s, &c), 12.5, p.text_muted),
        ]
        .spacing(6)
        .align_x(Alignment::Center);
        return out.push(panel(container(lines).center_x(Length::Fill), p).padding(32)).into();
    }
    out = out.push(summary(s, &c)).push(space().height(16));
    if s.found.as_ref().is_some_and(|f| f.truncated) {
        out = out.push(label(c.t("duplicates.truncatedWarning"), 12.0, p.warning)).push(space().height(16));
    }
    out.push(groups(s, &c, width, height)).into()
}

pub fn panel<'a>(content: impl Into<Element<'a, Msg>>, p: &'static Palette) -> container::Container<'a, Msg> {
    edged(content, p.glass_border, p)
}

fn edged<'a>(
    content: impl Into<Element<'a, Msg>>,
    edge: iced::Color,
    p: &'static Palette,
) -> container::Container<'a, Msg> {
    container(content).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.glass_bg)),
        border: Border { color: edge, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    })
}

/* ------------------------------------------------------------- the folder */

pub fn pick_error(s: &Duplicates, c: &Ctx) -> Option<String> {
    let why = s.pick_error.as_deref()?;
    Some(c.a("uninstallerV3.forced.pickFailed", why))
}

fn folder<'a>(s: &'a Duplicates, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let field = text_input(&c.a("duplicates.folderPlaceholder", EXAMPLE), &s.folder)
        .on_input(Msg::Folder)
        .on_submit(Msg::Find)
        .id(FOLDER_ID)
        .padding([10.0, 13.0])
        .size(12.5)
        .font(mono(font::Weight::Normal))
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
    let browse = ghost(c.t("uninstallerV3.forced.browse"), 12.5, true, (!s.picking).then_some(Msg::Browse), p);
    let act = if s.searching() {
        ghost(c.t("duplicates.stop"), 12.5, true, Some(Msg::Stop), p)
    } else {
        primary(c.t("duplicates.findButton"), can_find(s).then_some(Msg::Find), p)
    };
    row![field, browse, act].spacing(8).align_y(Alignment::Center).into()
}

pub fn can_find(s: &Duplicates) -> bool {
    !s.folder.trim().is_empty() && !s.moving
}

fn recents<'a>(recent: &'a [String], c: &Ctx<'a>, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let heading = mono_label(c.t("duplicates.recent.heading"), 11.0, p.text_muted);
    let mut lines = column![container(heading).padding([0.0, 8.0]), space().height(8)];
    for folder in recent {
        let word = mono_plain(measure::fit(folder, width - 56.0, 12.5, true), 12.5);
        let press = button(word).padding([8.0, 8.0]).width(Length::Fill).on_press(Msg::FindIn(folder.clone())).style(
            move |_, status| {
                let hot = matches!(status, button::Status::Hovered | button::Status::Pressed);
                button::Style {
                    text_color: if hot { p.text_primary } else { p.text_secondary },
                    background: hot.then_some(Background::Color(p.surface_subtle)),
                    border: Border { radius: 8.0.into(), ..Border::default() },
                    ..button::Style::default()
                }
            },
        );
        lines = lines.push(press);
    }
    panel(lines, p).padding([20.0, 14.0]).into()
}

/* ------------------------------------------------------------ the search */

pub fn reading_words(s: &Duplicates, c: &Ctx) -> String {
    let folder = s.searched.clone().unwrap_or_default();
    c.ta("duplicates.reading", &[("folder", FluentValue::from(folder))])
}

fn searching<'a>(s: &'a Duplicates, c: &Ctx<'a>, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let elapsed = c.ta("diskMap.scanProgress.elapsed", &[("time", FluentValue::from(clock(s.elapsed_ms())))]);
    let words = column![
        label(reading_words(s, c), 13.0, p.text_primary).align_x(Alignment::Center),
        space().height(6),
        container(label(c.t("duplicates.readingNote"), 12.5, p.text_secondary).align_x(Alignment::Center))
            .max_width(420),
        space().height(12),
        label(elapsed, 12.5, p.text_primary),
        space().height(20),
    ]
    .align_x(Alignment::Center)
    .width(Length::Fill);
    let mut out = column![words].spacing(0);
    let room = width - 2.0 * PAD;
    let bar = |share: f32, height: f32, i: usize| {
        breath::bar(room * share, height, p.surface_subtle, p.surface_strong, breath::row_delay(2 * i))
    };
    for i in 0..3 {
        let lines = column![
            row![bar(0.38, 11.0, i), space().width(Length::Fill), bar(0.18, 11.0, i)],
            space().height(18),
            bar(0.60, 10.0, i),
            space().height(8),
            bar(0.48, 10.0, i),
        ];
        out = out.push(panel(lines, p).padding(PAD)).push(space().height(GAP));
    }
    out.into()
}

/* ------------------------------------------------------------ the results */

pub fn scanned_words(s: &Duplicates, c: &Ctx) -> String {
    let Some(found) = &s.found else { return String::new() };
    let mut words = c.ta("duplicates.empty.scanned", &[("count", grouped_count(found.scanned as u64))]);
    if found.truncated {
        words.push_str(&c.t("duplicates.empty.truncatedSuffix"));
    }
    words
}

fn recoverable(bytes: u64, c: &Ctx) -> String {
    c.ta("duplicates.recoverable", &[("formatted", FluentValue::from(c.size(bytes)))])
}

pub fn summary_words(s: &Duplicates, c: &Ctx) -> String {
    let sets = c.ta("duplicates.summarySets", &[("count", count(s.groups().len()))]);
    let wasted = s.found.as_ref().map_or(0, prune_core::disk::duplicates::Found::wasted);
    format!("{sets} \u{b7} {}", recoverable(wasted, c))
}

/// The three ways to tick in one go.
pub fn tick_buttons(s: &Duplicates, c: &Ctx) -> [(String, Option<Msg>); 3] {
    let free = |msg: Msg| (!s.moving).then_some(msg);
    [
        (c.t("duplicates.keepOldest"), free(Msg::KeepOne(Keep::Oldest))),
        (c.t("duplicates.keepNewest"), free(Msg::KeepOne(Keep::Newest))),
        (c.t("duplicates.clear"), free(Msg::Clear)),
    ]
}

fn summary<'a>(s: &'a Duplicates, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let words = plain(summary_words(s, c), 12.5).color(p.text_primary).font(geist(font::Weight::Medium));
    let buttons = tick_buttons(s, c).map(|(word, press)| ghost(word, 12.0, false, press, p));
    ends(words, Row::with_children(buttons).spacing(8).wrap().vertical_spacing(8), 16.0, 10.0)
}

pub fn group_words(g: &Group, c: &Ctx) -> String {
    let args = [("count", count(g.files.len())), ("size", FluentValue::from(c.size(g.size)))];
    c.ta("duplicates.group.identicalCopies", &args)
}

pub fn group_waste(g: &Group, c: &Ctx) -> String {
    recoverable(g.wasted(), c)
}

/// Only what is in sight is built: a folder can hold tens of thousands of copies.
fn groups<'a>(s: &'a Duplicates, c: &Ctx<'a>, width: f32, height: f32) -> Element<'a, Msg> {
    let (from, to) = (s.scrolled - LEAD - height, s.scrolled + 2.0 * height);
    let mut out = column![];
    let (mut top, mut skipped) = (0.0, 0.0);
    for g in s.groups() {
        let emptied = s.emptied(g);
        let tall = group_height(g, emptied);
        if top + tall < from || top > to {
            skipped += tall + GAP;
        } else {
            out = out.push(space().height(skipped)).push(group(s, g, emptied, (from - top, to - top), c, width));
            skipped = GAP;
        }
        top += tall + GAP;
    }
    out.push(space().height(skipped)).into()
}

fn group<'a>(
    s: &'a Duplicates,
    g: &'a Group,
    emptied: bool,
    (from, to): (f32, f32),
    c: &Ctx<'a>,
    width: f32,
) -> Element<'a, Msg> {
    let p = c.palette;
    let room = width - 2.0 * PAD;
    let waste = group_waste(g, c);
    let left = room - measure::width(&waste, 12.0, false) - 12.0;
    let head = row![
        plain(measure::fit(&group_words(g, c), left, 12.5, false), 12.5).color(p.text_primary).width(Length::Fill),
        plain(waste, 12.0).color(p.text_secondary),
    ]
    .height(HEAD);
    let mut lines = column![head];
    let mut top = PAD + HEAD;
    if emptied {
        let words = measure::fit(&c.t("duplicates.group.allTickedWarning"), room, 11.5, false);
        lines = lines.push(container(plain(words, 11.5).color(p.danger_ink)).height(WARNING));
        top += WARNING;
    }
    let (first, last) = in_sight(g.files.len(), top, from, to);
    lines = lines.push(space().height(first as f32 * density::row(ROW)));
    for file in &g.files[first..last] {
        lines = lines.push(file_row(s, file, c, room));
    }
    lines = lines.push(space().height((g.files.len() - last) as f32 * density::row(ROW)));
    let edge = if emptied { with_alpha(p.danger, 0.4) } else { p.glass_border };
    edged(lines, edge, p).padding(PAD).into()
}

pub fn tag(s: &Duplicates, file: &Copy, c: &Ctx) -> String {
    c.t(if s.selected.contains(&file.path) { "duplicates.tags.toQuarantine" } else { "duplicates.tags.keep" })
}

pub fn when(file: &Copy) -> String {
    let ms = file.modified.and_then(|ms| u64::try_from(ms).ok());
    ms.and_then(format_short_date_time).unwrap_or_default()
}

fn file_row<'a>(s: &'a Duplicates, file: &'a Copy, c: &Ctx<'a>, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let ticked = s.selected.contains(&file.path);
    let toggle = Msg::Toggle(file.path.clone());
    let (tag, when) = (tag(s, file, c), when(file));
    let suggested = s.recommended.contains(&file.path).then(|| c.t("guide.recommended"));
    let marked = suggested.as_ref().map_or(0.0, |w| measure::width(w, 11.0, true) + 12.0 + 12.0);
    let taken = measure::width(&tag, 11.0, true) + measure::width(&when, 11.0, true) + marked;
    // The box, the tag's edges, and the gaps and padding between them all.
    let room = width - taken - 15.0 - 12.0 - 3.0 * 12.0 - 16.0;
    let (name, head, tail) = split_path(&file.path);
    let names = column![
        plain(measure::fit(name, room, 12.5, false), 12.5).color(p.text_primary),
        mono_label(folder_line(head, tail, room), 11.0, p.text_muted),
    ]
    .width(Length::Fill);
    let tag = if ticked {
        chip_box(tag, p.surface_hover, p.text_primary, p.control_border)
    } else {
        chip_box(tag, iced::Color::TRANSPARENT, p.text_secondary, p.border_subtle)
    };
    let line = row![checkbox(ticked, true, toggle.clone(), p), names]
        .push(suggested.map(|w| recommended_mark(w, p)))
        .push(tag)
        .push(mono_label(when, 11.0, p.text_muted))
        .spacing(12)
        .align_y(Alignment::Center);
    // The whole row is the box's target.
    button(container(line).center_y(Length::Fill))
        .padding([0.0, 8.0])
        .width(Length::Fill)
        .height(density::row(ROW))
        .on_press_maybe((!s.moving).then_some(toggle))
        .style(move |_, status| button::Style {
            background: matches!(status, button::Status::Hovered | button::Status::Pressed)
                .then_some(Background::Color(p.surface_subtle)),
            border: Border { radius: 8.0.into(), ..Border::default() },
            ..button::Style::default()
        })
        .into()
}

/* ------------------------------------------------------------- the footer */

pub fn selected_words(s: &Duplicates, c: &Ctx) -> String {
    let size = FluentValue::from(c.size(s.selected_bytes()));
    c.ta("duplicates.footer.selected", &[("count", count(s.selected.len())), ("formatted", size)])
}

/// The button's word says why it cannot be pressed.
pub fn move_word(s: &Duplicates, c: &Ctx) -> String {
    match s.emptied_count() {
        _ if s.moving => c.t("duplicates.footer.moving"),
        0 => c.t("duplicates.footer.moveButton"),
        n => c.ta("duplicates.footer.wouldLose", &[("count", count(n))]),
    }
}

fn footer<'a>(s: &'a Duplicates, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let words = plain(selected_words(s, c), 12.5).color(p.text_primary).font(geist(font::Weight::Medium));
    let press = s.can_move().then_some(Msg::Ask);
    let line = ends(words, danger(move_word(s, c), 12.5, [9.0, 17.0], press, p), 16.0, 8.0);
    panel(line, p).padding([12.0, 20.0]).into()
}
