//! The Games shelf and the Game analyzer each offer the other once, when first
//! switched on. Whatever the answer, it is not asked again.
use iced::widget::{column, container, row, space};
use iced::{Alignment, Element, Length, font};

use crate::access::Item;
use crate::applications::widgets::ghost;
use crate::dashboard::page::small_primary;
use crate::deep_clean::parts::sheet;
use crate::screen::{Screen, geist};
use crate::uninstall::view::{Ctx, label};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    Add,
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Offer {
    /// The one being offered.
    pub screen: Screen,
}

/// What to offer when `added` is switched on, and the setting that says it was.
pub fn other(added: Screen) -> Option<(Screen, &'static str)> {
    match added {
        Screen::Games => Some((Screen::GameAnalyzer, "offeredFromGames")),
        Screen::GameAnalyzer => Some((Screen::Games, "offeredFromGameAnalyzer")),
        _ => None,
    }
}

impl Offer {
    fn key(&self, part: &str) -> String {
        let which = if self.screen == Screen::Games { "games" } else { "analyzer" };
        format!("offer.{which}{part}")
    }

    pub fn title(&self, c: &prune_core::i18n::Catalog) -> String {
        c.t(&self.key("Title"), &[])
    }
}

pub fn view<'a>(d: &Offer, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let head = column![
        label(d.title(c.catalog), 20.0, p.text_primary).font(geist(font::Weight::Semibold)),
        label(c.catalog.t(&d.key("About"), &[]), 13.0, p.text_secondary),
    ]
    .spacing(6);
    let no = ghost(c.catalog.t("offer.no", &[]), 12.5, false, Some(Msg::Close), p);
    let yes = small_primary(c.catalog.t("offer.add", &[]), Some(Msg::Add), p);
    let buttons = row![space().width(Length::Fill), no, yes].spacing(8).align_y(Alignment::Center);
    sheet(container(column![head, buttons].spacing(20)).padding(24), 440.0, 240.0, c.glass)
}

pub fn access(d: &Offer, c: &Ctx) -> Vec<Item<Msg>> {
    // It comes by itself, so it says by itself what it is asking.
    vec![
        Item::live(c.catalog.t(&d.key("About"), &[])),
        Item::button(c.catalog.t("offer.add", &[]), Some(Msg::Add)),
        Item::button(c.catalog.t("offer.no", &[]), Some(Msg::Close)),
    ]
}
