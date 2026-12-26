//! The update screen, opened by the side bar's button: the new version, what
//! can be done about it now, and what is new in it.
use iced::widget::{Space, column, container, row, space, text};
use iced::{Alignment, Background, Border, Element, Length, Padding, font};
use prune_core::i18n::{Catalog, FluentValue};
use prune_core::updates::{Found, Note};

use crate::access::Item;
use crate::applications::view::{PAGE_PAD_X, PAGE_PAD_Y};
use crate::applications::widgets::ghost;
use crate::deep_clean::parts;
use crate::deep_clean::state::VERSION;
use crate::reading::reading;
use crate::screen::{geist, mono};
use crate::theme::Palette;
use crate::uninstall::view::{label, primary};
use crate::update_button::{Msg, Phase, UpdateButton};

pub const PAGE_ID: &str = "update-page";
/// As wide as a line is comfortable to read.
const WIDTH: f32 = 640.0;

fn say(catalog: &Catalog, key: &str, version: &str) -> String {
    catalog.t(key, &[("version", FluentValue::from(version))])
}

pub fn title(state: &UpdateButton) -> String {
    format!("Prune {}", state.found.as_ref().map(Found::version).unwrap_or_default())
}

pub fn summary(catalog: &Catalog) -> String {
    say(catalog, "updateScreen.youHave", VERSION)
}

/// What can be done now: the buttons, the main one first.
fn choices(state: &UpdateButton, catalog: &Catalog) -> Vec<(String, Msg)> {
    let version = state.found.as_ref().map(Found::version).unwrap_or_default();
    let page = || (catalog.t("updateButton.openDownloadPage", &[]), Msg::OpenPage);
    let mut out = match &state.phase {
        _ if !state.installed => vec![page()],
        Phase::Idle => vec![(catalog.t("updateScreen.now", &[]), Msg::Press)],
        Phase::Ready => vec![(say(catalog, "updateButton.restartToUpdateShort", &version), Msg::Press)],
        Phase::Failed(_) => vec![(catalog.t("updateButton.tryAgain", &[]), Msg::Press), page()],
        Phase::Downloading(_) | Phase::Installing => Vec::new(),
    };
    if state.phase != Phase::Installing {
        out.push((catalog.t("updateScreen.later", &[]), Msg::Later));
    }
    out
}

/// What is happening, in words: nothing while it waits to be asked.
fn news(state: &UpdateButton, catalog: &Catalog) -> Vec<String> {
    let version = state.found.as_ref().map(Found::version).unwrap_or_default();
    match &state.phase {
        Phase::Idle | Phase::Ready if state.installed => vec![catalog.t("updateScreen.closes", &[])],
        Phase::Idle | Phase::Ready => Vec::new(),
        Phase::Downloading(_) => {
            vec![say(catalog, "updateScreen.downloading", &version), catalog.t("updateScreen.keepUsing", &[])]
        }
        Phase::Installing => vec![catalog.t("updateButton.restarting", &[])],
        Phase::Failed(why) => vec![say(catalog, "updateButton.couldNotUpdate", &version), why.clone()],
    }
}

/// The page for a screen reader, in the order it is drawn.
pub fn access(state: &UpdateButton, catalog: &Catalog) -> Vec<Item<Msg>> {
    let mut items: Vec<Item<Msg>> = news(state, catalog).into_iter().map(Item::live).collect();
    if let Phase::Downloading(at) = state.phase {
        items.push(Item::live(format!("{} {at}%", catalog.t("updateButton.downloadProgress", &[]))));
    }
    items.extend(choices(state, catalog).into_iter().map(|(name, msg)| Item::button(name, Some(msg))));
    let notes = state.found.iter().flat_map(|f| &f.notes);
    let mut notes = notes.peekable();
    if notes.peek().is_some() {
        items.push(Item::text(catalog.t("whatsNewV3.ui.about.title", &[])));
    }
    items.extend(notes.map(|note| match note {
        Note::Heading(words) | Note::Item(words) | Note::Text(words) => Item::text(words.clone()),
    }));
    items
}

