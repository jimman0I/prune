//! The Dashboard, drawn. Its words are [`super::words`]'s.
use iced::widget::{Column, Row, button, column, container, responsive, row, space, stack, text};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, border, font};
use prune_core::health::{Band, Disk, Verdict, band};
use prune_core::relative_time::ago;

use super::gauge::{self, ring};
use super::state::{Dashboard, Msg, TOP, Want, breakdown, largest};
use super::words::{self, Button, Data, Kind, Line, Look, Part, Quiet};
use crate::applications::view::{PAGE_PAD_X, page_padding};
use crate::applications::widgets::{icon, mono_label, mono_plain, plain, with_alpha};
use crate::breath;
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts::{self, hairline};
use crate::disk_map::Ctx;
use crate::measure;
use crate::screen::{Screen, geist, mono};
use crate::soft::{Face, Look as SoftLook, SoftButton};
use crate::theme::Palette;
use crate::uninstall::view::label;

pub const PAGE_ID: &str = "dashboard-page";
/// The size column of the largest programs.
const SIZE: f32 = 88.0;
const ROW: f32 = 40.0;
/// Below this a drive is short of space: its Free turns amber.
const LOW: f64 = 0.1;

const TRIANGLE: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3 2.5 20h19L12 3z"/><path d="M12 10v5"/><path d="M12 18h.01"/></svg>"##;
const DOWN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 9l6 6 6-6"/></svg>"##;
const RIGHT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 6l6 6-6 6"/></svg>"##;

type El<'a> = Element<'a, Msg>;

pub fn view<'a>(d: &'a Dashboard, data: Data<'a>, c: Ctx<'a>) -> El<'a> {
    responsive(move |size| {
        let width = size.width - 2.0 * PAGE_PAD_X;
        let page = container(body(d, &data, &c, width)).padding(page_padding());
        parts::scroll(page.width(Length::Fill), c.palette).id(PAGE_ID).height(Length::Fill).into()
    })
    .into()
}

fn heading<'a>(word: String, size: f32, line: f32, p: &'static Palette) -> text::Text<'a> {
    text(word)
        .size(size)
        .line_height(line)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced)
}

fn body<'a>(d: &'a Dashboard, data: &Data<'a>, c: &Ctx<'a>, width: f32) -> El<'a> {
    let p = c.palette;
    let mut tools = Row::new().spacing(8).align_y(Alignment::Center);
    if let Some(words) = words::schedule(d, c) {
        tools = tools.push(badge(words, p));
    }
    tools = tools.push(small(c.t("windowsToolsV1.button"), Some(Msg::OpenTools), p));
    let mut out = column![ends(heading(c.t("nav.dashboard"), 30.0, 1.0, p), tools, 16.0, 12.0), space().height(32)];
    if !d.look.drives.is_empty() {
        out = out.push(drive_picker(d, p)).push(space().height(24));
    }
    if !d.look.low.is_empty() {
        out = out.push(low_disk(d, c)).push(space().height(24));
    }
    out.push(cards(d, data, c, width)).into()
}

/// From this width two half cards stand side by side.
const PAIRED: f32 = 760.0;
const BETWEEN: f32 = 24.0;

