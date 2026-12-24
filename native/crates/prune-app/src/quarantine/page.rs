//! The Quarantine screen put together (3.x `QuarantineManager.jsx`): its three
//! tabs, and under the first the batches of files Prune moved aside.
use iced::widget::{Row, column, container, responsive, row, space, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, font};
use prune_core::removal::quarantine::Manifest;

use super::state::{FILES_COLLAPSED, Msg, Quarantine, Tab, Work};
use super::words::{self, Rules};
use super::{backups, history};
use crate::applications::view::{PAGE_MAX, PAGE_PAD_X, PAGE_PAD_Y, chip, group};
use crate::applications::widgets::{ghost, mono_label, plain, with_alpha};
use crate::dashboard::page::small;
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts;
use crate::disk_map::Ctx;
use crate::measure;
use crate::screen::geist;
use crate::theme::Palette;
use crate::uninstall::view::{danger, label};

pub const PAGE_ID: &str = "quarantine-page";
pub(super) type El<'a> = Element<'a, Msg>;

pub(super) const PAD: f32 = 21.0;
const GAP: f32 = 16.0;
/// A path's size and the height of one line of it.
pub(super) const PATH: f32 = 11.5;
const PATH_LINE: f32 = PATH * 1.5;
const FILE_GAP: f32 = 6.0;
/// The line between a batch's name and its files, with the room around it.
const RULE: f32 = 25.0;
const TOGGLE: f32 = 32.0;
/// The name and the date under it.
const NAMES: f32 = 43.0;
const BUTTONS: f32 = 32.0;
const SIZE: f32 = 76.0;
/// More than what stands above the batches can take, wrapped (as in Duplicates).
const LEAD: f32 = 700.0;

pub fn view<'a>(q: &'a Quarantine, rules: Rules, c: Ctx<'a>) -> El<'a> {
    responsive(move |size| {
        let width = size.width.min(PAGE_MAX) - 2.0 * PAGE_PAD_X;
        let page = |content: El<'a>| {
            container(content).padding([PAGE_PAD_Y, PAGE_PAD_X]).max_width(PAGE_MAX).width(Length::Fill)
        };
        let top = column![header(&c), space().height(24), tabs(q, &c), space().height(24)];
        let body: El<'a> = match q.tab {
            Tab::Quarantine => top.push(batches(q, rules, &c, width, size.height)).into(),
            Tab::Backups => top.push(backups::view(q, &c, width)).into(),
            Tab::History if q.history.rows().is_empty() => top.push(history::nothing(q, &c)).into(),
            // The list scrolls by itself, so that the details stay beside it.
            Tab::History => {
                let room = size.height - 2.0 * PAGE_PAD_Y;
                history::view(q, &c, top.push(history::count(q, &c)).into(), width, room)
            }
        };
        parts::scroll(page(body), c.palette)
            .id(PAGE_ID)
            .on_scroll(move |v| {
                // The history's own list says where it is.
                Msg::Scrolled(if q.tab == Tab::History { q.scrolled } else { v.absolute_offset().y })
            })
            .height(Length::Fill)
            .into()
    })
    .into()
}

pub(super) fn panel<'a>(content: impl Into<El<'a>>, p: &'static Palette) -> container::Container<'a, Msg> {
    container(content).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.glass_bg)),
        border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    })
}

/// Nothing to list, and why.
pub(super) fn nothing<'a>(heading: String, body: String, p: &'static Palette) -> El<'a> {
    let lines = column![
        label(heading, 13.5, p.text_secondary).align_x(Alignment::Center),
        container(label(body, 12.5, p.text_muted).align_x(Alignment::Center)).max_width(620),
    ]
    .spacing(6)
    .align_x(Alignment::Center);
    panel(container(lines).center_x(Length::Fill), p).padding(41).into()
}

pub(super) fn said<'a>(words: String, ink: Color, p: &'static Palette) -> El<'a> {
    panel(label(words, 13.0, ink), p).padding(25).into()
}

