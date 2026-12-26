//! The screen: how many there are, then each broken shortcut with where it
//! stands, what it pointed at and what can be done with it.
use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Background, Border, Element, Length, font};
use prune_core::shortcuts::Broken;

use super::state::{BrokenLinks, Msg};
use super::words;
use crate::applications::view::page_padding;
use crate::applications::widgets::{BadgeKind, badge, ghost};
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts::{self, hairline};
use crate::disk_map::Ctx;
use crate::reading::reading;
use crate::screen::{geist, mono};
use crate::theme::Palette;
use crate::uninstall::view::{label, primary};

pub const PAGE_ID: &str = "broken-shortcuts-page";

pub fn view<'a>(s: &'a BrokenLinks, c: Ctx<'a>) -> Element<'a, Msg> {
    let page = container(body(s, c)).padding(page_padding());
    parts::scroll(page.width(Length::Fill), c.palette).id(PAGE_ID).height(Length::Fill).into()
}

fn body<'a>(s: &'a BrokenLinks, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let title = text(c.t("nav.brokenShortcuts"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let about = reading(label(c.t("brokenShortcuts.subtitle"), 13.0, p.text_secondary), 780.0);
    let mut out = column![title, space().height(8), about, space().height(24)];
    if s.sample {
        let words = label(c.t("brokenShortcuts.sample"), 13.0, p.text_primary).width(Length::Fill);
        let on = primary(c.t("brokenShortcuts.switchOn"), Some(Msg::SwitchOn), p);
        out = out.push(panel(row![words, on].spacing(12).align_y(Alignment::Center), p).padding([12, 16]));
        out = out.push(space().height(16));
    }
    if let Some(why) = &s.problem {
        out = out.push(label(why.clone(), 12.5, p.danger_ink)).push(space().height(12));
    }
    out = out.push(tools(s, &c)).push(space().height(12));
    let shown = s.shown();
    if !shown.is_empty() {
        out = out.push(list(s, &c, &shown, false));
    }
    if let Some(word) = words::ignored(s, &c) {
        out = out.push(space().height(16)).push(ghost(word, 12.5, false, Some(Msg::ShowIgnored), p));
        if s.show_ignored {
            out = out.push(space().height(12)).push(list(s, &c, &s.ignored_found(), true));
        }
    }
    out.into()
}

fn tools<'a>(s: &'a BrokenLinks, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let news = words::news(s, c);
    let ink = if s.error.is_some() { p.danger_ink } else { p.text_secondary };
    let idle = !s.sample && s.busy.is_empty();
    let again = ghost(c.t("brokenShortcuts.refresh"), 12.5, false, (!s.sample).then_some(Msg::Refresh), p);
    let mut buttons = row![again].spacing(8);
    if s.shown().len() > 1 {
        let all = idle.then_some(Msg::RemoveAll);
        buttons = buttons.push(ghost(c.t("brokenShortcuts.removeAll"), 12.5, true, all, p));
    }
    ends(label(news, 13.0, ink), buttons, 16.0, 8.0)
}

fn list<'a>(s: &'a BrokenLinks, c: &Ctx<'a>, links: &[&'a Broken], ignored: bool) -> Element<'a, Msg> {
    let p = c.palette;
    let mut rows = column![];
    for (i, link) in links.iter().enumerate() {
        if i > 0 {
            rows = rows.push(hairline(p.border_subtle));
        }
        rows = rows.push(entry(s, c, link, ignored));
    }
    panel(rows, p).into()
}

fn entry<'a>(s: &'a BrokenLinks, c: &Ctx<'a>, link: &'a Broken, ignored: bool) -> Element<'a, Msg> {
    let p = c.palette;
    let name = label(link.name.as_str(), 13.5, p.text_primary).font(geist(font::Weight::Medium));
    let top = row![name, badge(&words::place(link, c), BadgeKind::Neutral, p)].spacing(8).align_y(Alignment::Center);
    // It wraps rather than pushing the buttons off the row.
    let target = label(target(link, c), 11.5, p.text_muted).font(mono(font::Weight::Normal));
    let facts = column![top, target].spacing(4);
    let free = !s.sample && !s.busy.contains(&link.path);
    let press = |msg: fn(String) -> Msg| free.then(|| msg(link.path.clone()));
    let buttons = if ignored {
        row![ghost(c.t("brokenShortcuts.stopIgnoring"), 12.0, false, press(Msg::Unignore), p)]
    } else {
        row![
            ghost(c.t("brokenShortcuts.change"), 12.0, false, press(Msg::Change), p),
            ghost(c.t("brokenShortcuts.ignore"), 12.0, false, press(Msg::Ignore), p),
            ghost(c.t("startup.remove.button"), 12.0, true, press(Msg::Remove), p),
        ]
    };
    container(ends(facts, buttons.spacing(8), 16.0, 8.0)).padding([12, 16]).width(Length::Fill).into()
}

/// Where it pointed: folded, only the name of what is gone.
pub fn target<'a>(link: &'a Broken, c: &Ctx) -> &'a str {
    let name = link.target.rsplit('\\').next().filter(|n| !n.is_empty());
    name.filter(|_| c.folded).unwrap_or(&link.target)
}

fn panel<'a>(content: impl Into<Element<'a, Msg>>, p: &'static Palette) -> container::Container<'a, Msg> {
    container(content).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.glass_bg)),
        border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    })
}