/// The cards, in the person's order, two half ones to a line where there is
/// room for them.
fn cards<'a>(d: &'a Dashboard, data: &Data<'a>, c: &Ctx<'a>, width: f32) -> El<'a> {
    let pairs = width >= PAIRED;
    let halved = (width - BETWEEN) / 2.0;
    let one = |id: &str, half: bool| -> Option<El<'a>> {
        let width = if half && pairs { halved } else { width };
        Some(match id {
            "actions" => actions(c, width),
            "space" => space_question(d, data, c, width),
            "largest" => largest_programs(d, data, c, width),
            "clean" => clean_card(d, data, c, width),
            "waiting" if data.waiting > 0 => waiting_card(data.waiting, c, width),
            "checks" => quiet_items(d, data, c, width),
            "activity" => activity(d, data, c),
            _ => return None,
        })
    };
    let mut lines: Vec<(El<'a>, bool)> = Vec::new();
    // A half card waiting for a second one to stand beside it.
    let mut left: Option<(El<'a>, bool)> = None;
    let line = |first: El<'a>, second: Option<El<'a>>| -> El<'a> {
        let second = second.unwrap_or_else(|| space().width(Length::Fill).into());
        row![container(first).width(Length::Fill), container(second).width(Length::Fill)].spacing(BETWEEN).into()
    };
    for placed in data.cards.iter().filter(|p| !p.hidden) {
        let Some(card) = one(placed.piece.id, placed.half) else { continue };
        // The open sections have more air under them than the boxed ones.
        let airy = matches!(placed.piece.id, "space" | "largest");
        if placed.half && pairs {
            match left.take() {
                Some((first, before)) => lines.push((line(first, Some(card)), airy || before)),
                None => left = Some((card, airy)),
            }
        } else {
            if let Some((first, airy)) = left.take() {
                lines.push((line(first, None), airy));
            }
            lines.push((card, airy));
        }
    }
    if let Some((first, airy)) = left {
        lines.push((line(first, None), airy));
    }
    let mut out = column![];
    let mut under = None;
    for (card, airy) in lines {
        if let Some(gap) = under {
            out = out.push(space().height(gap));
        }
        out = out.push(card);
        under = Some(if airy { 40 } else { 24 });
    }
    out.into()
}

fn panel<'a>(content: impl Into<El<'a>>, p: &'static Palette) -> container::Container<'a, Msg> {
    container(content).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.glass_bg)),
        border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    })
}

/// An outlined button of the cards (`btn-ghost px-3 py-1.5 rounded-lg text-[12px]`).
pub fn small<'a, M: Clone + 'a>(word: String, press: Option<M>, p: &'static Palette) -> Element<'a, M> {
    small_box(plain(word, 12.0).font(geist(font::Weight::Medium)), press, p)
}

fn small_box<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    press: Option<M>,
    p: &'static Palette,
) -> Element<'a, M> {
    let seen = if press.is_some() { 1.0 } else { 0.5 };
    let face = |fill: Color, border: Color| Face {
        fill,
        border: border.scale_alpha(seen),
        ink: p.text_primary.scale_alpha(seen),
    };
    let look = SoftLook {
        rest: face(Color::TRANSPARENT, p.border_subtle),
        hover: face(p.surface_hover, p.border_hover),
        press: face(p.surface_strong, p.border_hover),
        selected: None,
        border_width: 1.0,
        radius: 8.0,
    };
    SoftButton::new(content, look).padding([7.0, 13.0]).on_press_maybe(press).into()
}

/// The one a card is for (`btn-primary`, as small).
pub fn small_primary<'a, M: Clone + 'a>(word: String, press: Option<M>, p: &'static Palette) -> Element<'a, M> {
    let face = |fill: Color| Face { fill, border: Color::TRANSPARENT, ink: p.accent_ink };
    let look = SoftLook {
        rest: face(p.accent_primary),
        hover: face(p.accent_primary_deep),
        press: face(p.accent_primary_deep),
        selected: None,
        border_width: 0.0,
        radius: 8.0,
    };
    let word = plain(word, 12.0).font(geist(font::Weight::Medium));
    SoftButton::new(word, look).padding([7.0, 17.0]).on_press_maybe(press).into()
}

fn draw_button<'a>(b: Button, p: &'static Palette) -> El<'a> {
    match b.look {
        Look::Ghost => small(b.word, b.press, p),
        Look::Danger => crate::uninstall::view::danger(b.word, 12.0, [7.0, 17.0], b.press, p),
        Look::Primary => small_primary(b.word, b.press, p),
    }
}

