//! The screen: the space each drive gives them, then each restore point with a
//! box to tick, and Delete, which asks first.
use crate::density;
use iced::widget::{column, container, row, space, text};
use iced::{Alignment, Background, Border, Element, Length, font};

use super::state::{Msg, Restore};
use super::words;
use crate::applications::view::page_padding;
use crate::applications::widgets::{checkbox, ghost};
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts::{self, hairline};
use crate::disk_map::Ctx;
use crate::reading::reading;
use crate::screen::geist;
use crate::theme::Palette;
use crate::uninstall::view::{label, primary};

pub const PAGE_ID: &str = "restore-points-page";

pub fn view<'a>(s: &'a Restore, c: Ctx<'a>) -> Element<'a, Msg> {
    let page = container(body(s, c)).padding(page_padding());
    parts::scroll(page.width(Length::Fill), c.palette).id(PAGE_ID).height(Length::Fill).into()
}

fn body<'a>(s: &'a Restore, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let title = text(c.t("nav.restorePoints"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let about = reading(label(c.t("restore.subtitle"), 13.0, p.text_secondary), 780.0);
    let mut out = column![title, space().height(8), about, space().height(24)];
    let news = words::news(s, &c);
    let ink = if s.problem.is_some() { p.danger_ink } else { p.text_secondary };
    let free = !s.busy;
    if s.found.is_none() {
        let why = reading(label(c.t("restore.needsAdmin"), 13.0, p.text_secondary), 780.0);
        let show = primary(c.t("restore.show"), free.then_some(Msg::Show), p);
        return out
            .push(why)
            .push(space().height(12))
            .push(show)
            .push(space().height(12))
            .push(label(news, 13.0, ink))
            .into();
    }
    let again = ghost(c.t("brokenShortcuts.refresh"), 12.5, false, free.then_some(Msg::Show), p);
    out = out.push(ends(label(news, 13.0, ink), again, 16.0, 8.0));
    for one in s.found.iter().flat_map(|a| &a.storage) {
        out = out.push(space().height(6)).push(label(words::space(one, &c), 12.5, p.text_muted));
    }
    if s.points().is_empty() {
        return out.into();
    }
    out = out.push(space().height(12)).push(bar(s, &c)).push(space().height(12));
    let mut rows = column![];
    for (i, point) in s.points().iter().enumerate() {
        if i > 0 {
            rows = rows.push(hairline(p.border_subtle));
        }
        let ticked = s.ticked.contains(&point.sequence);
        let tick = checkbox(ticked, free, Msg::Tick(point.sequence), p);
        let name = label(point.description.as_str(), 13.5, p.text_primary).font(geist(font::Weight::Medium));
        let facts = column![name, label(words::made(point), 12.0, p.text_muted)].spacing(4);
        let line = row![tick, facts].spacing(12).align_y(Alignment::Center);
        rows = rows.push(container(line).padding([density::pad(12.0), 16.0]).width(Length::Fill));
    }
    out.push(panel(rows, p)).into()
}

fn bar<'a>(s: &'a Restore, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    if s.asking {
        let question = label(words::ask(s, c), 13.0, p.text_primary);
        let buttons = row![
            ghost(c.t("quarantine.cancel"), 12.5, false, Some(Msg::Cancel), p),
            primary(words::delete(s, c), Some(Msg::Delete), p),
        ]
        .spacing(8)
        .align_y(Alignment::Center);
        return panel(ends(question, buttons, 16.0, 8.0), p).padding([12, 16]).into();
    }
    let go = (!s.busy && !s.ticked.is_empty()).then_some(Msg::Ask);
    row![space().width(Length::Fill), primary(words::delete(s, c), go, p)].into()
}

fn panel<'a>(content: impl Into<Element<'a, Msg>>, p: &'static Palette) -> container::Container<'a, Msg> {
    container(content).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.glass_bg)),
        border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    })
}
