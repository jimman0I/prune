//! The one question: Simple or Full. Asked once, with an answer already
//! selected, and changed in Settings at any time.
use iced::widget::{column, container, row, space};
use iced::{Alignment, Element, Length, font};
use prune_core::interface::Mode;

use crate::access::Item;
use crate::dashboard::page::small_primary;
use crate::deep_clean::parts::sheet;
use crate::screen::geist;
use crate::soft::{Face, Look, SoftButton};
use crate::uninstall::view::{Ctx, label};

const WIDTH: f32 = 560.0;
const GAP: f32 = 12.0;
const PAD: f32 = 24.0;
const CARD_PAD: f32 = 16.0;
/// A card's words. A button is as big as what is in it, so both say how big:
/// half the sheet, and room for a name and three lines.
const WORDS_WIDTH: f32 = (WIDTH - 2.0 * PAD - GAP) / 2.0 - 2.0 * CARD_PAD;
const WORDS_HEIGHT: f32 = 80.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    Pick(Mode),
    Continue,
    /// Escape or a click beside it: the suggested answer is kept.
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModeChoice {
    pub picked: Mode,
}

/// The two answers, each with the catalog's word for it.
const ANSWERS: [(Mode, &str); 2] = [(Mode::Simple, "simple"), (Mode::Full, "full")];

pub fn title(c: &Ctx) -> String {
    c.catalog.t("modeChoice.title", &[])
}

fn answer<'a>(mode: Mode, word: &str, picked: Mode, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let face = |fill, border| Face { fill, border, ink: p.text_primary };
    let look = Look {
        rest: face(iced::Color::TRANSPARENT, p.border_subtle),
        hover: face(p.surface_hover, p.border_hover),
        press: face(p.surface_strong, p.border_hover),
        selected: Some(face(p.accent_primary_soft, p.accent_primary)),
        border_width: 1.0,
        radius: 12.0,
    };
    let name = label(c.catalog.t(&format!("modeChoice.{word}"), &[]), 14.0, p.text_primary)
        .font(geist(font::Weight::Semibold));
    let about = label(c.catalog.t(&format!("modeChoice.{word}About"), &[]), 12.5, p.text_secondary);
    let words = column![name, about.width(Length::Fill)].spacing(6).width(Length::Fill);
    SoftButton::new(container(words).width(WORDS_WIDTH).height(WORDS_HEIGHT), look)
        .selected(mode == picked)
        .padding(CARD_PAD)
        .on_press(Msg::Pick(mode))
        .into()
}

pub fn view<'a>(d: &ModeChoice, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let head = column![
        label(title(&c), 20.0, p.text_primary).font(geist(font::Weight::Semibold)),
        label(c.catalog.t("modeChoice.intro", &[]), 13.0, p.text_secondary),
    ]
    .spacing(6);
    let answers = row(ANSWERS.map(|(mode, word)| answer(mode, word, d.picked, &c))).spacing(GAP);
    let go = small_primary(c.catalog.t("modeChoice.continue", &[]), Some(Msg::Continue), p);
    let all = column![head, answers, row![space().width(Length::Fill), go].align_y(Alignment::Center)].spacing(20);
    sheet(container(all).padding(PAD), WIDTH, 400.0, c.glass)
}

pub fn access(d: &ModeChoice, c: &Ctx) -> Vec<Item<Msg>> {
    // It comes by itself, so it says by itself what it is asking.
    let mut out = vec![Item::live(c.catalog.t("modeChoice.intro", &[]))];
    out.extend(ANSWERS.map(|(mode, word)| {
        let name = c.catalog.t(&format!("modeChoice.{word}"), &[]);
        let about = c.catalog.t(&format!("modeChoice.{word}About"), &[]);
        Item::radio(name, mode == d.picked, Some(Msg::Pick(mode))).about(about)
    }));
    out.push(Item::button(c.catalog.t("modeChoice.continue", &[]), Some(Msg::Continue)));
    out
}
