//! The screen: popular apps in a grid to pick from, or what a search or a
//! saved list found; each with its publisher before it is installed.
use crate::density;
use iced::widget::{button, column, container, responsive, row, space, svg, text, text_input};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, font};
use prune_core::popular::{App, Category};

use super::icons;
use super::state::{Installer, Kind, Msg, Row, Status};
use super::words;
use crate::applications::view::{PAGE_PAD_X, chip, page_padding};
use crate::applications::widgets::{BadgeKind, badge, checkbox, ghost, recommended_button, recommended_mark};
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts::{self, hairline};
use crate::disk_map::Ctx;
use crate::measure;
use crate::reading::reading;
use crate::screen::{geist, mono};
use crate::theme::Palette;
use crate::uninstall::view::{label, primary};

pub const PAGE_ID: &str = "installer-page";
pub const UPDATES_ID: &str = "updates-page";
pub const SEARCH_ID: &str = "installer-search";

pub fn view<'a>(s: &'a Installer, c: Ctx<'a>) -> Element<'a, Msg> {
    let id = match s.kind {
        Kind::Install => PAGE_ID,
        Kind::Update => UPDATES_ID,
    };
    // The grid has as many columns as the width holds.
    responsive(move |size| {
        let room = (size.width - 2.0 * PAGE_PAD_X).max(TILE);
        let page = container(body(s, Ctx { ..c }, room)).padding(page_padding());
        parts::scroll(page.width(Length::Fill), c.palette).id(id).height(Length::Fill).into()
    })
    .into()
}

fn body<'a>(s: &'a Installer, c: Ctx<'a>, room: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let (name, line) = match s.kind {
        Kind::Install => ("nav.installer", "installer.subtitle"),
        Kind::Update => ("nav.updates", "updates.subtitle"),
    };
    let title = text(c.t(name))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let about = reading(label(c.t(line), 13.0, p.text_secondary), 780.0);
    let mut out = column![title, space().height(8), about, space().height(24)];
    if let Some(why) = &s.problem {
        let why = c.ta("installer.error", &[("error", prune_core::i18n::FluentValue::from(why.clone()))]);
        out = out.push(label(why, 12.5, p.danger_ink)).push(space().height(12));
    }
    out = out.push(tools(s, &c)).push(space().height(16));
    if s.browsing() {
        return out.push(popular(s, &c, room)).into();
    }
    let news = label(words::news(s, &c), 13.0, p.text_secondary);
    match s.kind {
        Kind::Install => {
            let back = (!s.installing()).then_some(Msg::Back);
            let back = ghost(c.t("features.back"), 12.5, false, back, p);
            out = out.push(row![back, news].spacing(12).align_y(Alignment::Center));
        }
        Kind::Update => out = out.push(news),
    }
    if !s.rows.is_empty() {
        out = out.push(space().height(12)).push(actions(s, &c)).push(space().height(12)).push(list(s, &c));
    }
    out.into()
}

/// The narrowest a tile gets before there is one column fewer.
const TILE: f32 = 240.0;
const GAP: f32 = 10.0;

/// What is chosen, then the popular apps under their categories. With an
/// install run to read, its list is there instead.
fn popular<'a>(s: &'a Installer, c: &Ctx<'a>, room: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let mut out = column![];
    if s.winget == Some(false) {
        out = out.push(label(words::news(s, c), 13.0, p.text_secondary)).push(space().height(12));
    }
    if s.ran() {
        let back = (!s.installing()).then_some(Msg::Back);
        let back = ghost(c.t("features.back"), 12.5, false, back, p);
        return out
            .push(back)
            .push(space().height(12))
            .push(actions(s, c))
            .push(space().height(12))
            .push(list(s, c))
            .into();
    }
    // Always there, so that the first pick does not move the apps under it.
    out = out.push(actions(s, c)).push(space().height(12));
    // The question comes with the list it is about.
    if s.asking {
        return out.push(list(s, c)).into();
    }
    let mut chips = row![chip(c.t("applications.filters.all"), s.category.is_none(), Msg::Category(None), p)];
    for one in Category::ALL {
        let on = s.category == Some(one);
        chips = chips.push(chip(c.t(one.key()), on, Msg::Category(Some(one)), p));
    }
    out = out.push(chips.spacing(4).wrap());
    let columns = (((room + GAP) / (TILE + GAP)) as usize).max(1);
    let wide = (room - GAP * (columns - 1) as f32) / columns as f32;
    let mut any = false;
    for category in Category::ALL {
        let (apps, fold) = s.shown(category);
        if apps.is_empty() {
            continue;
        }
        any = true;
        let head = label(c.t(category.key()), 14.0, p.text_primary).font(geist(font::Weight::Semibold));
        out = out.push(space().height(20)).push(head).push(space().height(10));
        let mut grid = column![].spacing(GAP);
        for line in apps.chunks(columns) {
            let mut across = row![].spacing(GAP);
            for app in line {
                across = across.push(tile(s, c, app, wide));
            }
            grid = grid.push(across);
        }
        out = out.push(grid);
        if let Some(fold) = fold {
            let more = ghost(words::fold(fold, c), 12.0, false, Some(Msg::Unfold(category)), p);
            out = out.push(space().height(8)).push(more);
        }
    }
    if !any {
        out = out.push(space().height(20)).push(label(c.t("installer.none"), 13.0, p.text_secondary));
    }
    out.into()
}