/// A coloured box that tells how something went.
pub(super) fn notice<'a>(content: impl Into<El<'a>>, tone: Color) -> El<'a> {
    let boxed = container(content).padding([12.0, 14.0]).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(with_alpha(tone, 0.1))),
        border: Border { color: with_alpha(tone, 0.25), width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    });
    column![boxed, space().height(20)].into()
}

pub(super) fn trouble<'a>(why: &str, p: &'static Palette) -> El<'a> {
    notice(label(why.to_owned(), 12.5, p.danger_ink), p.danger)
}

/* ------------------------------------------------------------- the top */

/// The same on every tab, so that the tabs stay where they are pressed.
fn header<'a>(c: &Ctx<'a>) -> El<'a> {
    text(c.t("quarantine.title"))
        .size(30)
        .line_height(1.0)
        .color(c.palette.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced)
        .into()
}

/// How much is held, and the way to be rid of all of it.
fn held<'a>(q: &'a Quarantine, rules: Rules, c: &Ctx<'a>) -> El<'a> {
    let p = c.palette;
    // As tall as either set of buttons, so that asking moves nothing.
    let mut line: Vec<El<'a>> = Vec::new();
    if q.asks_empty() {
        line.push(plain(c.t("quarantine.confirmEmptyPrompt"), 12.5).color(p.danger_ink).into());
        line.push(small(c.t("quarantine.cancel"), (!q.emptying).then_some(Msg::Cancel), p));
        line.push(sure(words::empty_word(q, c), q.armed(), q.can_empty(), p));
    } else {
        line.push(ghost(c.t("quarantine.emptyButton"), 12.5, true, q.can_empty().then_some(Msg::AskEmpty), p));
    }
    let buttons = Row::with_children(line).spacing(8).height(38).align_y(Alignment::Center);
    let (held, unknown) = words::summary(q, rules, c);
    let held = plain(held, 13.0).color(p.text_primary).font(geist(font::Weight::Medium));
    let unknown = unknown.map(|words| plain(words, 13.0).color(p.text_muted));
    let mut out = column![ends(row![held].push(unknown), buttons, 16.0, 6.0)];
    if let Some(words) = words::over_cap(q, rules, c) {
        out = out.push(space().height(6)).push(label(words, 12.5, p.warning));
    }
    out.push(space().height(16)).into()
}

/// The yes to what cannot be undone. Dimmed until it answers, but there: a press
/// that comes too early starts the wait again.
fn sure<'a>(word: String, armed: bool, free: bool, p: &'static Palette) -> El<'a> {
    if armed || !free {
        return danger(word, 12.0, [7.0, 15.0], free.then_some(Msg::Confirm), p);
    }
    let ink = with_alpha(p.danger_ink, 0.6);
    let word = plain(word, 12.0).font(geist(font::Weight::Medium)).color(ink);
    iced::widget::button(word)
        .padding([7.0, 15.0])
        .on_press(Msg::Confirm)
        .style(move |_, _| iced::widget::button::Style {
            background: Some(Background::Color(p.danger_soft.scale_alpha(0.6))),
            border: Border { color: p.danger_edge.scale_alpha(0.6), width: 1.0, radius: 8.0.into() },
            ..iced::widget::button::Style::default()
        })
        .into()
}

fn tabs<'a>(q: &'a Quarantine, c: &Ctx<'a>) -> El<'a> {
    let chips = Tab::ALL.map(|tab| chip(words::tab(tab, c), tab == q.tab, Msg::Show(tab), c.palette));
    row![group(chips.into(), c.palette)].into()
}

/* --------------------------------------------------------- the batches */

