//! The editor Edit layout opens in the strip: each thing of the screen on a
//! line, to move, halve or hide. The page under it changes as it is used.

use iced::widget::{Column, column, container, row, scrollable, space};
use iced::{Alignment, Background, Border, Color, Element, Length, font};
use prune_core::i18n::Catalog;
use prune_core::settings::Settings;

use crate::access::Item;
use crate::applications::widgets::{icon, plain};
use crate::dashboard::page::{small, small_primary};
use crate::guide::Msg;
use crate::layout::{self, Part, Sizing};
use crate::screen::{Screen, geist};
use crate::settings::switch::switch;
use crate::soft::{Face, Look, SoftButton, mix};
use crate::theme::Palette;

pub(crate) const ARROW_UP: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 14l6-6 6 6"/></svg>"##;
pub(crate) const ARROW_DOWN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 10l6 6 6-6"/></svg>"##;
/// Past this the list scrolls, so the page under it stays in sight.
const TALLEST: f32 = 264.0;
const WIDTH: f32 = 560.0;

/// One thing of a screen as the editor shows it.
struct Line {
    name: String,
    shown: bool,
    /// The switch: groups have none, as what is ticked in one still counts.
    show: Option<Msg>,
    half: Option<(bool, Msg)>,
    /// A panel that can be made small or large: its id and how it is.
    size: Option<(&'static str, Sizing)>,
    up: Option<Msg>,
    down: Option<Msg>,
}

/// The groups on screen, as they are ordered: each one's id and its name.
pub type Groups = [(String, String)];

const SIZES: [(Sizing, &str); 3] =
    [(Sizing::Small, "layout.small"), (Sizing::Medium, "layout.medium"), (Sizing::Large, "layout.large")];

/// Each kind of thing `screen` has, under its name. Simple leaves out what it
/// does not draw on the Disk Map.
fn parts(
    settings: &Settings,
    screen: Screen,
    groups: &Groups,
    simple: bool,
    catalog: &Catalog,
) -> Vec<(String, Vec<Line>)> {
    let word = |key: &str| catalog.t(key, &[]);
    let drawn = |id: &str| {
        !(simple && screen == Screen::DiskMap)
            || !matches!(id, "types" | "allocated" | "items" | "files" | "folders" | "modified")
    };
    let kinds = [(Part::Cards, "layout.cards"), (Part::Columns, "layout.columns")];
    let mut out: Vec<(String, Vec<Line>)> = kinds
        .into_iter()
        .filter_map(|(part, heading)| {
            let mut all = layout::arranged(settings, screen, part);
            all.retain(|placed| drawn(placed.piece.id));
            let last = all.len().checked_sub(1)?;
            let lines = all.iter().enumerate().map(|(at, placed)| {
                let id = placed.piece.id;
                let halves = screen == Screen::Dashboard && part == Part::Cards;
                Line {
                    name: if placed.piece.name.contains('.') {
                        word(placed.piece.name)
                    } else {
                        placed.piece.name.to_owned()
                    },
                    shown: !placed.hidden,
                    show: Some(Msg::Show(part, id)),
                    half: halves.then_some((placed.half, Msg::Half(id))),
                    size: (part == Part::Cards && layout::sizable(screen, id)).then_some((id, placed.size)),
                    up: (at > 0).then_some(Msg::Shift(part, id, -1)),
                    down: (at < last).then_some(Msg::Shift(part, id, 1)),
                }
            });
            Some((word(heading), lines.collect()))
        })
        .collect();
    if let Some(last) = groups.len().checked_sub(1) {
        // No switch: what is ticked in a group that was hidden would still be
        // cleaned.
        let lines = groups.iter().enumerate().map(|(at, (_, name))| Line {
            name: name.clone(),
            shown: true,
            show: None,
            half: None,
            size: None,
            up: (at > 0).then_some(Msg::ShiftGroup(at, -1)),
            down: (at < last).then_some(Msg::ShiftGroup(at, 1)),
        });
        out.push((word("layout.groups"), lines.collect()));
    }
    out
}

fn move_word(catalog: &Catalog, up: bool, name: &str) -> String {
    let key = if up { "settings.sidebarTabs.up" } else { "settings.sidebarTabs.down" };
    format!("{}: {name}", catalog.t(key, &[]))
}

/// The editor for a screen reader.
pub fn access(settings: &Settings, screen: Screen, groups: &Groups, simple: bool, catalog: &Catalog) -> Vec<Item<Msg>> {
    let mut out = Vec::new();
    for (heading, lines) in parts(settings, screen, groups, simple, catalog) {
        let mut items = Vec::new();
        for line in lines {
            if let Some(show) = line.show {
                items.push(Item::check(line.name.clone(), line.shown.into(), Some(show)));
            }
            if let Some((on, msg)) = line.half {
                let name = format!("{}: {}", catalog.t("layout.half", &[]), line.name);
                items.push(Item::check(name, on.into(), Some(msg)));
            }
            if let Some((id, now)) = line.size {
                items.extend(SIZES.map(|(size, key)| {
                    let name = format!("{}: {}", line.name, catalog.t(key, &[]));
                    Item::radio(name, size == now, Some(Msg::Size(id, size)))
                }));
            }
            items.push(Item::button(move_word(catalog, true, &line.name), line.up));
            items.push(Item::button(move_word(catalog, false, &line.name), line.down));
        }
        out.push(Item::group(heading, items));
    }
    let reset = layout::changed(settings, screen).then_some(Msg::Reset);
    out.push(Item::button(catalog.t("layout.reset", &[]), reset));
    out.push(Item::button(catalog.t("layout.done", &[]), Some(Msg::Arrange)));
    out
}

fn line<'a>(line: Line, half: &str, sizes: &[(Sizing, String)], p: &'static Palette) -> Element<'a, Msg> {
    let face = |fill: Color, ink: Color| Face { fill, border: Color::TRANSPARENT, ink };
    let quiet = Look {
        rest: face(Color::TRANSPARENT, p.text_secondary),
        hover: face(p.surface_hover, p.text_primary),
        press: face(p.surface_strong, p.text_primary),
        selected: Some(face(p.accent_primary_soft, p.accent_primary)),
        border_width: 0.0,
        radius: 8.0,
    };
    let ink = if line.shown { p.text_primary } else { p.text_muted };
    let name = plain(line.name, 13.0).color(ink).width(Length::Fill);
    let mut all = row![name].spacing(10).align_y(Alignment::Center);
    if let Some((on, msg)) = line.half {
        let word = plain(half.to_owned(), 12.0).font(geist(font::Weight::Medium));
        all = all.push(SoftButton::new(word, quiet).padding([6.0, 10.0]).selected(on).on_press(msg));
    }
    if let Some((id, now)) = line.size {
        let mut three = row![].spacing(2);
        for (size, word) in sizes {
            let word = plain(word.clone(), 12.0).font(geist(font::Weight::Medium));
            let chip = SoftButton::new(word, quiet).padding([6.0, 8.0]).selected(*size == now);
            three = three.push(chip.on_press(Msg::Size(id, *size)));
        }
        all = all.push(three);
    }
    for (arrow, msg) in [(ARROW_UP, line.up), (ARROW_DOWN, line.down)] {
        let ink = if msg.is_some() { p.text_secondary } else { mix(p.bg_base, p.text_muted, 0.4) };
        let drawn = container(icon(arrow, 14.0, ink)).center_x(28).center_y(28);
        all = all.push(SoftButton::new(drawn, quiet).padding([0.0, 0.0]).on_press_maybe(msg));
    }
    all = match line.show {
        Some(msg) => all.push(switch(line.shown, Some(msg), p)),
        None => all,
    };
    all.into()
}

