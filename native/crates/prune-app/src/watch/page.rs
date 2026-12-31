//! The screen: the two switches, check now, each drive, each watched folder,
//! and two days compared.
use crate::density;
use iced::widget::{Column, Row as Across, column, container, row, space, text};
use iced::{Alignment, Background, Border, Element, Length, font};
use prune_core::storage_watch::date;

use super::{LIMITS, Msg, Watch, words};
use crate::applications::view::{chip, page_padding};
use crate::applications::widgets::{checkbox, ghost};
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts;
use crate::disk_map::Ctx;
use crate::reading::reading;
use crate::screen::geist;
use crate::theme::Palette;
use crate::uninstall::view::{label, primary};

pub const PAGE_ID: &str = "watch-page";

pub fn view<'a>(s: &'a Watch, c: Ctx<'a>) -> Element<'a, Msg> {
    let page = container(body(s, c)).padding(page_padding()).width(Length::Fill);
    parts::scroll(page, c.palette).id(PAGE_ID).height(Length::Fill).into()
}

fn body<'a>(s: &'a Watch, c: Ctx<'a>) -> Column<'a, Msg> {
    let p = c.palette;
    let title = text(c.t("nav.storageWatch"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let about = reading(label(c.t("storageWatch.subtitle"), 13.0, p.text_secondary), 780.0);
    let mut out = column![title, space().height(8), about, space().height(18)];

    let switch = |on: bool, words: String, msg: Msg| {
        let said = label(words, 13.5, p.text_primary);
        row![checkbox(on, true, msg, p), said].spacing(10).align_y(Alignment::Center)
    };
    out = out.push(switch(s.config.daily, c.t("storageWatch.daily"), Msg::Daily(!s.config.daily)));
    out = out.push(space().height(4));
    out = out.push(reading(label(c.t("storageWatch.dailyHint"), 12.0, p.text_muted), 780.0));
    out = out.push(space().height(12));
    out = out.push(switch(s.config.alerts, c.t("storageWatch.alerts"), Msg::Alerts(!s.config.alerts)));

    let now = primary(c.t("storageWatch.checkNow"), (!s.busy).then_some(Msg::CheckNow), p);
    let ink = if s.failed.is_some() { p.danger_ink } else { p.text_secondary };
    out = out.push(space().height(18)).push(ends(label(words::news(s, &c), 13.0, ink), now, 16.0, 8.0));

    let drives = words::drives(s, &c);
    if !drives.is_empty() {
        out = out.push(heading(c.t("storageWatch.drives"), p));
        for (title, said) in drives {
            let mut card = column![label(title, 14.0, p.text_primary).font(geist(font::Weight::Medium))].spacing(5);
            for line in said {
                card = card.push(label(line, 12.5, p.text_secondary));
            }
            out = out.push(space().height(8)).push(panel(card, p));
        }
    }

    out = out.push(heading(c.t("storageWatch.folders"), p));
    if s.config.folders.is_empty() {
        out = out.push(space().height(8)).push(label(c.t("storageWatch.none"), 13.0, p.text_secondary));
    }
    for one in &s.config.folders {
        let name = label(one.path.as_str(), 13.5, p.text_primary).font(geist(font::Weight::Medium));
        let stop = ghost(c.t("storageWatch.remove"), 12.0, false, Some(Msg::Remove(one.path.clone())), p);
        let mut card = column![ends(name, stop, 16.0, 6.0)].spacing(8);
        for line in words::folder(s, &one.path, &c) {
            card = card.push(label(line, 12.5, p.text_secondary));
        }
        let mut limits = Across::new().spacing(8).align_y(Alignment::Center);
        limits = limits.push(label(c.t("storageWatch.limit"), 12.5, p.text_muted));
        for limit in LIMITS {
            let msg = Msg::Limit(one.path.clone(), limit);
            limits = limits.push(chip(words::size(limit, &c), one.limit == limit, msg, p));
        }
        card = card.push(limits.wrap().vertical_spacing(8));
        out = out.push(space().height(8)).push(panel(card, p));
    }
    out = out.push(space().height(10));
    out = out.push(ghost(c.t("storageWatch.add"), 12.5, false, Some(Msg::Add), p));

    if let Some((from, to)) = s.picked() {
        out = out.push(heading(c.t("storageWatch.compare"), p));
        let days = |word: String, picked: i64, pick: fn(i64) -> Msg| {
            let mut line = Across::new().spacing(8).align_y(Alignment::Center);
            line = line.push(container(label(word, 12.5, p.text_muted)).width(48));
            for day in s.days() {
                line = line.push(chip(date(day), day == picked, pick(day), p));
            }
            line.wrap().vertical_spacing(8)
        };
        out = out.push(space().height(8)).push(days(c.t("storageWatch.from"), from, Msg::From));
        out = out.push(space().height(8)).push(days(c.t("storageWatch.to"), to, Msg::To));
        for (title, inside) in words::compared(s, &c) {
            let mut card = column![label(title, 13.0, p.text_primary)].spacing(5);
            for line in inside {
                card = card.push(label(line, 12.0, p.text_secondary));
            }
            out = out.push(space().height(8)).push(panel(card, p));
        }
    }

    if !s.history.samples.is_empty() {
        out = out.push(space().height(24));
        if s.asking {
            let question = label(c.t("storageWatch.clearAsk"), 13.0, p.text_primary);
            let buttons = row![
                ghost(c.t("quarantine.cancel"), 12.5, false, Some(Msg::Cancel), p),
                ghost(c.t("uninstallerV3.history.clearNow"), 12.5, true, Some(Msg::Clear), p),
            ]
            .spacing(8);
            out = out.push(panel(ends(question, buttons, 16.0, 8.0), p));
        } else {
            out = out.push(ghost(c.t("storageWatch.clear"), 12.5, false, Some(Msg::AskClear), p));
        }
    }
    out
}

fn heading<'a>(words: String, p: &'static Palette) -> Element<'a, Msg> {
    let said = label(words, 14.0, p.text_primary).font(geist(font::Weight::Semibold));
    column![space().height(24), said].into()
}

fn panel<'a>(content: impl Into<Element<'a, Msg>>, p: &'static Palette) -> container::Container<'a, Msg> {
    container(content).padding([density::pad(12.0), 16.0]).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.glass_bg)),
        border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    })
}
