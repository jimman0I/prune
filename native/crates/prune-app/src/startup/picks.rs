//! "Recommended" for startup programs: the known ones that can wait, each with
//! its reason. Nothing is switched until the person presses Turn off.
use iced::widget::{column, container, mouse_area, row, space};
use iced::{Alignment, Element, Length, font, mouse};
use prune_core::i18n::Catalog;
use prune_core::startup::model::Item as Entry;
use prune_core::startup::recommended::{Why, why};

use crate::access::Item;
use crate::applications::widgets::{checkbox, ghost};
use crate::dashboard::page::small_primary;
use crate::deep_clean::parts::{scroll, sheet};
use crate::screen::geist;
use crate::uninstall::view::{Ctx, label};

const WIDTH: f32 = 520.0;
const PAD: f32 = 24.0;
/// The most the list takes before it scrolls.
const LIST: f32 = 300.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Msg {
    Tick(String),
    TurnOff,
    Close,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub id: String,
    pub name: String,
    pub why: Why,
    pub ticked: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picks {
    pub lines: Vec<Line>,
}

/// The entries of `items` that can wait, all ticked.
pub fn lines(items: &[Entry]) -> Vec<Line> {
    let line = |i: &Entry| Some(Line { id: i.id.clone(), name: i.name.clone(), why: why(i)?, ticked: true });
    items.iter().filter_map(line).collect()
}

impl Picks {
    /// `None` where nothing can wait.
    pub fn of(items: &[Entry]) -> Option<Self> {
        let lines = lines(items);
        (!lines.is_empty()).then_some(Self { lines })
    }

    pub fn tick(&mut self, id: &str) {
        if let Some(line) = self.lines.iter_mut().find(|l| l.id == id) {
            line.ticked = !line.ticked;
        }
    }

    pub fn ticked(&self) -> Vec<String> {
        self.lines.iter().filter(|l| l.ticked).map(|l| l.id.clone()).collect()
    }
}

fn word(c: &Ctx, key: &str) -> String {
    c.catalog.t(&format!("startup.recommended.{key}"), &[])
}

pub fn title(c: &Ctx) -> String {
    word(c, "title")
}

pub fn reason(catalog: &Catalog, why: Why) -> String {
    let key = match why {
        Why::Chat => "chat",
        Why::Games => "games",
        Why::Music => "music",
    };
    catalog.t(&format!("startup.recommended.{key}"), &[])
}

/// The mark on an entry that can wait, saying what is recommended for it.
pub fn mark_words(item: &Entry, catalog: &Catalog) -> Option<String> {
    why(item)?;
    let word = |key: &str| catalog.t(key, &[]);
    Some(format!("{}: {}", word("guide.recommended"), word("startup.recommended.turnOff")))
}

fn cancel(c: &Ctx) -> String {
    c.catalog.t("startup.add.cancel", &[])
}

pub fn view<'a>(d: &'a Picks, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let head = column![
        label(title(&c), 20.0, p.text_primary).font(geist(font::Weight::Semibold)),
        label(word(&c, "intro"), 13.0, p.text_secondary),
    ]
    .spacing(6);
    let list = column(d.lines.iter().map(|line| {
        let words = column![
            label(line.name.clone(), 13.5, p.text_primary).font(geist(font::Weight::Medium)),
            label(reason(c.catalog, line.why), 12.5, p.text_secondary),
        ]
        .spacing(2)
        .width(Length::Fill);
        // The words tick it too: the box alone is a small thing to hit.
        let words = mouse_area(words).on_press(Msg::Tick(line.id.clone())).interaction(mouse::Interaction::Pointer);
        row![checkbox(line.ticked, true, Msg::Tick(line.id.clone()), p), words].spacing(12).into()
    }))
    .spacing(14)
    .width(Length::Fill);
    let go = (!d.ticked().is_empty()).then_some(Msg::TurnOff);
    let buttons = row![
        space().width(Length::Fill),
        ghost(cancel(&c), 12.0, true, Some(Msg::Close), p),
        small_primary(word(&c, "turnOff"), go, p),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let all = column![head, container(scroll(list, p)).max_height(LIST), buttons].spacing(20);
    sheet(container(all).padding(PAD), WIDTH, 560.0, c.glass)
}

pub fn access(d: &Picks, c: &Ctx) -> Vec<Item<Msg>> {
    let mut out = vec![Item::live(word(c, "intro"))];
    out.extend(d.lines.iter().map(|line| {
        Item::check(line.name.clone(), line.ticked.into(), Some(Msg::Tick(line.id.clone())))
            .about(reason(c.catalog, line.why))
    }));
    out.push(Item::button(cancel(c), Some(Msg::Close)));
    out.push(Item::button(word(c, "turnOff"), (!d.ticked().is_empty()).then_some(Msg::TurnOff)));
    out
}
