//! The help strip at the top of every screen, in the same place on each:
//! Explain, and in Simple the advanced controls folded under More options.
use iced::widget::{column, container, row, space};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use prune_core::i18n::Catalog;
use prune_core::interface::{self, Mode};
use prune_core::settings::Settings;

use crate::access::Item;
use crate::applications::view::PAGE_PAD_X;
use crate::applications::widgets::ghost;
use crate::reading::reading;
use crate::screen::Screen;
use crate::theme::Palette;
use crate::uninstall::view::label;

/// As wide as a line is comfortable to read.
const WIDTH: f32 = 720.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Explain,
    More,
}

#[derive(Debug, Default)]
pub struct Guide {
    /// The explanation is showing.
    pub open: bool,
    /// Simple: the advanced controls of this screen are showing.
    pub unfolded: bool,
    at: Option<(Screen, Mode)>,
}

impl Guide {
    /// Keeps up with the screen that is showing. A new one starts folded, and
    /// Simple explains it by itself the first time; `true` when that was
    /// written down and the settings want saving.
    pub fn follow(&mut self, screen: Screen, settings: &mut Settings) -> bool {
        let mode = interface::mode(settings);
        if self.at == Some((screen, mode)) {
            return false;
        }
        self.at = Some((screen, mode));
        self.unfolded = false;
        self.open = mode == Mode::Simple && interface::first_visit(settings, screen.key());
        self.open
    }

    pub fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Explain => self.open = !self.open,
            Msg::More => self.unfolded = !self.unfolded,
        }
    }
}

/// The buttons, the main one last.
fn choices(guide: &Guide, screen: Screen, mode: Mode, catalog: &Catalog) -> Vec<(String, bool, Msg)> {
    let mut out = Vec::new();
    // Settings has nothing to fold.
    if mode == Mode::Simple && screen != Screen::Settings {
        let key = if guide.unfolded { "guide.less" } else { "guide.more" };
        out.push((catalog.t(key, &[]), guide.unfolded, Msg::More));
    }
    out.push((catalog.t("guide.explain", &[]), guide.open, Msg::Explain));
    out
}

fn about(screen: Screen, catalog: &Catalog) -> String {
    catalog.t(&format!("guide.about.{}", screen.key()), &[])
}

/// The strip for a screen reader, in the order it is drawn.
pub fn access(guide: &Guide, screen: Screen, mode: Mode, catalog: &Catalog) -> Vec<Item<Msg>> {
    let button = |(word, _, msg): (String, bool, Msg)| Item::button(word, Some(msg));
    let mut items: Vec<Item<Msg>> = choices(guide, screen, mode, catalog).into_iter().map(button).collect();
    if guide.open {
        items.push(Item::live(about(screen, catalog)));
    }
    items
}

pub fn view<'a>(
    guide: &Guide,
    screen: Screen,
    mode: Mode,
    catalog: &'a Catalog,
    p: &'static Palette,
) -> Element<'a, Msg> {
    let mut buttons = row![space().width(Length::Fill)].spacing(8).align_y(Alignment::Center);
    for (word, on, msg) in choices(guide, screen, mode, catalog) {
        buttons = buttons.push(ghost(word, 12.5, on, Some(msg), p));
    }
    let mut out = column![buttons].spacing(10);
    if guide.open {
        let words = reading(label(about(screen, catalog), 13.5, p.text_primary), WIDTH);
        out = out.push(container(words).width(Length::Fill).padding([12, 16]).style(move |_| container::Style {
            background: Some(Background::Color(p.bg_panel)),
            border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        }));
    }
    let pad = Padding { top: 10.0, right: PAGE_PAD_X, bottom: 0.0, left: PAGE_PAD_X };
    container(out).padding(pad).width(Length::Fill).into()
}
