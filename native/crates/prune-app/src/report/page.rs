//! The screen: what to look at, the report, and the ways to share it.
use crate::density;
use iced::widget::{Column, Row as Across, column, container, row, space, text};
use iced::{Alignment, Background, Border, Element, Length, font};

use super::{Msg, Sheet, words};
use crate::applications::view::{chip, page_padding};
use crate::applications::widgets::{checkbox, ghost};
use crate::deep_clean::parts;
use crate::disk_map::Ctx;
use crate::reading::reading;
use crate::screen::geist;
use crate::theme::Palette;
use crate::uninstall::view::{label, primary};

pub const PAGE_ID: &str = "report-page";

pub fn view<'a>(s: &'a Sheet, c: Ctx<'a>) -> Element<'a, Msg> {
    let page = container(body(s, c)).padding(page_padding()).width(Length::Fill);
    parts::scroll(page, c.palette).id(PAGE_ID).height(Length::Fill).into()
}

/// The drives, and the chosen folder when it is not one of them.
pub(super) fn targets(s: &Sheet) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = s.drives.iter().map(|d| (d.clone(), format!("{d}\\"))).collect();
    if !out.iter().any(|(_, root)| *root == s.root) {
        out.push((s.root.clone(), s.root.clone()));
    }
    out
}

fn body<'a>(s: &'a Sheet, c: Ctx<'a>) -> Column<'a, Msg> {
    let p = c.palette;
    let title = text(c.t("nav.storageReport"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let about = reading(label(c.t("storageReport.subtitle"), 13.0, p.text_secondary), 780.0);
    let mut out = column![title, space().height(8), about, space().height(18)];

    let mut look = Across::new().spacing(8).align_y(Alignment::Center);
    look = look.push(label(c.t("storageReport.look"), 12.5, p.text_muted));
    for (name, root) in targets(s) {
        let picked = root == s.root;
        look = look.push(chip(name, picked, Msg::Target(root), p));
    }
    look = look.push(ghost(c.t("storageReport.choose"), 12.5, false, Some(Msg::Browse), p));
    out = out.push(look.wrap().vertical_spacing(8)).push(space().height(14));

    out = out.push(if s.busy {
        row![
            label(c.t("storageReport.reading"), 13.0, p.text_secondary),
            ghost(c.t("quarantine.cancel"), 12.5, false, Some(Msg::Cancel), p),
        ]
        .spacing(12)
        .align_y(Alignment::Center)
    } else {
        row![primary(c.t("storageReport.make"), Some(Msg::Make), p)]
    });
    if let Some(why) = &s.failed {
        let said = c.ta("storageReport.failed", &[("error", why.clone().into())]);
        out = out.push(space().height(10)).push(label(said, 13.0, p.danger_ink));
    }

    let Some(page) = words::page(s, &c) else { return out };
    out = out.push(space().height(26));
    out = out.push(label(page.title, 18.0, p.text_primary).font(geist(font::Weight::Semibold)));
    for (at, section) in page.sections.into_iter().enumerate() {
        let mut card = column![label(section.title, 14.0, p.text_primary).font(geist(font::Weight::Medium))].spacing(6);
        for line in section.rows {
            card = card.push(label(line, 12.5, p.text_secondary));
        }
        // What could be cleared leads to where it is cleared.
        if at == 3 && s.report.as_ref().is_some_and(|r| r.safe_places > 0) {
            card = card.push(ghost(c.t("storageReport.openDeepClean"), 12.5, false, Some(Msg::DeepClean), p));
        }
        out = out.push(space().height(10)).push(panel(card, p));
    }

    let hide =
        row![checkbox(s.hide, true, Msg::Hide(!s.hide), p), label(c.t("storageReport.hide"), 13.5, p.text_primary)]
            .spacing(10)
            .align_y(Alignment::Center);
    out = out.push(space().height(18)).push(hide).push(space().height(4));
    out = out.push(reading(label(c.t("storageReport.hideHint"), 12.0, p.text_muted), 780.0));

    let mut share = Across::new().spacing(8).align_y(Alignment::Center);
    share = share.push(ghost(c.t("storageReport.save"), 12.5, false, Some(Msg::Save), p));
    share = share.push(ghost(c.t("storageReport.copy"), 12.5, false, Some(Msg::Copy), p));
    if s.copied {
        share = share.push(label(c.t("storageReport.copied"), 12.5, p.text_secondary));
    }
    out = out.push(space().height(12)).push(share.wrap().vertical_spacing(8));
    if let Some(path) = &s.saved {
        let said = c.ta("storageReport.saved", &[("path", path.clone().into())]);
        out = out.push(space().height(10)).push(label(said, 12.5, p.text_secondary));
        out = out.push(space().height(8));
        out = out.push(ghost(c.t("storageReport.show"), 12.5, false, Some(Msg::Show), p));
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