/// Underlined words that lead somewhere.
fn link<'a>(word: String, ink: Color, press: Msg, p: &'static Palette) -> El<'a> {
    let width = measure::width(&word, 13.0, false);
    let line = container(space()).width(width).height(1).style(move |_| container::Style {
        background: Some(Background::Color(p.border_hover)),
        ..container::Style::default()
    });
    button(column![plain(word, 13.0), line])
        .padding(0)
        .on_press(press)
        .style(move |_, status| button::Style {
            text_color: match status {
                button::Status::Hovered | button::Status::Pressed => p.text_primary,
                _ => ink,
            },
            ..button::Style::default()
        })
        .into()
}

fn line<'a>((kind, words): Line, p: &'static Palette) -> El<'a> {
    let figure = |words: String, size: f32, ink: Color| {
        mono_label(words, size, ink).font(mono(font::Weight::Medium)).wrapping(text::Wrapping::WordOrGlyph)
    };
    match kind {
        Kind::Figure => figure(words, 18.0, p.text_primary).into(),
        Kind::Verdict => label(words, 18.0, p.text_primary).font(geist(font::Weight::Medium)).into(),
        Kind::Counting => mono_label(words, 15.0, p.text_muted).into(),
        Kind::Said => label(words, 13.0, p.text_primary).into(),
        Kind::Plain => label(words, 13.0, p.text_secondary).into(),
        Kind::Good => label(words, 13.0, p.success).into(),
        Kind::Bad => label(words, 13.0, p.danger_ink).into(),
        Kind::Small => label(words, 12.0, p.text_muted).into(),
        Kind::SmallPlain => label(words, 12.0, p.text_secondary).into(),
        Kind::SmallWarning => label(words, 12.0, p.warning).into(),
        Kind::SmallBad => label(words, 12.5, p.danger_ink).into(),
    }
}

/* ----------------------------------------------------------------- the top */

fn badge<'a>(words: String, p: &'static Palette) -> El<'a> {
    let dot = container(space()).width(6).height(6).style(move |_| container::Style {
        background: Some(Background::Color(p.warning)),
        border: Border { radius: 3.0.into(), ..Border::default() },
        ..container::Style::default()
    });
    let face = |fill: Color| Face { fill, border: with_alpha(p.warning, 0.25), ink: p.warning };
    let look = SoftLook {
        rest: face(p.warning_soft),
        hover: face(with_alpha(p.warning, 0.2)),
        press: face(with_alpha(p.warning, 0.2)),
        selected: None,
        border_width: 1.0,
        radius: 99.0,
    };
    let inside = row![dot, plain(words, 12.0)].spacing(8).align_y(Alignment::Center);
    SoftButton::new(inside, look).padding([7.0, 13.0]).on_press(Msg::Go(Screen::Settings)).into()
}

fn low_disk<'a>(d: &Dashboard, c: &Ctx<'a>) -> El<'a> {
    let p = c.palette;
    let lines = words::low_lines(d, c).into_iter().map(|w| label(w, 13.0, p.text_primary).into());
    let said = row![
        container(icon(TRIANGLE, 16.0, p.warning)).padding(Padding { top: 2.0, ..Padding::ZERO }),
        column(lines).spacing(2)
    ]
    .spacing(12);
    let buttons = row![
        small(c.t("dashboard.quiet.openDeepClean"), Some(Msg::Go(Screen::DeepClean)), p),
        small(c.t("dashboardQolV3.lowDisk.openDiskMap"), Some(Msg::Go(Screen::DiskMap)), p),
    ]
    .spacing(8);
    container(ends(said, buttons, 24.0, 12.0))
        .padding([13.0, 17.0])
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.warning_soft)),
            border: Border { color: with_alpha(p.warning, 0.25), width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .into()
}

/* -------------------------------------------------------------- the drives */

