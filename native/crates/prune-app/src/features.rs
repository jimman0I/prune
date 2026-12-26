//! The More features tab: one card for each optional feature, with a picture and
//! a line, a look at it with made-up data, and Add or Remove. A look is the
//! feature's own screen under a bar that says so; nothing on it does anything.
use iced::widget::{Column, column, container, responsive, row, space, text};
use iced::{Alignment, Background, Border, Element, Length, font};
use prune_core::interface::{self, Modules};

use crate::access::Item;
use crate::analyzer::Analyzer;
use crate::applications::view::{PAGE_PAD_X, page_padding};
use crate::applications::widgets::ghost;
use crate::broken_links::BrokenLinks;
use crate::deep_clean::parts;
use crate::disk_map::Ctx;
use crate::duplicates::Duplicates;
use crate::fresh::Fresh;
use crate::games::Games;
use crate::installer::Installer;
use crate::organizer::Organizer;
use crate::quarantine::state::Quarantine;
use crate::rail::screen_art;
use crate::reading::reading;
use crate::report::Sheet;
use crate::restore::Restore;
use crate::scheduled::Scheduled;
use crate::screen::{Screen, geist};
use crate::similar::Similar;
use crate::theme::Palette;
use crate::uninstall::view::{label, primary};
use crate::watch::Watch;

pub const PAGE_ID: &str = "features-page";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    Preview(Screen),
    Add(Screen),
    Remove(Screen),
    /// From a look, to the cards.
    Back,
}

/// A feature being looked at: its screen's own state, filled with made-up data.
#[derive(Debug)]
pub enum Preview {
    Duplicates(Box<Duplicates>),
    Quarantine(Box<Quarantine>),
    Broken(Box<BrokenLinks>),
    Installer(Box<Installer>),
    Updates(Box<Installer>),
    Games(Box<Games>),
    Restore(Box<Restore>),
    Organizer(Box<Organizer>),
    Scheduled(Box<Scheduled>),
    Watch(Box<Watch>),
    Sheet(Box<Sheet>),
    Similar(Box<Similar>),
    Analyzer(Box<Analyzer>),
    Fresh(Box<Fresh>),
}

impl Preview {
    pub fn of(screen: Screen) -> Option<Preview> {
        Some(match screen {
            Screen::Duplicates => Preview::Duplicates(Box::new(Duplicates::preview())),
            Screen::Quarantine => Preview::Quarantine(Box::new(Quarantine::preview())),
            Screen::BrokenShortcuts => Preview::Broken(Box::new(BrokenLinks::preview())),
            Screen::Installer => Preview::Installer(Box::new(Installer::preview())),
            Screen::Updates => Preview::Updates(Box::new(Installer::preview_updates())),
            Screen::Games => Preview::Games(Box::new(Games::preview())),
            Screen::RestorePoints => Preview::Restore(Box::new(Restore::preview())),
            Screen::Organizer => Preview::Organizer(Box::new(Organizer::preview())),
            Screen::ScheduledClean => Preview::Scheduled(Box::new(Scheduled::preview())),
            Screen::StorageWatch => Preview::Watch(Box::new(Watch::preview())),
            Screen::StorageReport => Preview::Sheet(Box::new(Sheet::preview())),
            Screen::SimilarPhotos => Preview::Similar(Box::new(Similar::preview())),
            Screen::GameAnalyzer => Preview::Analyzer(Box::new(Analyzer::preview())),
            Screen::FreshSetup => Preview::Fresh(Box::new(Fresh::preview())),
            _ => return None,
        })
    }

    pub fn screen(&self) -> Screen {
        match self {
            Preview::Duplicates(_) => Screen::Duplicates,
            Preview::Quarantine(_) => Screen::Quarantine,
            Preview::Broken(_) => Screen::BrokenShortcuts,
            Preview::Installer(_) => Screen::Installer,
            Preview::Updates(_) => Screen::Updates,
            Preview::Games(_) => Screen::Games,
            Preview::Restore(_) => Screen::RestorePoints,
            Preview::Organizer(_) => Screen::Organizer,
            Preview::Scheduled(_) => Screen::ScheduledClean,
            Preview::Watch(_) => Screen::StorageWatch,
            Preview::Sheet(_) => Screen::StorageReport,
            Preview::Similar(_) => Screen::SimilarPhotos,
            Preview::Analyzer(_) => Screen::GameAnalyzer,
            Preview::Fresh(_) => Screen::FreshSetup,
        }
    }
}

