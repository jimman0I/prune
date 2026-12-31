//! What's new (3.x `WhatsNewDialog.jsx`): what this version brought, and a way
//! to each of it.
use iced::widget::{Column, column, container, row, space, stack};
use iced::{Alignment, Border, Element, Length, font};
use prune_core::i18n::{Catalog, FluentValue};
use prune_core::whats_new::{Card, Entry, Place};

use crate::access::Item;
use crate::applications::widgets::icon;
use crate::dashboard::page::{small, small_primary};
use crate::deep_clean::parts::{scroll, sheet};
use crate::rail;
use crate::screen::{Screen, geist};
use crate::theme::Palette;
use crate::uninstall::view::{Ctx, label};

const WIDTH: f32 = 720.0;
const GAP: f32 = 12.0;
const PAD: f32 = 17.0;
/// A Show me button and the room above it.
const BUTTON: f32 = 40.0;
/// Rest: a moon.
const MOON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M20.5 14.2A8.5 8.5 0 1 1 9.8 3.5a6.8 6.8 0 0 0 10.7 10.7z"/></svg>"##;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    Show(Place),
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WhatsNew {
    pub entry: &'static Entry,
    /// It came by itself after an update, and has then been seen when it closes.
    pub unasked: bool,
}

impl WhatsNew {
    pub fn title(&self, catalog: &Catalog) -> String {
        let (a, b) = self.entry.version;
        catalog.t("whatsNewV3.ui.title", &[("a", FluentValue::from(format!("{a}.{b}")))])
    }

    fn words(&self, card: &Card, part: &str, catalog: &Catalog) -> String {
        catalog.t(&format!("{}.cards.{}.{part}", self.entry.namespace, card.id), &[])
    }
}

fn mark<'a>(card: &Card, p: &'static Palette) -> Element<'a, Msg> {
    let screen = match card.place {
        Some(Place::Dashboard) => Screen::Dashboard,
        Some(Place::Applications) => Screen::Applications,
        Some(Place::Quarantine) => Screen::Quarantine,
        Some(Place::SettingsGeneral) => Screen::Settings,
        Some(Place::Features) => Screen::Features,
        Some(Place::Appearance) => Screen::Settings,
        Some(Place::DiskMap) => Screen::DiskMap,
        Some(Place::DeepClean) => Screen::DeepClean,
        Some(Place::Organizer) => Screen::Organizer,
        Some(Place::FreshSetup) => Screen::FreshSetup,
        None => return icon(MOON, 20.0, p.accent_primary),
    };
    rail::screen_icon(screen, 20.0, p.accent_primary)
}

/// Two cards side by side, as tall as the taller one: the words are laid out
/// first, and the frames and buttons over them take that height.
fn pair<'a>(d: &WhatsNew, cards: &[Card], c: &Ctx) -> Element<'a, Msg> {
    let p = c.palette;
    let (mut words, mut frames) = (row![].spacing(GAP), row![].spacing(GAP));
    let any = cards.iter().any(|card| card.place.is_some());
    for card in cards {
        let title = label(d.words(card, "title", c.catalog), 14.0, p.text_primary)
            .font(geist(font::Weight::Medium))
            .width(Length::Fill);
        let about = label(d.words(card, "description", c.catalog), 12.5, p.text_secondary).width(Length::Fill);
        let said = column![row![mark(card, p), title].spacing(10).align_y(Alignment::Center), about].spacing(6);
        let room = space().height(if any { BUTTON } else { 0.0 });
        words = words.push(container(column![said, room]).padding(PAD).width(Length::Fill));
        let show = card.place.map(|place| small(c.catalog.t("whatsNewV3.ui.showMe", &[]), Some(Msg::Show(place)), p));
        let frame = container(show.unwrap_or_else(|| space().into())).padding(PAD).align_bottom(Length::Fill);
        frames = frames.push(frame.width(Length::Fill).style(move |_| container::Style {
            border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        }));
    }
    if cards.len() == 1 {
        words = words.push(space().width(Length::Fill));
        frames = frames.push(space().width(Length::Fill));
    }
    stack![words, frames].width(Length::Fill).into()
}

pub fn view<'a>(d: &'a WhatsNew, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let title = label(d.title(c.catalog), 22.0, p.text_primary).font(geist(font::Weight::Semibold));
    let intro = label(c.catalog.t("whatsNewV3.ui.intro", &[]), 13.0, p.text_secondary);
    let cards: Column<'a, Msg> = column(d.entry.cards.chunks(2).map(|two| pair(d, two, &c))).spacing(GAP);
    let got = small_primary(c.catalog.t("whatsNewV3.ui.gotIt", &[]), Some(Msg::Close), p);
    let all = column![
        container(column![title, intro].spacing(6)).padding([0.0, 24.0]),
        scroll(container(cards).padding([0.0, 24.0]), p),
        container(got).padding([0.0, 24.0]).align_right(Length::Fill),
    ]
    .spacing(20);
    sheet(container(all).padding([24.0, 0.0]), WIDTH, 720.0, c.glass)
}

pub fn access(d: &WhatsNew, c: &Ctx) -> Vec<Item<Msg>> {
    let t = |key: &str| c.catalog.t(&format!("whatsNewV3.ui.{key}"), &[]);
    let mut out = vec![Item::text(t("intro"))];
    for card in d.entry.cards {
        let title = d.words(card, "title", c.catalog);
        let mut has = vec![Item::text(d.words(card, "description", c.catalog))];
        if let Some(place) = card.place {
            has.push(Item::button(t("showMe"), Some(Msg::Show(place))).about(title.clone()));
        }
        out.push(Item::group(title, has));
    }
    out.push(Item::button(t("gotIt"), Some(Msg::Close)));
    out
}