/// A button for each drive; the page below is about the pressed one.
fn drive_picker<'a>(d: &Dashboard, p: &'static Palette) -> El<'a> {
    let chosen = d.volume().map(|v| v.space.letter);
    let buttons = d.look.drives.iter().map(|volume| {
        let letter = volume.space.letter;
        let on = chosen == Some(letter);
        let face = |fill: Color, border: Color| Face { fill, border, ink: p.text_primary };
        let held = face(p.accent_primary_soft, p.accent_primary);
        let look = SoftLook {
            rest: if on { held } else { face(Color::TRANSPARENT, p.border_subtle) },
            hover: if on { held } else { face(p.surface_hover, p.border_hover) },
            press: if on { held } else { face(p.surface_strong, p.border_hover) },
            selected: None,
            border_width: 1.0,
            radius: 8.0,
        };
        let word = plain(words::drive_name(volume), 13.0).font(geist(font::Weight::Medium));
        SoftButton::new(word, look).padding([8.0, 15.0]).on_press(Msg::Pick(letter)).into()
    });
    Row::with_children(buttons).spacing(8).wrap().vertical_spacing(8).into()
}

/* --------------------------------------------------------- the drive's space */

fn bar<'a>(width: f32, height: f32, fill: Color, radius: border::Radius) -> El<'a> {
    container(space())
        .width(width)
        .height(height)
        .style(move |_| container::Style {
            background: Some(Background::Color(fill)),
            border: Border { radius, ..Border::default() },
            ..container::Style::default()
        })
        .into()
}

fn space_question<'a>(d: &'a Dashboard, data: &Data<'a>, c: &Ctx<'a>, width: f32) -> El<'a> {
    let p = c.palette;
    let known = words::space_known(d);
    let letter = known.map_or_else(super::effects::system_letter, |s| s.letter).to_string();
    let head = column![
        label(c.ta("dashboard.space.drive", &[("letter", letter.into())]), 13.0, p.text_muted),
        space().height(4),
        heading(c.t("dashboard.space.heading"), 26.0, 1.25, p),
        space().height(8),
        label(words::summary(d, c), 15.0, p.text_secondary),
        space().height(20),
    ];
    let Some(known) = known else {
        return head.push(breath::bar(width, 12.0, p.surface_strong, p.surface_strong, breath::row_delay(0))).into();
    };
    let inside = width - 2.0;
    let share = |bytes: u64| inside * (bytes as f64 / known.total as f64) as f32;
    let used = known.used();
    let listed = words::programs(d, data);
    let programs = if data.measured { breakdown(known, listed.iter().copied()).programs.min(used) } else { 0 };
    let (left, right) = (share(programs), share(used - programs));
    let round = |start: bool, end: bool| border::Radius {
        top_left: if start { 5.0 } else { 0.0 },
        bottom_left: if start { 5.0 } else { 0.0 },
        top_right: if end { 5.0 } else { 0.0 },
        bottom_right: if end { 5.0 } else { 0.0 },
    };
    let full = known.free == 0;
    let mut segments = Row::new();
    if left > 0.0 {
        segments = segments.push(bar(left, 10.0, p.text_secondary, round(true, full && right <= 0.0)));
    }
    if right > 0.0 {
        segments = segments.push(bar(right, 10.0, p.control_border, round(left <= 0.0, full)));
    }
    let outline = container(segments).padding(1).width(width).height(12).style(move |_| container::Style {
        border: Border { color: p.control_border, width: 1.0, radius: 6.0.into() },
        ..container::Style::default()
    });
    let low = (known.free as f64) < known.total as f64 * LOW;
    let legend = words::legend(known, &listed, data, c);
    let parts = legend.parts.into_iter().map(|(part, name, value)| {
        let (fill, edge) = match part {
            Part::Programs => (p.text_secondary, Color::TRANSPARENT),
            Part::Other => (p.control_border, Color::TRANSPARENT),
            Part::Free => (Color::TRANSPARENT, if low { p.warning } else { p.control_border }),
        };
        let swatch = container(space()).width(10).height(10).style(move |_| container::Style {
            background: Some(Background::Color(fill)),
            border: Border { color: edge, width: 1.0, radius: 3.0.into() },
            ..container::Style::default()
        });
        // "measuring…" is no figure.
        let value = if part == Part::Programs && !data.measured {
            plain(value, 13.0).color(p.text_muted)
        } else {
            mono_label(value, 13.0, p.text_primary)
        };
        row![swatch, plain(name, 13.0).color(p.text_secondary), value].spacing(8).align_y(Alignment::Center).into()
    });
    let notes = legend.notes.into_iter().map(|w| plain(w, 13.0).color(p.text_muted).into());
    let legend = Row::with_children(parts.chain(notes)).spacing(24).wrap().vertical_spacing(6);
    head.push(outline).push(space().height(12)).push(legend).into()
}