/// One app: its initial, its name and, once picked, who publishes it.
fn tile<'a>(s: &'a Installer, c: &Ctx<'a>, app: &'static App, wide: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let package = app.package();
    let row_of = s.rows.iter().find(|r| r.package.id == app.id && r.picked);
    let on = row_of.is_some();
    let mark = mark(app, p);
    // The mark, the padding and the gap are not room for words.
    let room = wide - 32.0 - 24.0 - 10.0;
    let name = label(measure::fit(app.name, room, 13.0, false), 13.0, p.text_primary).font(geist(font::Weight::Medium));
    let mut words_side = column![name].spacing(2);
    if let Some(one) = row_of {
        let facts = words::status(one, c).unwrap_or_else(|| words::facts(one, c));
        words_side = words_side.push(label(measure::fit(&facts, room, 11.0, false), 11.0, p.text_secondary));
    }
    let inside = row![mark, words_side].spacing(10).align_y(Alignment::Center);
    let press = s.ready().then_some(Msg::Pick(package));
    button(container(inside).center_y(Length::Fill).clip(true))
        .padding([0, 12])
        .width(wide)
        .height(density::row(56.0))
        .on_press_maybe(press)
        .style(move |_, status| {
            let over = matches!(status, button::Status::Hovered | button::Status::Pressed);
            let fill = match (on, over) {
                (true, _) => p.accent_primary_soft,
                (false, true) => p.surface_hover,
                (false, false) => p.glass_bg,
            };
            button::Style {
                background: Some(Background::Color(fill)),
                text_color: p.text_primary,
                border: Border {
                    color: if on { p.accent_primary } else { p.glass_border },
                    width: 1.0,
                    radius: 12.0.into(),
                },
                ..button::Style::default()
            }
        })
        .into()
}

/// The app's own logo on a plate that both themes can carry, or its first
/// letter where there is none.
fn mark<'a>(app: &App, p: &'static Palette) -> Element<'a, Msg> {
    let (inside, plate): (Element<'a, Msg>, Color) = match icons::of(app.id) {
        Some(icon) => {
            // Logos are drawn for light paper: a near-white plate shows every
            // one of them, where a dark panel loses the black ones.
            let ink = icon.one_colour.then_some(Color::from_rgb8(0x1f, 0x29, 0x33));
            let picture = svg(icon.handle.clone()).width(22).height(22).style(move |_, _| svg::Style { color: ink });
            (picture.into(), Color::from_rgb8(0xf2, 0xf4, 0xf5))
        }
        None => {
            let initial = app.name.chars().take(1).collect::<String>();
            let letter = label(initial, 15.0, p.accent_primary).font(geist(font::Weight::Semibold));
            (letter.into(), Color { a: 0.14, ..p.accent_primary })
        }
    };
    container(inside)
        .center_x(32)
        .center_y(32)
        .style(move |_| container::Style {
            background: Some(Background::Color(plate)),
            border: Border { radius: 9.0.into(), ..Border::default() },
            ..container::Style::default()
        })
        .into()
}