fn batches<'a>(q: &'a Quarantine, rules: Rules, c: &Ctx<'a>, width: f32, height: f32) -> El<'a> {
    let p = c.palette;
    if let Some(why) = q.batches.error() {
        return said(words::load_error(why, c), p.danger_ink, p);
    }
    if q.batches.loading() {
        return said(c.t("quarantine.loading"), p.text_secondary, p);
    }
    let mut out = column![held(q, rules, c)];
    if let Some(words) = words::restored(q, c) {
        out = out.push(notice(label(words, 12.5, p.success), p.success));
    }
    if let Some(why) = &q.error {
        out = out.push(trouble(why, p));
    }
    if q.batches.rows().is_empty() {
        return out.push(nothing(c.t("quarantine.empty.heading"), words::empty_body(rules, c), p)).into();
    }
    // Only what is in sight is built: a batch can hold tens of thousands of files.
    let (from, to) = (q.scrolled - LEAD - height, q.scrolled + 2.0 * height);
    let (mut top, mut skipped) = (0.0, 0.0);
    for b in q.batches.rows() {
        let card = Card::new(q, b, c, width);
        let tall = card.height();
        if top + tall < from || top > to {
            skipped += tall + GAP;
        } else {
            out = out.push(space().height(skipped)).push(card.view(q, c, (from - top, to - top)));
            skipped = GAP;
        }
        top += tall + GAP;
    }
    out.push(space().height(skipped)).into()
}

/// Where a path breaks in `room` px: after a slash, and inside a name only when
/// the name alone is wider. Cutting it short would hide the part that says whose
/// file it is.
pub fn wrap(path: &str, room: f32) -> Vec<&str> {
    // Every plain character is as wide as the next in this font.
    let one = measure::width("0", PATH, true);
    let wide = |s: &str| if s.is_ascii() { s.len() as f32 * one } else { measure::width(s, PATH, true) };
    let mut lines = Vec::new();
    let (mut start, mut taken, mut at) = (0, 0.0, 0);
    for part in path.split_inclusive(['\\', '/']) {
        let w = wide(part);
        if taken + w > room && at > start {
            lines.push(&path[start..at]);
            (start, taken) = (at, 0.0);
        }
        at += part.len();
        taken += w;
        while taken > room {
            let mut cut = start;
            for (i, ch) in path[start..at].char_indices() {
                let end = start + i + ch.len_utf8();
                if cut > start && wide(&path[start..end]) > room {
                    break;
                }
                cut = end;
            }
            if cut >= at {
                break;
            }
            lines.push(&path[start..cut]);
            start = cut;
            taken = wide(&path[start..at]);
        }
    }
    if start < path.len() || lines.is_empty() {
        lines.push(&path[start..]);
    }
    lines
}

/// The whole path, on as many lines as it needs.
pub(super) fn path<'a>(path: &str, room: f32, ink: Color) -> El<'a> {
    mono_label(wrap(path, room).join("\n"), PATH, ink).wrapping(text::Wrapping::None).into()
}

struct Card<'a> {
    batch: &'a Manifest,
    /// The room inside its padding.
    room: f32,
    work: Option<Work>,
    asks: bool,
    /// The buttons stand under the name, where they do not fit beside it.
    stacked: bool,
    all: bool,
    /// How many files show.
    shown: usize,
}