/* ------------------------------------------------------- the four buttons */

/// From this wide the four stand in one row; narrower, two and two.
const FOUR: f32 = 700.0;

fn actions<'a>(c: &Ctx<'a>, width: f32) -> El<'a> {
    let p = c.palette;
    let face = |fill: Color, border: Color| Face { fill, border, ink: p.text_primary };
    let look = SoftLook {
        rest: face(p.bg_panel, p.border_subtle),
        hover: face(p.surface_hover, p.accent_primary),
        press: face(p.surface_strong, p.accent_primary),
        selected: None,
        border_width: 1.0,
        radius: 12.0,
    };
    let per: usize = if width >= FOUR { 4 } else { 2 };
    // A button takes its content's width, so the content says how wide: the
    // tile's share less its padding.
    let inner = (width - 12.0 * (per - 1) as f32) / per as f32 - 28.0;
    // A long word goes onto a second line, and the four stay the same height.
    let tile = |want: Want| -> El<'a> {
        let word = plain(c.t(want.words()), 14.0)
            .font(geist(font::Weight::Medium))
            .wrapping(text::Wrapping::Word)
            .align_x(Alignment::Center)
            .width(Length::Fill);
        let inside = container(word).center_x(inner).center_y(44);
        SoftButton::new(inside, look).padding([10.0, 14.0]).on_press(Msg::Do(want)).into()
    };
    let lines = Want::ALL.chunks(per).map(|four| Row::with_children(four.iter().map(|&w| tile(w))).spacing(12).into());
    Column::with_children(lines).spacing(12).into()
}

/* ---------------------------------------------------- the largest programs */

/// The widths of the name and of the bar.
fn shares(width: f32) -> (f32, f32) {
    let free = (width - 16.0 - SIZE - 32.0).max(0.0);
    (free / 2.4, free * 1.4 / 2.4)
}