/// The search field with its button, then the saved lists.
fn tools<'a>(s: &'a Installer, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let ready = s.ready();
    if s.kind == Kind::Update {
        let check = (ready && !s.searching).then_some(Msg::Check);
        return row![ghost(c.t("updates.check"), 12.5, true, check, p)].into();
    }
    let field = text_input(&c.t("installer.search"), &s.query)
        .id(SEARCH_ID)
        // It filters Prune's own list too, which needs no winget.
        .on_input_maybe((!s.installing()).then_some(Msg::Query as fn(String) -> Msg))
        .on_submit(Msg::Search)
        .padding(Padding { top: 9.0, right: 14.0, bottom: 9.0, left: 14.0 })
        .size(13)
        .font(geist(font::Weight::Normal))
        .style(move |_, status| {
            let focused = matches!(status, text_input::Status::Focused { .. });
            text_input::Style {
                background: Background::Color(p.bg_panel),
                border: Border {
                    color: if focused { p.accent_primary } else { p.border_subtle },
                    width: 1.0,
                    radius: 12.0.into(),
                },
                icon: p.text_muted,
                placeholder: p.text_muted,
                value: p.text_primary,
                selection: p.accent_primary_soft,
            }
        });
    let find = (ready && !s.query.trim().is_empty()).then_some(Msg::Search);
    let search = row![container(field).max_width(420), ghost(c.t("installer.find"), 12.5, true, find, p)]
        .spacing(8)
        .align_y(Alignment::Center);
    let file = |word: &str, msg| ghost(c.t(word), 12.5, false, (ready && !s.filing).then_some(msg), p);
    let mut lists = row![file("installer.open", Msg::Open)].spacing(8);
    if !c.folded {
        lists = lists.push(file("installer.save", Msg::Save));
    }
    // Held to the field and its button: a row with a field in it takes the
    // whole line otherwise, and the lists go under it.
    ends(container(search).max_width(520), lists, 16.0, 8.0)
}

/// Tick all and Install; the question before installing; or Stop.
fn actions<'a>(s: &'a Installer, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    if s.installing() {
        let waiting = s.rows.iter().any(|r| r.status == Status::Waiting);
        let stop = ghost(c.t("installer.stop"), 12.5, false, waiting.then_some(Msg::Stop), p);
        return row![stop].into();
    }
    if s.asking {
        let question = label(words::ask(s, c), 13.0, p.text_primary);
        let buttons = row![
            ghost(c.t("installer.cancel"), 12.5, false, Some(Msg::Cancel), p),
            primary(words::install(s, c), Some(Msg::Install), p),
        ]
        .spacing(8)
        .align_y(Alignment::Center);
        return panel(ends(question, buttons, 16.0, 8.0), p).padding([12, 16]).into();
    }
    let free = s.rows.iter().any(|r| r.tickable() && !r.ticked);
    let all = match s.browsing() {
        true => {
            let chosen = s.rows.iter().any(|r| r.picked).then_some(Msg::Clear);
            ghost(c.t("applications.clearSelection"), 12.5, false, chosen, p)
        }
        false => ghost(c.t("installer.tickAll"), 12.5, false, free.then_some(Msg::TickAll), p),
    };
    let go = (s.ready() && s.chosen() > 0).then_some(Msg::Ask);
    let advised = s.advice().map(|on| recommended_button(c.t("guide.recommended"), on.then_some(Msg::Recommended), p));
    let picks = row![].push(advised).push(all).spacing(8).align_y(Alignment::Center);
    ends(picks, primary(words::install(s, c), go, p), 16.0, 8.0)
}

fn list<'a>(s: &'a Installer, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let mut rows = column![];
    for (i, one) in s.rows.iter().enumerate() {
        if i > 0 {
            rows = rows.push(hairline(p.border_subtle));
        }
        rows = rows.push(entry(s, c, one));
    }
    panel(rows, p).into()
}

fn entry<'a>(s: &'a Installer, c: &Ctx<'a>, one: &'a Row) -> Element<'a, Msg> {
    let p = c.palette;
    let tick = checkbox(one.ticked, one.tickable() && !s.installing(), Msg::Tick(one.package.clone()), p);
    let name = label(one.package.name.as_str(), 13.5, p.text_primary).font(geist(font::Weight::Medium));
    let suggested = one.recommended().then(|| recommended_mark(c.t("guide.recommended"), p));
    let top = row![name, badge(one.package.source.name(), BadgeKind::Neutral, p)].push(suggested);
    let top = top.spacing(8).align_y(Alignment::Center);
    let facts = label(words::facts(one, c), 12.0, p.text_secondary);
    let mut words_side = column![top, facts].spacing(4);
    // A saved list has no names, so the name is the id already.
    if !c.folded && one.package.name != one.package.id {
        let id = label(one.package.id.as_str(), 11.0, p.text_muted).font(mono(font::Weight::Normal));
        words_side = words_side.push(id);
    }
    let first = row![tick, words_side].spacing(12).align_y(Alignment::Center);
    let ink = match one.status {
        Status::Failed(_) => p.danger_ink,
        Status::Installed => p.success,
        _ => p.text_muted,
    };
    let last: Element<'a, Msg> = match words::status(one, c) {
        Some(word) => label(word, 12.0, ink).into(),
        None => space().into(),
    };
    container(ends(first, last, 16.0, 8.0)).padding([12, 16]).width(Length::Fill).into()
}

fn panel<'a>(content: impl Into<Element<'a, Msg>>, p: &'static Palette) -> container::Container<'a, Msg> {
    container(content).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.glass_bg)),
        border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    })
}
