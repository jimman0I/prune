//! The help strip at the top of every screen, in the same place on each:
//! Explain, Recommended, and in Simple the advanced controls folded under More
//! options. What Recommended says is gathered by `app/advice.rs`.
use std::collections::HashSet;

use iced::widget::{Column, column, container, mouse_area, row, space};
use iced::{Alignment, Background, Border, Element, Length, Padding, font, mouse};
use prune_core::i18n::Catalog;
use prune_core::interface::{self, Mode};
use prune_core::settings::Settings;

use crate::access::Item;
use crate::applications::view::PAGE_PAD_X;
use crate::applications::widgets::{checkbox, ghost, ghost_box, plain};
use crate::deep_clean::parts::scroll;
use crate::reading::reading;
use crate::screen::{Screen, geist};
use crate::theme::Palette;
use crate::uninstall::view::label;

/// As wide as a line is comfortable to read.
const WIDTH: f32 = 720.0;
/// The most the recommendations take before they scroll.
const LIST: f32 = 200.0;

/// What a recommendation's own button does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Act {
    Open(Screen),
    /// Look for what a program that is gone left behind, to review it.
    Remove(String),
    /// Look for a suggested app in the Installer.
    Search(String),
    /// Switch off the ticked startup programs.
    TurnOff,
    /// Show what is folded, where a recommendation leans on it.
    Unfold,
}

/// A button: what it shows, and what it is called where its line cannot be seen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Button {
    pub word: String,
    pub spoken: String,
    pub act: Act,
}

/// One recommendation. An empty title is a button on its own.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Line {
    pub title: String,
    pub why: Option<String>,
    /// A box to untick it by: the id and whether it is ticked.
    pub tick: Option<(String, bool)>,
    pub button: Option<Button>,
}