fn largest_programs<'a>(d: &'a Dashboard, data: &Data<'a>, c: &Ctx<'a>, width: f32) -> El<'a> {
    let p = c.palette;
    let title = label(c.t("dashboard.largest.heading"), 15.0, p.text_primary).font(geist(font::Weight::Medium));
    let mut more = Row::new().spacing(12).align_y(Alignment::Center);
    let listed = words::programs(d, data);
    if data.measured {
        let n = [("count", prune_core::i18n::count(listed.len()))];
        more = more.push(mono_label(c.ta("dashboard.largest.installedCount", &n), 12.0, p.text_muted));
    }
    let open = Msg::Go(Screen::Applications);
    more = more.push(link(c.t("dashboard.largest.openApplications"), p.text_secondary, open.clone(), p));
    let mut out = column![ends(title, more, 16.0, 4.0), space().height(8)];
    let (name, bar_width) = shares(width);
    if !data.measured {
        out = out.push(hairline(p.border_subtle));
        for i in 0..TOP {
            let ghost = |w: f32, h: f32, fill: Color| breath::bar(w, h, fill, fill, breath::row_delay(i));
            let first = width * (34.0 - i as f32 * 4.0) / 100.0;
            let middle = (width - 16.0 - first - 32.0 - 56.0).max(0.0);
            let line = row![
                ghost(first, 10.0, p.surface_strong),
                ghost(middle, 6.0, p.surface_subtle),
                ghost(56.0, 10.0, p.surface_strong)
            ]
            .spacing(16)
            .align_y(Alignment::Center);
            out = out.push(container(line).padding([0.0, 8.0]).center_y(ROW)).push(hairline(p.border_subtle));
        }
        return out.into();
    }
    let top = largest(listed.iter().copied());
    if top.is_empty() {
        let none = label(words::nothing_listed(&listed, c), 13.0, p.text_secondary);
        out = out.push(container(none).padding([12.0, 0.0]));
    } else {
        out = out.push(hairline(p.border_subtle));
    }
    for (program, bytes, ratio) in top {
        let track = stack![
            bar(bar_width, 6.0, p.surface_strong, 3.0.into()),
            bar(bar_width * ratio, 6.0, p.text_secondary, 3.0.into())
        ];
        let line = row![
            container(plain(measure::fit(&program.name, name, 13.0, false), 13.0)).width(name),
            track,
            container(mono_plain(c.size(bytes), 13.0)).align_right(SIZE),
        ]
        .spacing(16)
        .align_y(Alignment::Center);
        let uninstall = Msg::Uninstall(program.id.clone());
        let press =
            button(container(line).center_y(ROW)).padding([0.0, 8.0]).width(Length::Fill).on_press(uninstall).style(
                move |_, status| button::Style {
                    background: matches!(status, button::Status::Hovered | button::Status::Pressed)
                        .then_some(Background::Color(p.surface_hover)),
                    text_color: p.text_primary,
                    ..button::Style::default()
                },
            );
        out = out.push(press).push(hairline(p.border_subtle));
    }
    let other = words::space_known(d).map_or(0, |s| breakdown(s, listed.iter().copied()).other);
    if other > 0 {
        let size = [("size", c.size(other).into())];
        let said = label(c.ta("dashboard.largest.notInList", &size), 13.0, p.text_secondary);
        let see = link(c.t("dashboard.largest.seeDiskMap"), p.text_primary, Msg::SeeMap, p);
        out = out.push(space().height(12)).push(row![said, see].spacing(4).wrap());
    }
    out.into()
}

/* -------------------------------------------------------------- the cards */

/// `head` beside `buttons`, or over them where there is no room.
fn beside<'a>(head: El<'a>, buttons: Vec<El<'a>>, width: f32) -> El<'a> {
    // `flex-1 basis-[260px]`, in a card with 24 px at each side.
    let buttons = Row::with_children(buttons).spacing(8).align_y(Alignment::Center);
    if width - 50.0 < 560.0 {
        column![head, buttons.wrap().vertical_spacing(8)].spacing(12).into()
    } else {
        row![container(head).width(Length::Fill), buttons].spacing(24).align_y(Alignment::Center).into()
    }
}

fn clean_card<'a>(d: &'a Dashboard, data: &Data<'a>, c: &Ctx<'a>, width: f32) -> El<'a> {
    let p = c.palette;
    let card = words::card(d, data, c);
    let title = label(c.t("dashboardQolV3.clean.title"), 13.0, p.text_secondary).font(geist(font::Weight::Medium));
    let body = column(card.body.into_iter().map(|l| line(l, p))).spacing(4);
    let buttons = card.buttons.into_iter().map(|b| draw_button(b, p)).collect();
    let top = beside(column![title, space().height(8), body].into(), buttons, width);
    let mut out = column![container(top).padding([20.0, 24.0])];
    let (freed, last) = (words::freed(d, c), words::last_clean(d, data.now_ms, c));
    if let Some(freed) = freed {
        let said = container(label(freed, 12.0, p.text_muted)).padding([12.0, 24.0]);
        out = out.push(hairline(p.border_subtle)).push(said);
    }
    if let Some(last) = last {
        let pad = Padding { top: 0.0, right: 24.0, bottom: 12.0, left: 24.0 };
        out = out.push(container(label(last, 12.0, p.text_muted)).padding(pad));
    }
    panel(out, p).padding(1).into()
}

