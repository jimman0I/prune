//! The help strip at the top of every screen, in the same place on each:
//! Explain, and in Simple the advanced controls folded under More options.
//! Nothing in it speaks until it is asked.
use iced::widget::{column, container, row, space};
use iced::{Alignment, Background, Border, Element, Length, Padding, font};
use prune_core::i18n::Catalog;
use prune_core::interface::{self, Mode};
use prune_core::settings::Settings;

use crate::access::Item;
use crate::applications::view::PAGE_PAD_X;
use crate::applications::widgets::{ghost_box, plain};
use crate::arrange;
use crate::layout::{self, Part, Sizing};
use crate::reading::reading;
use crate::screen::{Screen, geist};
use crate::theme::Palette;
use crate::uninstall::view::label;

/// From the top of the page to just under the strip's buttons.
const STRIP: f32 = 52.0;
/// As wide as a line is comfortable to read.
const WIDTH: f32 = 720.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    Explain,
    More,
    /// Opens the layout editor, and Done.
    Arrange,
    /// One place up (`-1`) or down (`1`).
    Shift(Part, &'static str, i8),
    /// The group at this place in the editor, one up or down.
    ShiftGroup(usize, i8),
    /// Hides a card or a column, or shows it again.
    Show(Part, &'static str),
    /// Half width, or full again.
    Half(&'static str),
    /// A panel made small, medium or large.
    Size(&'static str, Sizing),
    /// Prune's own layout.
    Reset,
}

#[derive(Debug, Default)]
pub struct Guide {
    /// The explanation is showing.
    pub open: bool,
    /// Simple: the advanced controls of this screen are showing.
    pub unfolded: bool,
    /// The layout editor is open.
    pub arranging: bool,
    at: Option<(Screen, Mode)>,
}

impl Guide {
    /// Whether this is another screen, or the other mode, than the last one.
    pub fn arriving(&self, screen: Screen, settings: &Settings) -> bool {
        self.at != Some((screen, interface::mode(settings)))
    }

    /// Keeps up with the screen that is showing. A new one starts folded and
    /// with its explanation put away.
    pub fn follow(&mut self, screen: Screen, settings: &Settings) {
        if self.arriving(screen, settings) {
            self.at = Some((screen, interface::mode(settings)));
            (self.open, self.unfolded, self.arranging) = (false, false, false);
        }
    }

    pub fn update(&mut self, msg: Msg) {
        match msg {
            Msg::Explain => self.open = !self.open,
            Msg::More => self.unfolded = !self.unfolded,
            Msg::Arrange => self.arranging = !self.arranging,
            // What is kept is the app's to change.
            Msg::Shift(..) | Msg::ShiftGroup(..) | Msg::Show(..) | Msg::Half(..) | Msg::Size(..) | Msg::Reset => {}
        }
    }

    /// The strip's buttons: each one's word, whether it is on, and its message.
    fn choices(&self, screen: Screen, folds: bool, catalog: &Catalog) -> Vec<(String, bool, Msg)> {
        let word = |key: &str| catalog.t(key, &[]);
        let mut out = vec![(word("guide.explain"), self.open, Msg::Explain)];
        if layout::arrangeable(screen) {
            out.push((word("layout.button"), self.arranging, Msg::Arrange));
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
pub fn access(
    guide: &Guide,
    screen: Screen,
    folds: bool,
    settings: &Settings,
    groups: &arrange::Groups,
    catalog: &Catalog,
) -> Vec<Item<Msg>> {
    let choices = guide.choices(screen, folds, catalog);
    let mut out: Vec<Item<Msg>> = choices.into_iter().map(|(word, _, msg)| Item::button(word, Some(msg))).collect();
    if guide.open {
        out.push(Item::live(about(screen, catalog)));
    }
    if guide.arranging {
        out.extend(arrange::access(settings, screen, groups, folds && !guide.unfolded, catalog));
    }
    out
}

/// Edit layout's editor while it is open: under its button, over the page,
/// which stays where it is.
pub fn editor<'a>(
    guide: &Guide,
    screen: Screen,
    folds: bool,
    settings: &Settings,
    groups: &arrange::Groups,
    catalog: &'a Catalog,
    p: &'static Palette,
) -> Option<Element<'a, Msg>> {
    guide.arranging.then(|| {
        let panel = arrange::view(settings, screen, groups, folds && !guide.unfolded, catalog, p);
        let pad = Padding { top: STRIP, right: PAGE_PAD_X, bottom: 0.0, left: PAGE_PAD_X };
        container(panel).padding(pad).width(Length::Fill).into()
    })
}

pub fn view<'a>(
    guide: &Guide,
    screen: Screen,
    folds: bool,
    catalog: &'a Catalog,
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
        let words = reading(label(about(screen, catalog), 13.5, p.text_primary), WIDTH);
        let panel = container(words).width(Length::Fill).padding([12, 16]).style(move |_| container::Style {
            background: Some(Background::Color(p.bg_panel)),
            border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        });
        out = out.push(panel);
    }
    let pad = Padding { top: 10.0, right: PAGE_PAD_X, bottom: 0.0, left: PAGE_PAD_X };
    container(out).padding(pad).width(Length::Fill).into()
}
