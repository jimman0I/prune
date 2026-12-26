//! The screen: how many games and how big, the order, then each game.
use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Background, Border, Element, Length, font};
use prune_core::games::Game;

use super::state::{Games, Msg};
use super::words;
use crate::applications::view::{chip, page_padding};
use crate::applications::widgets::{BadgeKind, badge, ghost};
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts::{self, hairline};
use crate::disk_map::Ctx;
use crate::reading::reading;
use crate::screen::geist;
use crate::uninstall::view::label;

pub const PAGE_ID: &str = "games-page";

pub fn view<'a>(s: &'a Games, c: Ctx<'a>) -> Element<'a, Msg> {
    let page = container(body(s, c)).padding(page_padding());
    parts::scroll(page.width(Length::Fill), c.palette).id(PAGE_ID).height(Length::Fill).into()
}

fn body<'a>(s: &'a Games, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let title = text(c.t("nav.games"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let about = reading(label(c.t("games.subtitle"), 13.0, p.text_secondary), 780.0);
    let ink = if s.error.is_some() { p.danger_ink } else { p.text_secondary };
    let again = ghost(c.t("brokenShortcuts.refresh"), 12.5, false, Some(Msg::Refresh), p);
    let summary = ends(label(words::news(s, &c), 13.0, ink), again, 16.0, 8.0);
    let mut out = column![title, space().height(8), about, space().height(24), summary];
    if s.shelf.is_empty() {
        return out.into();
    }
    let orders = words::ORDERS.iter().map(|(order, key)| chip(c.t(key), s.order == *order, Msg::Sort(*order), p));
    out = out.push(space().height(12)).push(row(orders).spacing(8).wrap());
    let mut rows = column![];
    for (i, game) in s.shelf.iter().enumerate() {
        if i > 0 {
            rows = rows.push(hairline(p.border_subtle));
        }
        rows = rows.push(entry(&c, game));
    }
    let panel = container(rows).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.glass_bg)),
        border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    });
    out.push(space().height(12)).push(panel).into()
}

fn entry<'a>(c: &Ctx<'a>, game: &'a Game) -> Element<'a, Msg> {
    let p = c.palette;
    let name = label(game.name.as_str(), 13.5, p.text_primary).font(geist(font::Weight::Medium));
    let top = row![name, badge(game.launcher.name(), BadgeKind::Neutral, p)].spacing(8).align_y(Alignment::Center);
    let known = words::facts(game, c);
    let mut facts = column![top].spacing(4);
    if !known.is_empty() {
        facts = facts.push(label(known, 12.0, p.text_muted));
    }
    let action: Element<'a, Msg> = match &game.program {
        Some(program) => {
            let press = Some(Msg::Uninstall(program.clone()));
            ghost(c.t("applications.uninstall"), 12.0, true, press, p)
        }
        None => label(words::elsewhere(game, c), 12.0, p.text_muted).into(),
    };
    container(ends(facts, action, 16.0, 8.0)).padding([12, 16]).width(Length::Fill).into()
}