pub fn view<'a>(state: &'a UpdateButton, catalog: &'a Catalog, p: &'static Palette) -> Element<'a, Msg> {
    let name = text(title(state))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let mine = label(summary(catalog), 13.0, p.text_secondary);
    let mut out = column![name, space().height(8), mine, space().height(24)];

    let words = news(state, catalog);
    match &state.phase {
        Phase::Downloading(at) => {
            let percent = text(format!("{at}%")).size(13).font(mono(font::Weight::Medium)).color(p.text_primary);
            let head = label(words[0].clone(), 14.0, p.text_primary).width(Length::Fill);
            out = out
                .push(container(row![head, percent].spacing(12).align_y(Alignment::Center)).max_width(WIDTH))
                .push(space().height(10))
                .push(bar(*at, p))
                .push(space().height(8))
                .push(label(words[1].clone(), 12.5, p.text_secondary))
                .push(space().height(16));
        }
        Phase::Failed(_) => {
            out = out
                .push(label(words[0].clone(), 14.0, p.text_primary).font(geist(font::Weight::Medium)))
                .push(space().height(4))
                .push(reading(label(words[1].clone(), 12.5, p.danger_ink), WIDTH))
                .push(space().height(16));
        }
        _ => {}
    }

    let mut buttons = row![].spacing(8).align_y(Alignment::Center);
    for (at, (word, msg)) in choices(state, catalog).into_iter().enumerate() {
        buttons = if at == 0 && !matches!(msg, Msg::Later) {
            buttons.push(primary(word, Some(msg), p))
        } else {
            buttons.push(ghost(word, 13.0, false, Some(msg), p))
        };
    }
    out = out.push(buttons.wrap().vertical_spacing(8));
    if matches!(state.phase, Phase::Idle | Phase::Ready | Phase::Installing) {
        for hint in words {
            out = out.push(space().height(8)).push(label(hint, 12.5, p.text_secondary));
        }
    }

    let notes = state.found.as_ref().map(|f| f.notes.as_slice()).unwrap_or_default();
    if !notes.is_empty() {
        out = out.push(space().height(24)).push(whats_new(notes, catalog, p));
    }
    // No help strip here: the title sits where the strip would put it.
    let pad = Padding { top: 52.0, right: PAGE_PAD_X, bottom: PAGE_PAD_Y, left: PAGE_PAD_X };
    let page = container(out).padding(pad);
    parts::scroll(page.width(Length::Fill), p).id(PAGE_ID).height(Length::Fill).into()
}

fn bar<'a>(at: u8, p: &'static Palette) -> Element<'a, Msg> {
    let filled = |color| {
        move |_: &iced::Theme| container::Style {
            background: Some(Background::Color(color)),
            border: Border { radius: 3.0.into(), ..Border::default() },
            ..container::Style::default()
        }
    };
    let done = u16::from(at.min(100));
    let part = |share: u16| Space::new().width(Length::FillPortion(share)).height(6.0);
    let mut parts = row![];
    if done > 0 {
        parts = parts.push(container(part(1)).width(Length::FillPortion(done)).style(filled(p.accent_primary)));
    }
    if done < 100 {
        parts = parts.push(part(100 - done));
    }
    container(parts).width(Length::Fill).max_width(WIDTH).style(filled(p.surface_strong)).into()
}

/// The release notes, as they were written.
fn whats_new<'a>(notes: &'a [Note], catalog: &Catalog, p: &'static Palette) -> Element<'a, Msg> {
    let title = label(catalog.t("whatsNewV3.ui.about.title", &[]), 14.0, p.text_primary);
    let mut out = column![title.font(geist(font::Weight::Medium))].spacing(8);
    for note in notes {
        out = out.push(match note {
            Note::Heading(words) => {
                Element::from(label(words.as_str(), 13.0, p.text_primary).font(geist(font::Weight::Medium)))
            }
            Note::Item(words) => row![
                label("\u{2022}", 13.0, p.text_muted),
                label(words.as_str(), 13.0, p.text_secondary).width(Length::Fill)
            ]
            .spacing(8)
            .into(),
            Note::Text(words) => label(words.as_str(), 13.0, p.text_secondary).into(),
        });
    }
    container(out)
        .width(Length::Fill)
        .max_width(WIDTH)
        .padding([14, 18])
        .style(move |_| container::Style {
            background: Some(Background::Color(p.bg_panel)),
            border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .into()
}