/// The optional features, in the side bar's order.
pub const OPTIONAL: [Screen; 14] = [
    Screen::Quarantine,
    Screen::Duplicates,
    Screen::BrokenShortcuts,
    Screen::Installer,
    Screen::Updates,
    Screen::Games,
    Screen::RestorePoints,
    Screen::Organizer,
    Screen::ScheduledClean,
    Screen::StorageWatch,
    Screen::StorageReport,
    Screen::SimilarPhotos,
    Screen::GameAnalyzer,
    Screen::FreshSetup,
];

/// The setting that says whether `screen` was added.
pub fn setting(screen: Screen) -> Option<&'static str> {
    match screen {
        Screen::Duplicates => Some(interface::DUPLICATES),
        Screen::Quarantine => Some(interface::QUARANTINE),
        Screen::BrokenShortcuts => Some(interface::BROKEN_SHORTCUTS),
        Screen::Installer => Some(interface::INSTALLER),
        Screen::Updates => Some(interface::UPDATES),
        Screen::Games => Some(interface::GAMES),
        Screen::RestorePoints => Some(interface::RESTORE_POINTS),
        Screen::Organizer => Some(interface::ORGANIZER),
        Screen::ScheduledClean => Some(interface::SCHEDULED_CLEAN),
        Screen::StorageWatch => Some(interface::STORAGE_WATCH),
        Screen::StorageReport => Some(interface::STORAGE_REPORT),
        Screen::SimilarPhotos => Some(interface::SIMILAR_PHOTOS),
        Screen::GameAnalyzer => Some(interface::GAME_ANALYZER),
        Screen::FreshSetup => Some(interface::FRESH_SETUP),
        _ => None,
    }
}

/// The catalog key of the card's one line.
fn about(screen: Screen) -> &'static str {
    match screen {
        Screen::Duplicates => "modules.duplicates",
        Screen::Quarantine => "modules.quarantine",
        Screen::BrokenShortcuts => "modules.brokenShortcuts",
        Screen::RestorePoints => "modules.restorePoints",
        Screen::Organizer => "modules.organizer",
        Screen::ScheduledClean => "modules.scheduledClean",
        Screen::StorageWatch => "modules.storageWatch",
        Screen::StorageReport => "modules.storageReport",
        Screen::SimilarPhotos => "modules.similarPhotos",
        Screen::GameAnalyzer => "modules.gameAnalyzer",
        Screen::FreshSetup => "modules.freshSetup",
        Screen::Games => "modules.games",
        Screen::Updates => "modules.updates",
        _ => "modules.installer",
    }
}

fn added(on: Modules, screen: Screen) -> bool {
    screen.is_on(on)
}

/// Said of a feature where its card cannot be seen.
fn of(c: &Ctx, key: &str, screen: Screen) -> String {
    format!("{}: {}", c.t(key), c.t(screen.nav_key()))
}

pub fn access(c: &Ctx, on: Modules) -> Vec<Item<Msg>> {
    let mut out = vec![Item::text(c.t("features.lead"))];
    for screen in OPTIONAL {
        let flip = if added(on, screen) {
            Item::button(of(c, "features.remove", screen), Some(Msg::Remove(screen)))
        } else {
            Item::button(of(c, "features.add", screen), Some(Msg::Add(screen)))
        };
        let look = Item::button(of(c, "deepClean.before.preview", screen), Some(Msg::Preview(screen)));
        out.push(Item::group(format!("{}. {}", c.t(screen.nav_key()), c.t(about(screen))), vec![look, flip]));
    }
    out.push(Item::text(c.t("features.coming")));
    out
}

/// The bar over a look: what it is, the way back, and Add.
pub fn banner_access(c: &Ctx, screen: Screen) -> Vec<Item<Msg>> {
    vec![
        Item::text(c.t("features.sample")),
        Item::button(c.t("features.back"), Some(Msg::Back)),
        Item::button(of(c, "features.add", screen), Some(Msg::Add(screen))),
    ]
}

pub fn banner<'a>(c: &Ctx<'a>, screen: Screen, on: Modules) -> Element<'a, Msg> {
    let p = c.palette;
    let words = label(c.t("features.sample"), 13.0, p.text_primary).width(Length::Fill);
    let mut bar =
        row![words, ghost(c.t("features.back"), 12.5, true, Some(Msg::Back), p)].spacing(10).align_y(Alignment::Center);
    if !added(on, screen) {
        bar = bar.push(primary(c.t("features.add"), Some(Msg::Add(screen)), p));
    }
    let bar = container(bar).padding([10, 16]).width(Length::Fill).style(move |_| card_style(p, p.accent_primary));
    container(bar).padding([12.0, PAGE_PAD_X]).width(Length::Fill).into()
}