fn waiting_card<'a>(n: usize, c: &Ctx<'a>, width: f32) -> El<'a> {
    let p = c.palette;
    let (title, review) = words::waiting(n, c);
    let title = label(title, 13.0, p.text_primary).font(geist(font::Weight::Medium));
    let button = small(review, Some(Msg::ReviewStartup), p);
    panel(container(beside(title.into(), vec![button], width)).padding([20.0, 24.0]), p).padding(1).into()
}

fn quiet_items<'a>(d: &'a Dashboard, data: &Data<'a>, c: &Ctx<'a>, width: f32) -> El<'a> {
    let p = c.palette;
    let mut out = column![];
    for (i, Quiet { title, lines, button }) in words::quiet(d, data, c).into_iter().enumerate() {
        if i > 0 {
            out = out.push(hairline(p.border_subtle));
        }
        let title = label(title, 13.0, p.text_secondary).font(geist(font::Weight::Medium));
        let mut item = column![title, space().height(8), column(lines.into_iter().map(|l| line(l, p))).spacing(4)];
        // The drive's details belong to the item that opens them.
        let folds = button.as_ref().is_some_and(|b| b.press == Some(Msg::DriveDetails));
        if let Some(b) = button {
            let b = if folds {
                let chevron = icon(if d.drive_open { DOWN } else { RIGHT }, 14.0, p.text_muted);
                let word = plain(b.word, 12.0).font(geist(font::Weight::Medium));
                small_box(row![word, chevron].spacing(8).align_y(Alignment::Center), b.press, p)
            } else {
                draw_button(b, p)
            };
            item = item.push(space().height(12)).push(b);
        }
        out = out.push(container(item).padding([20.0, 24.0]).width(Length::Fill));
        if let Some(disk) = d.disk().filter(|_| folds && d.drive_open) {
            out = out.push(details(d, disk, c, width));
        }
    }
    panel(out, p).padding(1).into()
}

/// The colour a drive's state has.
fn drive_ink(disk: &Disk, p: &Palette) -> Color {
    match (disk.score().map(band), disk.verdict) {
        (Some(Band::Good), _) => p.success,
        (Some(Band::Caution), _) => p.warning,
        (Some(Band::Problem), _) => p.danger,
        (None, Some(Verdict::Healthy)) => p.success,
        (None, _) => p.text_muted,
    }
}