impl<'a> Card<'a> {
    fn new(q: &Quarantine, batch: &'a Manifest, c: &Ctx, width: f32) -> Card<'a> {
        let dir = &batch.batch_dir;
        let (work, asks, all) = (q.busy.get(dir).copied(), q.asks_delete(dir), q.expanded.contains(dir));
        let words = if asks {
            vec![c.t("quarantine.deleteConfirmPrompt"), c.t("quarantine.cancel"), words::delete_word(work, c)]
        } else {
            vec![words::restore_word(work, c), c.t("quarantine.deletePermanently")]
        };
        // The bold face is a little wider than the one that is measured.
        let taken: f32 = words.iter().map(|w| measure::width(w, 12.0, false) * 1.06 + 38.0).sum();
        let room = width - 2.0 * PAD;
        let shown = if all { batch.files.len() } else { batch.files.len().min(FILES_COLLAPSED) };
        Card { batch, room, work, asks, stacked: room - taken < 180.0, all, shown }
    }

    fn head(&self) -> f32 {
        if self.stacked { NAMES + 10.0 + BUTTONS } else { NAMES }
    }

    fn folds(&self) -> bool {
        self.batch.files.len() > FILES_COLLAPSED
    }

    fn file_height(&self, path: &str) -> f32 {
        wrap(path, self.room - SIZE).len() as f32 * PATH_LINE
    }

    fn height(&self) -> f32 {
        let mut tall = 2.0 * PAD + self.head();
        if self.shown > 0 {
            let files = &self.batch.files[..self.shown];
            tall += RULE + files.iter().map(|f| self.file_height(&f.original_path) + FILE_GAP).sum::<f32>() - FILE_GAP;
            tall += if self.folds() { TOGGLE } else { 0.0 };
        }
        tall
    }

    fn view(&self, q: &Quarantine, c: &Ctx<'a>, (from, to): (f32, f32)) -> El<'a> {
        let p = c.palette;
        let mut out = column![self.top(q, c)];
        if self.shown > 0 {
            out = out.push(container(parts::hairline(p.border_subtle)).center_y(RULE));
            let mut top = PAD + self.head() + RULE;
            let mut skipped = 0.0;
            for (i, file) in self.batch.files[..self.shown].iter().enumerate() {
                let gap = if i == 0 { 0.0 } else { FILE_GAP };
                let tall = self.file_height(&file.original_path);
                if top + tall < from || top > to {
                    skipped += gap + tall;
                } else {
                    let size = mono_label(c.size(file.size_bytes), 11.0, p.text_secondary);
                    let line = row![
                        container(path(&file.original_path, self.room - SIZE, p.text_muted)).width(Length::Fill),
                        size,
                    ]
                    .height(tall);
                    out = out.push(space().height(skipped + gap)).push(line);
                    skipped = 0.0;
                }
                top += gap + tall;
            }
            out = out.push(space().height(skipped));
            if self.folds() {
                out = out.push(self.toggle(c));
            }
        }
        panel(out, p).padding(PAD).height(self.height()).into()
    }

    fn toggle(&self, c: &Ctx<'a>) -> El<'a> {
        let p = c.palette;
        let press = Msg::Expand(self.batch.batch_dir.clone());
        let word = plain(words::files_word(self.batch, self.all, c), 12.0);
        let link = iced::widget::button(word).padding([3.0, 0.0]).on_press(press).style(move |_, status| {
            let hot = matches!(status, iced::widget::button::Status::Hovered | iced::widget::button::Status::Pressed);
            iced::widget::button::Style {
                text_color: if hot { p.text_primary } else { p.accent_primary },
                ..iced::widget::button::Style::default()
            }
        });
        container(link).height(TOGGLE).align_bottom(TOGGLE).into()
    }

    fn top(&self, q: &Quarantine, c: &Ctx<'a>) -> El<'a> {
        let p = c.palette;
        let dir = &self.batch.batch_dir;
        let free = q.is_free(dir);
        let mut buttons: Vec<El<'a>> = Vec::new();
        if self.asks {
            buttons.push(plain(c.t("quarantine.deleteConfirmPrompt"), 12.0).color(p.danger_ink).into());
            buttons.push(small(c.t("quarantine.cancel"), free.then_some(Msg::Cancel), p));
            buttons.push(sure(words::delete_word(self.work, c), q.armed(), free, p));
        } else {
            let restore = free.then(|| Msg::Restore(dir.clone()));
            buttons.push(small(words::restore_word(self.work, c), restore, p));
            let ask = free.then(|| Msg::AskDelete(dir.clone()));
            buttons.push(danger(c.t("quarantine.deletePermanently"), 12.0, [7.0, 15.0], ask, p));
        }
        let names = column![
            plain(self.batch.program_name.clone(), 14.0)
                .color(p.text_primary)
                .font(geist(font::Weight::Medium))
                .wrapping(text::Wrapping::None),
            plain(words::batch_line(self.batch, c), 12.0).color(p.text_secondary),
        ]
        .spacing(4);
        let names = container(names).width(Length::Fill).height(NAMES).clip(true);
        let buttons = Row::with_children(buttons).spacing(8).align_y(Alignment::Center).height(BUTTONS);
        if self.stacked {
            column![names, buttons].spacing(10).height(self.head()).into()
        } else {
            row![names, container(buttons).padding(Padding { left: 16.0, ..Padding::ZERO })].height(NAMES).into()
        }
    }
}
