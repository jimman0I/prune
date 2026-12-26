//! The screen: the time played in all and whose it was, three figures, then a
//! wall of posters in the order chosen.
use iced::widget::{Column, column, container, image, responsive, row, space, stack, text};
use iced::{Alignment, Background, Border, Color, ContentFit, Element, Length, font};
use prune_core::games::Game;

use super::state::{Games, Msg};
use super::words;
use crate::applications::view::{PAGE_PAD_X, chip, page_padding};
use crate::applications::widgets::{BadgeKind, badge, ghost};
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts;
use crate::disk_map::Ctx;
use crate::measure;
use crate::reading::reading;
use crate::screen::geist;
use crate::theme::Palette;
use crate::uninstall::view::label;

pub const PAGE_ID: &str = "games-page";

/// A poster is never drawn wider than this.
const POSTER_MAX: f32 = 176.0;
const GAP: f32 = 16.0;
/// The name's one line and the two of facts, so that every button lines up.
const WORDS: f32 = 54.0;
/// The accent for the most played, then fainter down the list.
const SHADES: [f32; 5] = [1.0, 0.72, 0.52, 0.36, 0.24];

pub fn view<'a>(s: &'a Games, c: Ctx<'a>) -> Element<'a, Msg> {
    responsive(move |size| {
        let room = (size.width - 2.0 * PAGE_PAD_X).max(2.0 * POSTER_MAX);
        let page = container(body(s, Ctx { ..c }, room)).padding(page_padding());
        parts::scroll(page.width(Length::Fill), c.palette).id(PAGE_ID).height(Length::Fill).into()
    })
    .into()
}

fn body<'a>(s: &'a Games, c: Ctx<'a>, room: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let title = text(c.t("nav.games"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let about = reading(label(c.t("games.subtitle"), 13.0, p.text_secondary), 780.0);
    let again = ghost(c.t("brokenShortcuts.refresh"), 12.5, false, Some(Msg::Refresh), p);
    let mut out = column![ends(title, again, 16.0, 8.0), space().height(8), about, space().height(24)];
    // With games on the shelf the figures say how many; else this says why not.
    if s.shelf.is_empty() || s.error.is_some() {
        let ink = if s.error.is_some() { p.danger_ink } else { p.text_secondary };
        out = out.push(label(words::news(s, &c), 13.0, ink));
    }
    if s.shelf.is_empty() {
        return out.into();
    }
    if words::total_minutes(s) > 0 {
        out = out.push(total(s, &c)).push(space().height(12));
    }
    out = out.push(figures(s, &c));
    let orders = words::ORDERS.iter().map(|(order, key)| chip(c.t(key), s.order == *order, Msg::Sort(*order), p));
    out = out.push(space().height(20)).push(row(orders).spacing(8).wrap());
    out.push(space().height(16)).push(wall(s, &c, room)).into()
}

fn card(p: &'static Palette) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(p.bg_panel)),
        border: Border { color: p.border_subtle, width: 1.0, radius: 14.0.into() },
        ..container::Style::default()
    }
}

fn block<'a>(colour: Color, radius: f32) -> impl Fn(&iced::Theme) -> container::Style + 'a {
    move |_| container::Style {
        background: Some(Background::Color(colour)),
        border: Border { radius: radius.into(), ..Border::default() },
        ..container::Style::default()
    }
}