fn card_style(p: &'static Palette, edge: iced::Color) -> container::Style {
    container::Style {
        background: Some(Background::Color(p.bg_panel)),
        border: Border { color: edge, width: 1.0, radius: 14.0.into() },
        ..container::Style::default()
    }
}

/// A card is never narrower than this.
const CARD_MIN: f32 = 270.0;
const CARD_GAP: f32 = 16.0;
const CARD_HEIGHT: f32 = 268.0;
const PICTURE: f32 = 104.0;
const ICON: f32 = 46.0;

fn tile<'a>(icon: Element<'a, Msg>, p: &'static Palette) -> Element<'a, Msg> {
    container(icon)
        .center_x(Length::Fill)
        .center_y(PICTURE)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.accent_primary_soft)),
            border: Border { radius: 10.0.into(), ..Border::default() },
            ..container::Style::default()
        })
        .into()
}

/// The picture on a feature's card.
pub fn art<'a>(screen: Screen, p: &'static Palette) -> Element<'a, Msg> {
    tile(screen_art(screen, ICON, p.accent_primary), p)
}

fn frame<'a>(content: Column<'a, Msg>, p: &'static Palette) -> Element<'a, Msg> {
    container(content)
        .padding(14)
        .width(Length::Fill)
        .height(CARD_HEIGHT)
        .style(move |_| card_style(p, p.border_subtle))
        .into()
}

fn card<'a>(c: &Ctx<'a>, screen: Screen, on: Modules) -> Element<'a, Msg> {
    let p = c.palette;
    let name = label(c.t(screen.nav_key()), 15.0, p.text_primary).font(geist(font::Weight::Semibold));
    let look = ghost(c.t("deepClean.before.preview"), 12.5, true, Some(Msg::Preview(screen)), p);
    let flip = if added(on, screen) {
        ghost(c.t("features.remove"), 12.5, true, Some(Msg::Remove(screen)), p)
    } else {
        primary(c.t("features.add"), Some(Msg::Add(screen)), p)
    };
    let words = container(label(c.t(about(screen)), 12.5, p.text_secondary)).height(Length::Fill).clip(true);
    let buttons = row![look, space().width(Length::Fill), flip].align_y(Alignment::Center);
    let content = column![art(screen, p), space().height(12), name, space().height(4), words, buttons];
    frame(content, p)
}

fn coming<'a>(c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let words = label(c.t("features.coming"), 13.0, p.text_secondary).center().width(Length::Fill);
    let content = column![space().height(Length::Fill), art(Screen::Features, p), space().height(12), words]
        .push(space().height(Length::Fill));
    frame(content, p)
}

fn grid<'a>(c: Ctx<'a>, on: Modules, width: f32) -> Element<'a, Msg> {
    let room = width - 2.0 * PAGE_PAD_X;
    let columns = (((room + CARD_GAP) / (CARD_MIN + CARD_GAP)).floor() as usize).clamp(1, 5);
    let mut cards: Vec<Element<'a, Msg>> = OPTIONAL.iter().map(|&s| card(&c, s, on)).collect();
    cards.push(coming(&c));
    // Empty places keep the last row's cards as wide as the others.
    while !cards.len().is_multiple_of(columns) {
        cards.push(space().width(Length::Fill).into());
    }
    let mut rows = Column::new().spacing(CARD_GAP);
    let mut cards = cards.into_iter();
    loop {
        let line: Vec<_> = cards.by_ref().take(columns).collect();
        if line.is_empty() {
            break;
        }
        rows = rows.push(row(line).spacing(CARD_GAP));
    }
    rows.into()
}

pub fn view<'a>(c: Ctx<'a>, on: Modules) -> Element<'a, Msg> {
    responsive(move |size| {
        let p = c.palette;
        let c = Ctx { ..c };
        let title = text(c.t("nav.features"))
            .size(30)
            .line_height(1.0)
            .color(p.text_primary)
            .font(geist(font::Weight::Semibold))
            .shaping(text::Shaping::Advanced);
        let lead = reading(label(c.t("features.lead"), 13.0, p.text_secondary), 780.0);
        let body = column![title, space().height(8), lead, space().height(24), grid(c, on, size.width)];
        let page = container(body).padding(page_padding()).width(Length::Fill);
        parts::scroll(page, p).id(PAGE_ID).height(Length::Fill).into()
    })
    .into()
}
