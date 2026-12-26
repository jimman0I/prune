//! The screen: the time played in all and whose it was, three figures, then a
//! wall of posters in the order chosen.
use iced::widget::{Column, column, container, image, responsive, row, space, stack, text, text_input};
use iced::{Alignment, Background, Border, Color, ContentFit, Element, Length, Padding, font};
use prune_core::games::Game;
use prune_core::riot_hours::Riot;

use super::state::{Games, Msg, minutes_typed};
use super::words;
use crate::applications::view::{PAGE_PAD_X, chip, page_padding};
use crate::applications::widgets::{BadgeKind, badge, ghost};
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts;
use crate::disk_map::Ctx;
use crate::measure;
use crate::reading::reading;
use crate::screen::geist;
use crate::soft::{Face, Look, SoftButton};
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
    if let Some(game) = s.open_game() {
        return details(s, &c, game, room);
    }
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
    let launcher = container(badge(game.launcher.name(), BadgeKind::Neutral, p)).style(block(p.bg_panel, 6.0));
    let marked =
        stack![art(s, p, game, wide), container(launcher).padding(8).width(wide).height(tall).align_bottom(tall)];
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
    // The art, the name and the figures are one press; Uninstall is its own.
    let opens = column![marked, line(name.into(), 18.0), line(facts.into(), WORDS - 18.0)].spacing(6);
    let face = |border: Color| Face { fill: Color::TRANSPARENT, border, ink: p.text_primary };
    let look = Look {
        rest: face(Color::TRANSPARENT),
        hover: face(p.border_hover),
        press: face(p.accent_primary),
        selected: None,
        border_width: 1.0,
        radius: 10.0,
    };
    let opens = SoftButton::new(opens, look).on_press(Msg::Open(game.launcher, game.id.clone()));
    column![opens, action].spacing(6).width(wide).into()
}

fn art<'a>(s: &'a Games, p: &'static Palette, game: &Game, wide: f32) -> Element<'a, Msg> {
    let tall = (wide * 1.5).floor();
    match s.posters.get(&game.id) {
        Some(handle) => image(handle.clone()).width(wide).height(tall).content_fit(ContentFit::Cover).into(),
        None => {
            let letters = label(initials(&game.name), 30.0, p.text_muted).font(geist(font::Weight::Semibold));
            container(letters).center_x(wide).center_y(tall).style(card(p)).into()
        }
    }
}

/// Figures side by side are no narrower than this.
const FIGURE_MIN: f32 = 190.0;
/// The poster on a game's own page.
const COVER: f32 = 220.0;

/// One game: its art, and everything known about it.
fn details<'a>(s: &'a Games, c: &Ctx<'a>, game: &'a Game, room: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let back = ghost(c.t("features.back"), 12.5, false, Some(Msg::Back), p);
    let title = text(game.name.clone())
        .size(30)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let launcher = badge(game.launcher.name(), BadgeKind::Neutral, p);
    let mut about = column![title, launcher].spacing(10);
    let beside = room >= COVER + 24.0 + 2.0 * FIGURE_MIN;
    let width = if beside { room - COVER - 24.0 } else { room };
    let columns = (((width + 12.0) / (FIGURE_MIN + 12.0)).floor() as usize).clamp(1, 3);
    let wide = ((width - 12.0 * (columns - 1) as f32) / columns as f32).floor();
    let mut figures = Column::new().spacing(12);
    for line in words::details(s, game, c).chunks(columns) {
        let tiles = line.iter().map(|(name, value)| {
            let value = label(value.clone(), 22.0, p.text_primary).font(geist(font::Weight::Semibold));
            let inside = column![label(name.clone(), 12.0, p.text_muted), value].spacing(6);
            container(inside).padding([14, 20]).width(wide).style(card(p)).into()
        });
        figures = figures.push(row(tiles).spacing(12));
    }
    about = about.push(space().height(6)).push(figures);
    if let Some(words) = words::no_time(game, c) {
        about = about.push(reading(label(words, 13.0, p.text_secondary), 640.0));
    }
    if let Some(riot) = game.riot {
        about = about.push(hours_card(s, c, riot, width));
    }
    if let Some(folder) = &game.folder {
        let folder = label(folder.clone(), 12.0, p.text_muted).wrapping(text::Wrapping::WordOrGlyph);
        about = about.push(column![label(c.t("games.folder"), 12.0, p.text_muted), folder].spacing(4));
    }
    about = about.push(match &game.program {
        Some(program) => {
            let press = Some(Msg::Uninstall(program.clone()));
            ghost(c.t("applications.uninstall"), 12.5, true, press, p)
        }
        None => label(words::elsewhere(game, c), 12.5, p.text_muted).into(),
    });
    let cover = art(s, p, game, COVER);
    let both: Element<'a, Msg> = if beside {
        row![cover, about.width(width)].spacing(24).into()
    } else {
        column![cover, about].spacing(24).into()
    };
    column![back, space().height(16), both].into()
}

/// Where the total from before Prune is typed, once, and what the figure is
/// made of.
fn hours_card<'a>(s: &'a Games, c: &Ctx<'a>, riot: Riot, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let title = label(c.t("games.hoursBefore"), 13.5, p.text_primary).font(geist(font::Weight::Semibold));
    let explain = reading(label(c.t("games.hoursExplain"), 12.5, p.text_secondary), 560.0);
    let save = minutes_typed(&s.typed).map(|_| Msg::SaveHours(riot));
    let field = text_input(&c.t("games.hoursField"), &s.typed)
        .on_input(Msg::TypeHours)
        .on_submit(Msg::SaveHours(riot))
        .padding(Padding { top: 8.0, right: 12.0, bottom: 8.0, left: 12.0 })
        .size(13)
        .width(200)
        .font(geist(font::Weight::Normal))
        .style(move |_, status| {
            let focused = matches!(status, text_input::Status::Focused { .. });
            text_input::Style {
                background: Background::Color(p.bg_panel),
                border: Border {
                    color: if focused { p.accent_primary } else { p.border_subtle },
                    width: 1.0,
                    radius: 10.0.into(),
                },
                icon: p.text_muted,
                placeholder: p.text_muted,
                value: p.text_primary,
                selection: p.accent_primary_soft,
            }
        });
    let entry = row![field, ghost(c.t("games.hoursSave"), 12.5, false, save, p)].spacing(10).align_y(Alignment::Center);
    let mut inside = column![title, explain, entry].spacing(10);
    for line in words::hours_lines(s, riot, c) {
        inside = inside.push(label(line, 12.0, p.text_muted));
    }
    container(inside).padding([16, 20]).width(width).style(card(p)).into()
}