/// The time played in all, and whose it was.
fn total<'a>(s: &'a Games, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let figure = text(words::duration(words::total_minutes(s), c))
        .size(48)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let split = words::split(s, c);
    let all = words::total_minutes(s).max(1);
    // Five have a shade; what comes after them is the rest, in grey.
    let shade = |i: usize| SHADES.get(i).map_or(p.surface_hover, |a| Color { a: *a, ..p.accent_primary });
    let mut bar = row![].spacing(2);
    let mut legend = row![].spacing(16);
    for (i, (name, minutes, of)) in split.iter().enumerate() {
        let part = u16::try_from((minutes * 1000 / all).max(1)).unwrap_or(1000);
        bar = bar.push(container(space()).width(Length::FillPortion(part)).height(8).style(block(shade(i), 3.0)));
        let dot = container(space()).width(8).height(8).style(block(shade(i), 4.0));
        let entry = row![
            dot,
            label(name.clone(), 12.0, p.text_secondary),
            label(format!("{of}%"), 12.0, p.text_primary).font(geist(font::Weight::Semibold)),
        ];
        legend = legend.push(entry.spacing(6).align_y(Alignment::Center));
    }
    let inside = column![
        label(c.t("games.totalTime"), 12.0, p.text_muted),
        space().height(8),
        figure,
        space().height(20),
        bar,
        space().height(12),
        legend.wrap(),
    ];
    container(inside).padding(20).width(Length::Fill).style(card(p)).into()
}

fn figures<'a>(s: &'a Games, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let one = |name: String, value: String| {
        let value = label(value, 22.0, p.text_primary).font(geist(font::Weight::Semibold));
        let inside = column![label(name, 12.0, p.text_muted), value].spacing(6);
        container(inside).padding([14, 20]).width(Length::Fill).style(card(p))
    };
    row![
        one(c.t("nav.games"), s.shelf.len().to_string()),
        one(c.t("games.sortSize"), words::size(s, c)),
        one(c.t("games.statLeft"), words::left(s, c)),
    ]
    .spacing(12)
    .into()
}

fn wall<'a>(s: &'a Games, c: &Ctx<'a>, room: f32) -> Element<'a, Msg> {
    let columns = (((room + GAP) / (POSTER_MAX + GAP)).ceil() as usize).max(2);
    let wide = ((room - GAP * (columns - 1) as f32) / columns as f32).floor();
    let mut rows = Column::new().spacing(24);
    for line in s.shelf.chunks(columns) {
        let mut posters: Vec<Element<'a, Msg>> = line.iter().map(|g| poster(s, c, g, wide)).collect();
        // Empty places keep the last row's posters as wide as the others.
        while posters.len() < columns {
            posters.push(space().width(wide).into());
        }
        rows = rows.push(row(posters).spacing(GAP));
    }
    rows.into()
}

/// For a game with no art: its first letters.
fn initials(name: &str) -> String {
    let words = name.split_whitespace().filter_map(|w| w.chars().find(|c| c.is_alphanumeric()));
    words.take(2).flat_map(char::to_uppercase).collect()
}

fn poster<'a>(s: &'a Games, c: &Ctx<'a>, game: &'a Game, wide: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let tall = (wide * 1.5).floor();
    let art: Element<'a, Msg> = match s.posters.get(&game.id) {
        Some(handle) => image(handle.clone()).width(wide).height(tall).content_fit(ContentFit::Cover).into(),
        None => {
            let letters = label(initials(&game.name), 30.0, p.text_muted).font(geist(font::Weight::Semibold));
            container(letters).center_x(wide).center_y(tall).style(card(p)).into()
        }
    };
    let launcher = container(badge(game.launcher.name(), BadgeKind::Neutral, p)).style(block(p.bg_panel, 6.0));
    let marked = stack![art, container(launcher).padding(8).width(wide).height(tall).align_bottom(tall)];
    let line = |words: Element<'a, Msg>, high: f32| container(words).width(wide).height(high).clip(true);
    let name = label(measure::fit(&game.name, wide, 13.0, false), 13.0, p.text_primary)
        .font(geist(font::Weight::Medium))
        .wrapping(text::Wrapping::None);
    let (much, when) = words::lines(game, c);
    let facts = column![label(much, 11.5, p.text_muted), label(when, 11.5, p.text_muted)].spacing(2);
    let action: Element<'a, Msg> = match &game.program {
        Some(program) => {
            let press = Some(Msg::Uninstall(program.clone()));
            ghost(c.t("applications.uninstall"), 12.0, true, press, p)
        }
        None => label(words::elsewhere(game, c), 11.5, p.text_muted).into(),
    };
    column![marked, line(name.into(), 18.0), line(facts.into(), WORDS - 18.0), action].spacing(6).width(wide).into()
}
