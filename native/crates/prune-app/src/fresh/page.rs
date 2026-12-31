//! The screen: two lists of tick boxes, then what was ticked, then the go.
use crate::density;
use iced::widget::{Column, column, container, row, space, text};
use iced::{Alignment, Background, Border, Element, Length, font};
use prune_core::fresh_setup::TWEAKS;

use super::{Fresh, Msg, Step, words};
use crate::admin_restart;
use crate::applications::view::page_padding;
use crate::applications::widgets::{checkbox, ghost};
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts;
use crate::disk_map::Ctx;
use crate::reading::reading;
use crate::screen::geist;
use crate::theme::Palette;
use crate::uninstall::view::{label, primary};

pub const PAGE_ID: &str = "fresh-page";

pub fn view<'a>(s: &'a Fresh, c: Ctx<'a>) -> Element<'a, Msg> {
    let page = container(body(s, c)).padding(page_padding()).width(Length::Fill);
    parts::scroll(page, c.palette).id(PAGE_ID).height(Length::Fill).into()
}

fn body<'a>(s: &'a Fresh, c: Ctx<'a>) -> Column<'a, Msg> {
    let p = c.palette;
    let title = text(c.t("nav.freshSetup"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let about = reading(label(c.t("freshSetup.subtitle"), 13.0, p.text_secondary), 780.0);
    let later = reading(label(c.t("freshSetup.later"), 12.0, p.text_muted), 780.0);
    let mut out = column![title, space().height(8), about, space().height(4), later, space().height(18)];

    if s.step != Step::Choose {
        return out.push(review(s, c));
    }
    for why in &s.failed {
        out = out.push(label(why.as_str(), 13.0, p.danger_ink)).push(space().height(6));
    }

    out = out.push(heading(c.t("freshSetup.windows"), p));
    for tweak in &TWEAKS {
        let (note, undo) = words::standing(s, tweak.id, &c);
        let free = !s.done.iter().any(|d| d == tweak.id);
        let ticked = s.ticked.iter().any(|t| t == tweak.id);
        let mut about = column![
            label(words::name(tweak.id, &c), 13.5, p.text_primary).font(geist(font::Weight::Medium)),
            label(words::what(tweak.id, &c), 12.0, p.text_secondary),
        ]
        .spacing(4);
        if let Some(note) = note {
            about = about.push(label(note, 12.0, p.text_muted));
        }
        let tick = checkbox(ticked, free, Msg::Tick(tweak.id), p);
        let line = row![tick, about.width(Length::Fill)].spacing(12).align_y(Alignment::Center);
        let button: Element<'a, Msg> = match undo {
            Some((word, msg)) => ghost(word, 12.5, false, Some(msg), p),
            None => space().into(),
        };
        out = out.push(space().height(8)).push(panel(ends(line, button, 16.0, 8.0), p));
    }

    out = out.push(space().height(22)).push(heading(c.t("freshSetup.apps"), p));
    match &s.extras {
        None => out = out.push(space().height(8)).push(label(c.t("freshSetup.looking"), 13.0, p.text_secondary)),
        Some(extras) if extras.is_empty() => {
            out = out.push(space().height(8)).push(label(c.t("freshSetup.noApps"), 13.0, p.text_secondary));
        }
        Some(extras) => {
            for extra in extras {
                let ticked = s.apps.contains(&extra.full_name);
                let tick = checkbox(ticked, true, Msg::TickApp(extra.full_name.clone()), p);
                let line = row![tick, label(extra.name.as_str(), 13.5, p.text_primary)].spacing(12);
                out = out.push(space().height(8)).push(panel(line.align_y(Alignment::Center), p));
            }
        }
    }
    out = out.push(space().height(14)).push(label(c.t("freshSetup.installer"), 12.0, p.text_muted));

    let count = s.ticked.len() + s.apps.len();
    let go = c.ta("freshSetup.review", &[("count", (count as i64).into())]);
    out.push(space().height(18)).push(primary(go, (count > 0).then_some(Msg::Review), p))
}

fn review<'a>(s: &'a Fresh, c: Ctx<'a>) -> Column<'a, Msg> {
    let p = c.palette;
    let mut list = column![heading(c.t("freshSetup.check"), p)].spacing(6);
    for line in words::listed(s, &c) {
        list = list.push(label(line, 13.5, p.text_primary));
    }
    let (said, buttons) = words::review(s, &c);
    let mut out = column![panel(list, p), space().height(14)].spacing(6);
    for line in said {
        out = out.push(reading(label(line, 13.0, p.text_secondary), 780.0));
    }
    let buttons = buttons.into_iter().enumerate().map(|(i, (word, msg))| match msg {
        Some(msg) if i == 0 => primary(word, Some(msg), p),
        msg => ghost(word, 12.5, false, msg, p),
    });
    out = out.push(space().height(6)).push(row(buttons).spacing(10).align_y(Alignment::Center).wrap());
    if !c.elevated && s.step == Step::Review {
        out = out.push(space().height(6)).push(admin_restart::view(&s.restart, c.catalog, p, Msg::Restart));
    }
    out
}

fn heading<'a>(words: String, p: &'static Palette) -> Element<'a, Msg> {
    label(words, 16.0, p.text_primary).into()
}

fn panel<'a>(content: impl Into<Element<'a, Msg>>, p: &'static Palette) -> container::Container<'a, Msg> {
    container(content).padding([density::pad(12.0), 16.0]).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.glass_bg)),
        border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    })
}
