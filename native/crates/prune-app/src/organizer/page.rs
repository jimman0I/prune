//! The screen: the folder, how to sort it, then each move with a box to tick,
//! and Move, which asks first.
use crate::density;
use iced::widget::{Row as Across, column, container, row, space, text};
use iced::{Alignment, Background, Border, Element, Length, font};
use prune_core::organizer::By;

use super::state::{Msg, Organizer};
use super::{assist_view, check_view, words};
use crate::applications::view::{chip, page_padding};
use crate::applications::widgets::{checkbox, ghost, recommended_button};
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts::{self, hairline};
use crate::disk_map::Ctx;
use crate::reading::reading;
use crate::screen::geist;
use crate::theme::Palette;
use crate::uninstall::view::{label, primary};

pub const PAGE_ID: &str = "organizer-page";

pub fn view<'a>(s: &'a Organizer, c: Ctx<'a>) -> Element<'a, Msg> {
    let page = container(body(s, c)).padding(page_padding());
    parts::scroll(page.width(Length::Fill), c.palette).id(PAGE_ID).height(Length::Fill).into()
}

fn body<'a>(s: &'a Organizer, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let title = text(c.t("nav.organizer"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let about = reading(label(c.t("organizer.checkAbout"), 13.0, p.text_secondary), 780.0);
    let mut out = column![title, space().height(8), about, space().height(16), check_view::view(s, &c)];
    // Sorting one chosen folder waits behind More options in Simple.
    if c.folded {
        return out.into();
    }
    let heading = label(c.t("organizer.oneFolder"), 16.0, p.text_primary).font(geist(font::Weight::Medium));
    let about = reading(label(c.t("organizer.subtitle"), 13.0, p.text_secondary), 780.0);
    out = out.push(space().height(28)).push(hairline(p.border_subtle)).push(space().height(20));
    out = out.push(heading).push(space().height(6)).push(about).push(space().height(16));

    let free = !s.busy;
    let choose = ghost(c.t("organizer.choose"), 12.5, false, free.then_some(Msg::Browse), p);
    out = out.push(ends(label(words::root(s), 13.0, p.text_primary), choose, 16.0, 8.0));
    let ways = row![
        chip(c.t("organizer.byType"), s.by == By::Type, Msg::Group(By::Type), p),
        chip(c.t("organizer.byMonth"), s.by == By::Month, Msg::Group(By::Month), p),
    ]
    .spacing(8);
    let undo = ghost(c.t("organizer.undo"), 12.5, false, (free && s.can_undo).then_some(Msg::Undo), p);
    out = out.push(space().height(10)).push(ends(ways, undo, 16.0, 8.0));
    let ink = if s.problem.is_some() { p.danger_ink } else { p.text_secondary };
    out = out.push(space().height(14)).push(label(words::news(s, &c), 13.0, ink));

    if !s.rows.is_empty() {
        // Until something has been moved, a way to try it without risk.
        if !s.can_undo {
            let hint = reading(label(c.t("organizer.tryCopy"), 12.5, p.text_muted), 780.0);
            out = out.push(space().height(6)).push(hint);
        }
        out = out.push(space().height(12)).push(bar(s, &c)).push(space().height(12));
        out = out.push(panel(list(s, &c), p));
    }
    if s.root.is_some() && s.problem.is_none() {
        out = out.push(space().height(24)).push(assist_view::view(s, &c));
    }
    if !s.learned.is_empty() {
        out = out.push(space().height(24)).push(label(c.t("organizer.learned"), 13.0, p.text_secondary));
        for (key, folder) in &s.learned {
            let forget = ghost(c.t("organizer.forget"), 12.0, false, free.then(|| Msg::Forget(key.clone())), p);
            let line = label(words::learned(key, folder, &c), 13.0, p.text_primary);
            out = out.push(space().height(6)).push(row![line, forget].spacing(12).align_y(Alignment::Center));
        }
    }
    out.into()
}

fn list<'a>(s: &'a Organizer, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let free = !s.busy;
    let mut rows = column![];
    for (i, one) in s.rows.iter().enumerate() {
        if i > 0 {
            rows = rows.push(hairline(p.border_subtle));
        }
        let tick = checkbox(one.ticked, free, Msg::Tick(one.name.clone()), p);
        let name = label(one.name.as_str(), 13.5, p.text_primary).font(geist(font::Weight::Medium));
        let to = format!("\u{2192} {}", one.folder);
        let to = ghost(to, 12.0, false, free.then(|| Msg::Change(one.name.clone())), p);
        let line = row![tick, ends(name, to, 16.0, 6.0)].spacing(12).align_y(Alignment::Center);
        let mut block = column![line].spacing(8);
        if one.suggested {
            // Under the file's name, not under its box.
            let note = label(c.t("organizer.modelSuggested"), 12.0, p.text_muted);
            block = block.push(row![space().width(36), note]);
        }
        if s.changing.as_ref() == Some(&one.name) {
            let mut choices = Across::new().spacing(8);
            for folder in s.choices(one) {
                let on = folder == one.folder;
                choices = choices.push(chip(folder.clone(), on, Msg::To(one.name.clone(), folder), p));
            }
            block = block.push(choices.wrap().vertical_spacing(8));
        }
        rows = rows.push(container(block).padding([density::pad(10.0), 16.0]).width(Length::Fill));
    }
    rows.into()
}

fn bar<'a>(s: &'a Organizer, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    if s.asking {
        let question = label(words::ask(s, c), 13.0, p.text_primary);
        let buttons = row![
            ghost(c.t("quarantine.cancel"), 12.5, false, Some(Msg::Cancel), p),
            primary(words::apply(s, c), Some(Msg::Apply), p),
        ]
        .spacing(8)
        .align_y(Alignment::Center);
        return panel(ends(question, buttons, 16.0, 8.0), p).padding([12, 16]).into();
    }
    let unticked = s.chosen() < s.rows.len();
    let all = ghost(c.t("installer.tickAll"), 12.5, false, (!s.busy && unticked).then_some(Msg::TickAll), p);
    let go = (!s.busy && s.chosen() > 0).then_some(Msg::Ask);
    let take = (!s.busy && s.advice_differs()).then_some(Msg::Recommended);
    let picks = row![recommended_button(c.t("guide.recommended"), take, p), all].spacing(8).align_y(Alignment::Center);
    ends(picks, primary(words::apply(s, c), go, p), 16.0, 8.0)
}

fn panel<'a>(content: impl Into<Element<'a, Msg>>, p: &'static Palette) -> container::Container<'a, Msg> {
    container(content).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.glass_bg)),
        border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    })
}
