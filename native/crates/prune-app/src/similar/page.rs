//! The screen: the folder, the reading, and each pair side by side.
use crate::density;
use iced::widget::{Column, column, container, image, row, space, text};
use iced::{Alignment, Background, Border, Element, Length, font};

use super::{Msg, PREVIEW, Similar, words};
use crate::applications::view::page_padding;
use crate::applications::widgets::{checkbox, ghost};
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts;
use crate::disk_map::Ctx;
use crate::reading::reading;
use crate::screen::geist;
use crate::theme::Palette;
use crate::uninstall::view::{label, primary};

pub const PAGE_ID: &str = "similar-page";

pub fn view<'a>(s: &'a Similar, c: Ctx<'a>) -> Element<'a, Msg> {
    let page = container(body(s, c)).padding(page_padding()).width(Length::Fill);
    parts::scroll(page, c.palette).id(PAGE_ID).height(Length::Fill).into()
}

fn body<'a>(s: &'a Similar, c: Ctx<'a>) -> Column<'a, Msg> {
    let p = c.palette;
    let title = text(c.t("nav.similarPhotos"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let about = reading(label(c.t("similarPhotos.subtitle"), 13.0, p.text_secondary), 780.0);
    let mut out = column![title, space().height(8), about, space().height(18)];

    let where_ = s.folder.clone().unwrap_or_else(|| c.t("similarPhotos.noFolder"));
    let choose = ghost(c.t("storageReport.choose"), 12.5, false, Some(Msg::Browse), p);
    out = out.push(ends(label(where_, 13.0, p.text_primary), choose, 16.0, 8.0)).push(space().height(14));
    out = out.push(if s.busy {
        row![
            label(words::reading(s, &c), 13.0, p.text_secondary),
            ghost(c.t("quarantine.cancel"), 12.5, false, Some(Msg::Cancel), p),
        ]
        .spacing(12)
        .align_y(Alignment::Center)
    } else {
        row![primary(c.t("similarPhotos.find"), s.folder.is_some().then_some(Msg::Find), p)]
    });
    if let Some(why) = &s.failed {
        out = out.push(space().height(10)).push(label(why.as_str(), 13.0, p.danger_ink));
    }

    let Some(found) = &s.found else { return out };
    out = out.push(space().height(20));
    for line in words::summary(s, &c) {
        out = out.push(label(line, 13.0, p.text_secondary)).push(space().height(4));
    }
    if found.pairs.is_empty() {
        return out;
    }
    out = out.push(reading(label(c.t("similarPhotos.hint"), 12.0, p.text_muted), 780.0)).push(space().height(14));

    if s.asking {
        let question = label(words::counted("similarPhotos.ask", s, &c), 13.0, p.text_primary);
        let buttons = row![
            ghost(c.t("quarantine.cancel"), 12.5, false, Some(Msg::Keep), p),
            ghost(c.t("similarPhotos.moveNow"), 12.5, true, Some(Msg::Move), p),
        ]
        .spacing(8);
        out = out.push(panel(ends(question, buttons, 16.0, 8.0), p));
    } else {
        let words = words::counted("similarPhotos.move", s, &c);
        out = out.push(primary(words, (!s.ticked.is_empty()).then_some(Msg::AskMove), p));
    }

    for pair in s.shown() {
        let side = |index: usize| -> Element<'a, Msg> {
            let photo = &found.photos[index];
            let picture: Element<'a, Msg> = match s.preview_of(index) {
                Some(handle) => image(handle.clone()).width(Length::Fill).height(Length::Fill).into(),
                None => space().into(),
            };
            let frame = container(picture).center_x(Length::Fill).center_y(PREVIEW as f32 * 0.75);
            let tick = row![
                checkbox(s.ticked.contains(&index), true, Msg::Choose(index), p),
                label(c.t("similarPhotos.pick"), 12.5, p.text_primary),
            ]
            .spacing(8)
            .align_y(Alignment::Center);
            column![
                frame,
                label(words::name(photo), 13.0, p.text_primary).font(geist(font::Weight::Medium)),
                label(words::measure(photo, &c), 12.0, p.text_secondary),
                label(words::folder(photo), 11.5, p.text_muted),
                ends(tick, ghost(c.t("storageReport.show"), 12.0, false, Some(Msg::Show(index)), p), 10.0, 6.0),
            ]
            .spacing(6)
            .width(Length::FillPortion(1))
            .into()
        };
        let both = row![side(pair.a), side(pair.b)].spacing(16);
        let score = label(words::alike(pair.score, &c), 12.5, p.text_secondary);
        out = out.push(space().height(12)).push(panel(column![score, both].spacing(10), p));
    }

    if s.pages() > 1 {
        let back = (s.page > 0).then(|| Msg::Page(s.page - 1));
        let on = (s.page + 1 < s.pages()).then(|| Msg::Page(s.page + 1));
        let pager = row![
            ghost(c.t("similarPhotos.previous"), 12.5, false, back, p),
            label(words::page_of(s, &c), 12.5, p.text_secondary),
            ghost(c.t("similarPhotos.next"), 12.5, false, on, p),
        ]
        .spacing(12)
        .align_y(Alignment::Center);
        out = out.push(space().height(16)).push(pager);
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
