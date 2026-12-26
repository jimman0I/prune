//! The More features tab: one card for each optional feature, with a picture and
//! a line, a look at it with made-up data, and Add or Remove. A look is the
//! feature's own screen under a bar that says so; nothing on it does anything.
use iced::widget::{Column, column, container, responsive, row, space, svg, text};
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

/// The catalog key of the card's one line, and its picture.
fn about(screen: Screen) -> (&'static str, &'static str) {
    match screen {
        Screen::Duplicates => (
            "modules.duplicates",
            r#"<rect x="34" y="6" width="34" height="44" rx="5" opacity="0.4"/><rect x="50" y="14" width="34" height="44" rx="5"/><path d="M58 26h18M58 34h18M58 42h10" opacity="0.6"/>"#,
        ),
        Screen::Quarantine => (
            "modules.quarantine",
            r#"<rect x="30" y="10" width="60" height="12" rx="3"/><path d="M35 22v30a4 4 0 0 0 4 4h42a4 4 0 0 0 4-4V22"/><path d="M52 44h13a7 7 0 0 0 0-14h-4"/><path d="m57 39-5 5 5 5"/>"#,
        ),
        Screen::BrokenShortcuts => (
            "modules.brokenShortcuts",
            r#"<path d="M50 44h-8a12 12 0 0 1 0-24h8"/><path d="M70 20h8a12 12 0 0 1 0 24h-8"/><path d="M60 8v8M60 48v8M50 32h5M65 32h5" opacity="0.6"/>"#,
        ),
        Screen::RestorePoints => (
            "modules.restorePoints",
            r#"<path d="M36 32a24 24 0 1 0 8-18"/><path d="M36 6v12h12"/><path d="M60 18v14l10 7"/>"#,
        ),
        Screen::Organizer => (
            "modules.organizer",
            r#"<path d="M14 14h16l5 6h30v26H14z"/><path d="M28 33h22"/><path d="M43 26l7 7-7 7"/>"#,
        ),
        Screen::ScheduledClean => {
            ("modules.scheduledClean", r#"<circle cx="36" cy="27" r="17"/><path d="M36 17v10l8 5"/>"#)
        }
        Screen::StorageWatch => {
            ("modules.storageWatch", r#"<path d="M12 10v34h48"/><path d="M18 36l12-12 9 9 17-19"/>"#)
        }
        Screen::StorageReport => (
            "modules.storageReport",
            r#"<path d="M22 8h22l8 8v28H22z"/><path d="M43 8v9h9"/><path d="M28 26h18M28 32h18M28 38h12"/>"#,
        ),
        Screen::SimilarPhotos => (
            "modules.similarPhotos",
            r#"<path d="M14 16h28v24H14z"/><path d="M26 16V8h28v24H42"/><path d="M18 36l8-9 5 5 4-6 6 10"/>"#,
        ),
        Screen::GameAnalyzer => (
            "modules.gameAnalyzer",
            r#"<path d="M22 8h76v40H22z"/><path d="M30 30h14l8-12 10 24 9-16 5 4h14"/><path d="M48 56h24"/>"#,
        ),
        Screen::FreshSetup => (
            "modules.freshSetup",
            r#"<path d="M30 10h12v12H30z"/><path d="M33 16l3 3 4-6"/><path d="M50 16h40"/><path d="M30 30h12v12H30z"/><path d="M50 36h30"/><path d="M30 50h12v12H30z"/><path d="M50 56h36"/>"#,
        ),
        Screen::Games => (
            "modules.games",
            r#"<rect x="24" y="18" width="72" height="32" rx="16"/><path d="M41 28v12M35 34h12"/><path d="M72 30v.5M83 39v.5" stroke-width="5"/>"#,
        ),
        Screen::Updates => (
            "modules.updates",
            r#"<rect x="38" y="12" width="44" height="42" rx="9" opacity="0.4"/><path d="M60 46V22"/><path d="m50 31 10-10 10 10"/>"#,
        ),
        _ => (
            "modules.installer",
            r#"<rect x="20" y="32" width="22" height="22" rx="6" opacity="0.4"/><rect x="49" y="32" width="22" height="22" rx="6"/><rect x="78" y="32" width="22" height="22" rx="6" opacity="0.4"/><path d="M60 8v15"/><path d="m53 17 7 7 7-7"/>"#,
        ),
    }
}

const COMING: &str =
    r#"<rect x="38" y="10" width="44" height="44" rx="10" stroke-dasharray="4 5"/><path d="M60 23v18M51 32h18"/>"#;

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
        out.push(Item::group(format!("{}. {}", c.t(screen.nav_key()), c.t(about(screen).0)), vec![look, flip]));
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

fn picture<'a>(body: &'static str, p: &'static Palette) -> Element<'a, Msg> {
    let source = format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="120" height="64" viewBox="0 0 120 64" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"#
    );
    let drawn = svg(svg::Handle::from_memory(source.into_bytes()))
        .width(150)
        .height(80)
        .style(move |_, _| svg::Style { color: Some(p.accent_primary) });
    container(drawn)
        .center_x(Length::Fill)
        .center_y(PICTURE)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.accent_primary_soft)),
            border: Border { radius: 10.0.into(), ..Border::default() },
            ..container::Style::default()
        })
        .into()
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
    let (line, art) = about(screen);
    let name = label(c.t(screen.nav_key()), 15.0, p.text_primary).font(geist(font::Weight::Semibold));
    let look = ghost(c.t("deepClean.before.preview"), 12.5, true, Some(Msg::Preview(screen)), p);
    let flip = if added(on, screen) {
        ghost(c.t("features.remove"), 12.5, true, Some(Msg::Remove(screen)), p)
    } else {
        primary(c.t("features.add"), Some(Msg::Add(screen)), p)
    };
    let words = container(label(c.t(line), 12.5, p.text_secondary)).height(Length::Fill).clip(true);
    let buttons = row![look, space().width(Length::Fill), flip].align_y(Alignment::Center);
    let content = column![picture(art, p), space().height(12), name, space().height(4), words, buttons];
    frame(content, p)
}

fn coming<'a>(c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let words = label(c.t("features.coming"), 13.0, p.text_secondary).center().width(Length::Fill);
    let content = column![space().height(Length::Fill), picture(COMING, p), space().height(12), words]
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