fn details<'a>(d: &'a Dashboard, disk: &'a Disk, c: &Ctx<'a>, width: f32) -> El<'a> {
    let p = c.palette;
    let ink = drive_ink(disk, p);
    let inside: El<'a> = match disk.score() {
        Some(score) => row![
            text(score.to_string()).size(32).line_height(1.0).color(ink).font(geist(font::Weight::Semibold)),
            container(mono_label("/100", 12.0, p.text_secondary)).padding(Padding { bottom: 1.0, ..Padding::ZERO }),
        ]
        .spacing(2)
        .align_y(Alignment::End)
        .into(),
        None => label(words::verdict_word(disk, c), 15.0, ink).font(geist(font::Weight::Medium)).into(),
    };
    // With no score the ring is whole and dim: it measures nothing.
    let (share, seen) = disk.score().map_or((1.0, 0.55), |s| (f32::from(s) / 100.0, 1.0));
    let gauge = stack![
        ring(share, ink.scale_alpha(seen), p.surface_strong),
        container(inside).center_x(gauge::SIZE).center_y(gauge::SIZE)
    ];
    let mut out = column![
        mono_label(c.t("dashboard.systemHealth.driveDetailHeading"), 11.0, p.text_muted),
        space().height(10),
        label(words::made_of(disk), 13.0, p.text_primary),
        space().height(4),
        label(words::more_life(disk, c), 13.0, p.text_secondary),
    ];
    if let Some(b) = words::wear_button(d, disk, c) {
        let mut line = row![draw_button(b, p)].spacing(12).align_y(Alignment::Center);
        if let Some(note) = &d.note {
            line = line.push(label(words::note(note, c), 12.0, p.text_muted));
        }
        out = out.push(space().height(12)).push(line);
    }
    if let Some(smart) = disk.smart.as_ref().filter(|_| !c.folded) {
        let room = width - 50.0 - gauge::SIZE - 24.0;
        let fits = (((room + 24.0) / 144.0).floor() as usize).clamp(1, 8);
        let cell = (room - 24.0 * (fits as f32 - 1.0)) / fits as f32;
        let cells = words::smart(smart, c).into_iter().map(|(name, value, kind)| {
            let ink = match kind {
                Kind::Good => p.success,
                Kind::Bad => p.danger,
                Kind::SmallWarning => p.warning,
                _ => p.text_primary,
            };
            column![label(name, 11.0, p.text_muted), mono_label(value, 13.0, ink)].width(cell).into()
        });
        out = out
            .push(space().height(16))
            .push(hairline(p.border_subtle))
            .push(space().height(16))
            .push(mono_label(c.t("dashboard.smart.header"), 11.0, p.text_muted))
            .push(space().height(10))
            .push(Row::with_children(cells).spacing(24).wrap().vertical_spacing(8));
    }
    if let Some(errors) = words::uncorrected(disk, c) {
        out = out.push(space().height(6)).push(label(errors, 12.5, p.danger_ink));
    }
    let line = row![gauge, out.width(Length::Fill)].spacing(24).align_y(Alignment::Center);
    // The item above has already left room over them.
    container(line).padding(Padding { top: 0.0, right: 24.0, bottom: 24.0, left: 24.0 }).into()
}

/* --------------------------------------------------------- recent activity */

fn activity<'a>(d: &'a Dashboard, data: &Data<'a>, c: &Ctx<'a>) -> El<'a> {
    let p = c.palette;
    let open = !d.activity_folded;
    let title = plain(c.t("dashboard.recentActivity.title"), 13.0).font(geist(font::Weight::Medium));
    let head = row![container(title).width(Length::Fill), icon(if open { DOWN } else { RIGHT }, 14.0, p.text_muted)]
        .align_y(Alignment::Center);
    let head = button(container(head).center_y(28))
        .padding(0)
        .width(Length::Fill)
        .on_press(Msg::Activity)
        .style(move |_, _| button::Style { text_color: p.text_primary, ..button::Style::default() });
    let mut out = column![head];
    if open {
        out = out.push(space().height(16));
        if d.look.history.is_empty() {
            out = out.push(label(c.t("dashboard.recentActivity.empty"), 13.0, p.text_secondary));
        }
        for (i, entry) in d.look.history.iter().enumerate() {
            if i > 0 {
                out = out.push(hairline(p.border_subtle));
            }
            let when = entry.at.map(|at| ago(c.catalog.code(), at, data.now_ms)).unwrap_or_default();
            let names = column![label(&*entry.name, 13.0, p.text_primary), mono_label(when, 11.0, p.text_muted)];
            let line = row![names.width(Length::Fill), mono_label(words::entry_size(entry, c), 12.0, p.text_secondary)]
                .spacing(16)
                .align_y(Alignment::Center);
            out = out.push(container(line).padding([10.0, 0.0]));
        }
        if !d.look.history.is_empty() {
            let all = c.t("uninstallerV3.history.viewAll");
            let all = crate::applications::widgets::ghost(all, 13.0, true, Some(Msg::OpenHistory), p);
            out = out.push(space().height(12)).push(all);
        }
    }
    panel(out, p).padding(25).into()
}