impl Line {
    pub fn said(title: String) -> Self {
        Line { title, ..Line::default() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Msg {
    Explain,
    Recommend,
    More,
    Tick(String),
    Do(Act),
}

#[derive(Debug, Default)]
pub struct Guide {
    /// The explanation is showing.
    pub open: bool,
    /// Simple: the advanced controls of this screen are showing.
    pub unfolded: bool,
    /// Recommended is showing.
    pub advising: bool,
    /// Suggested things the person took the tick off.
    pub unticked: HashSet<String>,
    at: Option<(Screen, Mode)>,
}

impl Guide {
    /// Keeps up with the screen that is showing. A new one starts folded. Simple
    /// shows what it recommends on arrival, and explains a screen by itself the
    /// first time; `true` when that was written down and wants saving.
    /// Whether this is another screen, or the other mode, than the last one.
    pub fn arriving(&self, screen: Screen, settings: &Settings) -> bool {
        self.at != Some((screen, interface::mode(settings)))
    }

    pub fn follow(&mut self, screen: Screen, settings: &mut Settings) -> bool {
        let mode = interface::mode(settings);
        if self.at == Some((screen, mode)) {
            return false;
        }
        self.at = Some((screen, mode));
        self.unfolded = false;
        self.unticked.clear();
        self.advising = mode == Mode::Simple && !matches!(screen, Screen::Settings | Screen::Features);
        self.open = mode == Mode::Simple && interface::first_visit(settings, screen.key());
        self.open
    }

    pub fn update(&mut self, msg: &Msg) {
        match msg {
            Msg::Explain => self.open = !self.open,
            Msg::Recommend => self.advising = !self.advising,
            Msg::More => self.unfolded = !self.unfolded,
            Msg::Tick(id) => {
                if !self.unticked.remove(id) {
                    self.unticked.insert(id.clone());
                }
            }
            Msg::Do(Act::Unfold) => self.unfolded = true,
            Msg::Do(_) => {}
        }
    }

    /// The strip's buttons: each one's word, whether it is on, and its message.
    fn choices(&self, screen: Screen, folds: bool, catalog: &Catalog) -> Vec<(String, bool, Msg)> {
        let word = |key: &str| catalog.t(key, &[]);
        let mut out = vec![(word("guide.explain"), self.open, Msg::Explain)];
        // Settings and the features' cards have nothing to recommend.
        if !matches!(screen, Screen::Settings | Screen::Features) {
            out.push((word("guide.recommended"), self.advising, Msg::Recommend));
        }
        if folds {
            let key = if self.unfolded { "guide.less" } else { "guide.more" };
            out.push((word(key), self.unfolded, Msg::More));
        }
        out
    }
}

fn about(screen: Screen, catalog: &Catalog) -> String {
    catalog.t(&format!("guide.about.{}", screen.key()), &[])
}

/// The strip for a screen reader, in the order it is drawn.
pub fn access(guide: &Guide, screen: Screen, folds: bool, catalog: &Catalog, advice: &[Line]) -> Vec<Item<Msg>> {
    let choices = guide.choices(screen, folds, catalog);
    let mut out: Vec<Item<Msg>> = choices.into_iter().map(|(word, _, msg)| Item::button(word, Some(msg))).collect();
    if guide.open {
        out.push(Item::live(about(screen, catalog)));
    }
    for line in advice {
        let reason = line.why.clone().unwrap_or_default();
        if let Some((id, ticked)) = &line.tick {
            let tick = Some(Msg::Tick(id.clone()));
            out.push(Item::check(line.title.clone(), (*ticked).into(), tick).about(reason));
        } else if !line.title.is_empty() {
            let item = Item::text(line.title.clone());
            out.push(if reason.is_empty() { item } else { item.about(reason) });
        }
        if let Some(b) = &line.button {
            out.push(Item::button(b.spoken.clone(), Some(Msg::Do(b.act.clone()))));
        }
    }
    out
}

fn panel<'a>(content: impl Into<Element<'a, Msg>>, p: &'static Palette) -> Element<'a, Msg> {
    container(content)
        .width(Length::Fill)
        .padding([12, 16])
        .style(move |_| container::Style {
            background: Some(Background::Color(p.bg_panel)),
            border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .into()
}

fn entry<'a>(line: &Line, p: &'static Palette) -> Element<'a, Msg> {
    let mut words = Column::new().spacing(2).width(Length::Fill);
    if !line.title.is_empty() {
        words = words.push(label(line.title.clone(), 13.5, p.text_primary).font(geist(font::Weight::Medium)));
    }
    if let Some(why) = &line.why {
        words = words.push(label(why.clone(), 12.5, p.text_secondary));
    }
    let mut out = row![].spacing(12).align_y(Alignment::Center);
    match &line.tick {
        Some((id, ticked)) => {
            let tick = Msg::Tick(id.clone());
            // The words tick it too: the box alone is a small thing to hit.
            let words = mouse_area(words).on_press(tick.clone()).interaction(mouse::Interaction::Pointer);
            out = out.push(checkbox(*ticked, true, tick, p)).push(words);
        }
        None => out = out.push(words),
    }
    if let Some(b) = &line.button {
        out = out.push(ghost(b.word.clone(), 12.0, true, Some(Msg::Do(b.act.clone())), p));
    }
    out.into()
}

pub fn view<'a>(
    guide: &Guide,
    screen: Screen,
    folds: bool,
    catalog: &'a Catalog,
    advice: &[Line],
    p: &'static Palette,
) -> Element<'a, Msg> {
    let mut buttons = row![space().width(Length::Fill)].spacing(8).align_y(Alignment::Center);
    for (word, on, msg) in guide.choices(screen, folds, catalog) {
        let ink = if on { p.accent_primary } else { p.text_primary };
        let face = plain(word, 12.5).color(ink).font(geist(font::Weight::Medium));
        buttons = buttons.push(ghost_box(face, Some(msg), p));
    }
    let mut out = column![buttons].spacing(10);
    if guide.open {
        out = out.push(panel(reading(label(about(screen, catalog), 13.5, p.text_primary), WIDTH), p));
    }
    if !advice.is_empty() {
        let list = column(advice.iter().map(|line| entry(line, p))).spacing(12).width(Length::Fill);
        out = out.push(panel(container(scroll(list, p)).max_height(LIST), p));
    }
    let pad = Padding { top: 10.0, right: PAGE_PAD_X, bottom: 0.0, left: PAGE_PAD_X };
    container(out).padding(pad).width(Length::Fill).into()
}