pub fn view<'a>(
    settings: &Settings,
    screen: Screen,
    groups: &Groups,
    simple: bool,
    catalog: &Catalog,
    p: &'static Palette,
) -> Element<'a, Msg> {
    let half = catalog.t("layout.half", &[]);
    let sizes = SIZES.map(|(size, key)| (size, catalog.t(key, &[])));
    let mut list = Column::new().spacing(2);
    for (heading, lines) in parts(settings, screen, groups, simple, catalog) {
        let heading = plain(heading, 12.0).color(p.text_muted).font(geist(font::Weight::Medium));
        list = list.push(container(heading).padding([4.0, 0.0]));
        list = list.extend(lines.into_iter().map(|l| line(l, &half, &sizes, p)));
    }
    // Room for the scrollbar beside the switches.
    let list = scrollable(container(list).padding(iced::Padding { right: 16.0, ..iced::Padding::ZERO }));
    let reset = layout::changed(settings, screen).then_some(Msg::Reset);
    let ends = row![
        space().width(Length::Fill),
        small(catalog.t("layout.reset", &[]), reset, p),
        small_primary(catalog.t("layout.done", &[]), Some(Msg::Arrange), p),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let inside = column![container(list).max_height(TALLEST), ends].spacing(10);
    let panel =
        container(inside).width(Length::Fill).max_width(WIDTH).padding([12, 16]).style(move |_| container::Style {
            background: Some(Background::Color(p.bg_panel)),
            border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        });
    // Under its button, at the strip's end.
    // Opaque: a press on the panel does not reach the page under it.
    row![space().width(Length::Fill), iced::widget::opaque(panel)].into()
}
