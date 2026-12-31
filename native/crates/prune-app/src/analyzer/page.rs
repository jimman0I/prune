//! The screen: record, then what was measured, then what can be tried.
use crate::density;
use iced::widget::{Column, column, container, row, space, text};
use iced::{Alignment, Background, Border, Element, Length, font};

use super::{Analyzer, Msg, words};
use crate::admin_restart;
use crate::applications::view::{chip, page_padding};
use crate::applications::widgets::ghost;
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts;
use crate::disk_map::Ctx;
use crate::reading::reading;
use crate::screen::geist;
use crate::theme::Palette;
use crate::uninstall::view::{label, primary};

pub const PAGE_ID: &str = "analyzer-page";

pub fn view<'a>(s: &'a Analyzer, c: Ctx<'a>) -> Element<'a, Msg> {
    let page = container(body(s, c)).padding(page_padding()).width(Length::Fill);
    parts::scroll(page, c.palette).id(PAGE_ID).height(Length::Fill).into()
}

fn body<'a>(s: &'a Analyzer, c: Ctx<'a>) -> Column<'a, Msg> {
    let p = c.palette;
    let title = text(c.t("nav.gameAnalyzer"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let about = reading(label(c.t("gameAnalyzer.subtitle"), 13.0, p.text_secondary), 780.0);
    let mut out = column![title, space().height(8), about, space().height(18)];

    if !c.elevated {
        out = out
            .push(label(c.t("gameAnalyzer.needsAdmin"), 13.0, p.warning))
            .push(space().height(10))
            .push(admin_restart::view(&s.restart, c.catalog, p, Msg::Restart));
    } else if s.busy {
        let cancel = ghost(c.t("quarantine.cancel"), 12.5, false, Some(Msg::Cancel), p);
        out = out.push(
            row![label(words::counting(s, &c), 14.0, p.text_primary), cancel].spacing(12).align_y(Alignment::Center),
        );
    } else {
        out = out.push(primary(c.t("gameAnalyzer.record"), Some(Msg::Record), p));
    }
    if let Some(why) = &s.failed {
        out = out.push(space().height(10)).push(label(why.as_str(), 13.0, p.danger_ink));
    }

    let Some(capture) = &s.capture else { return out };
    out = out.push(space().height(20));
    let Some(program) = s.program() else {
        return out.push(reading(label(c.t("gameAnalyzer.noFrames"), 13.0, p.text_secondary), 780.0));
    };
    if capture.seen.len() > 1 {
        let chips = capture.seen.iter().enumerate().take(6);
        let chips = chips.map(|(i, seen)| chip(seen.name.clone(), i == s.chosen, Msg::Choose(i), p));
        out = out.push(row(chips).spacing(6).wrap()).push(space().height(12));
    }

    let mut measured = column![label(program.name.as_str(), 15.0, p.text_primary).font(geist(font::Weight::Medium))];
    if let Some(limit) = words::limiting(s, &c) {
        measured = measured.push(label(limit, 13.5, p.text_primary));
    }
    for line in words::measured(s, &c) {
        measured = measured.push(label(line, 12.5, p.text_secondary));
    }
    out = out.push(panel(measured.spacing(6), p));

    out = out.push(space().height(20)).push(label(c.t("gameAnalyzer.tweaks"), 16.0, p.text_primary));
    for tweak in s.offered() {
        let (lines, button) = words::standing(s, tweak, &c);
        let mut about = column![
            label(c.t(words::name(tweak)), 13.5, p.text_primary).font(geist(font::Weight::Medium)),
            label(c.t(words::what(tweak)), 12.0, p.text_secondary),
        ]
        .spacing(4);
        for line in lines {
            about = about.push(label(line, 12.0, p.text_muted));
        }
        let button: Element<'a, Msg> = match button {
            Some((word, msg)) => ghost(word, 12.5, false, Some(msg), p),
            None => space().into(),
        };
        out = out.push(space().height(10)).push(panel(ends(about, button, 16.0, 8.0), p));
    }
    out
}

fn panel<'a>(content: impl Into<Element<'a, Msg>>, p: &'static Palette) -> container::Container<'a, Msg> {
    container(content).padding([density::pad(12.0), 16.0]).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.glass_bg)),
        border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    })
}
