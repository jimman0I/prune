//! The nav rail, after 3.x's `frontend/src/components/NavRail.jsx`.
//!
//! A 72 px column is reserved beside the page; the panel inside it widens
//! to 200 px over the page on hover or keyboard focus, so the page never
//! re-lays-out while it moves. Each row is one layout in both states: the
//! icon sits 14 px into the row and never moves (its centre is x = 36), and
//! the label is always there at a fixed width, revealed by opacity.
//!
//! The active mark (a soft accent tint with a 3×20 px pill on its left
//! edge) is one element that slides between rows. Its position is
//! arithmetic on the rows' sizes, as in 3.x: row N is
//! `RAIL_PAD + N × (ROW_HEIGHT + ROW_GAP)` from the panel's top, and
//! Settings, pinned to the bottom, is `ROW_HEIGHT - RAIL_PAD` above the end
//! of the content box (3.x's `calc(100cqh - 20px)`). That is linear in the
//! content height, so a position is kept as `top + share × content_height`
//! and the slide blends those two numbers: it stays right while the window
//! is resized mid-slide.
//!
//! With many features added and a low window the rows no longer fit at any
//! height. The screens' part of the rail then scrolls, the rows at the foot
//! stay, and each row draws its own mark.

use std::sync::LazyLock;

use iced::widget::{button, column, container, mouse_area, pin, responsive, row, scrollable, space, stack, svg, text};
use iced::{Background, Border, Color, Element, Length, Padding, Shadow, Size, alignment, font};

use prune_core::i18n::Catalog;
use prune_core::interface::{Mode, Modules};

use crate::bar::Bar;
use crate::overflow::overflow;
use crate::screen::{Screen, geist, mono};
use crate::theme::Palette;
use crate::update_button::{self, UpdateButton};

pub const RAIL_PAD: f32 = 24.0;
pub const ROW_HEIGHT: f32 = 44.0;
pub const ROW_GAP: f32 = 8.0;
pub const COLLAPSED_WIDTH: f32 = 72.0;
pub const EXPANDED_WIDTH: f32 = 200.0;
/// `px-[12px]`: the gutter between the panel's edge and the rows.
const GUTTER: f32 = 12.0;
/// `pl-[14px]`: icon inset inside a row.
const ICON_INSET: f32 = 14.0;
const ICON_SIZE: f32 = 20.0;
/// `w-[118px]` label column.
const LABEL_WIDTH: f32 = 118.0;
/// `gap-3`: icon to label.
const ICON_GAP: f32 = 12.0;
/// A row's content (icon, gap, label), laid out at this width in both states.
pub const ROW_CONTENT_WIDTH: f32 = ICON_SIZE + ICON_GAP + LABEL_WIDTH;
/// `rounded-xl`.
const RADIUS: f32 = 12.0;
/// The scrolling part of a crowded rail, and its rows.
pub const LIST_ID: &str = "rail-list";
const CROWDED_HEIGHT: f32 = 36.0;
const CROWDED_GAP: f32 = 4.0;
/// The least a row and the space between two can be.
const LEAST_HEIGHT: f32 = 28.0;
const LEAST_GAP: f32 = 2.0;

/// Too many rows for the panel even at their smallest.
pub fn crowded(content_height: f32, rows: usize) -> bool {
    let rows = rows as f32;
    rows * LEAST_HEIGHT + (rows - 1.0) * LEAST_GAP > content_height
}

/// The panel's content height in the lowest window Prune allows: 560, less the
/// title bar and the padding.
const LOWEST: f32 = 560.0 - 40.0 - 2.0 * RAIL_PAD;

/// Whether these rows could be too many in any window Prune allows.
pub fn may_crowd(rows: usize) -> bool {
    crowded(LOWEST, rows)
}

/// How far down a crowded rail's list to be, from 0 to 1, so that `screen`'s
/// row is in sight. `None` for one that is not in the list.
pub fn list_share(screen: Screen, bar: impl Into<Bar>) -> Option<f32> {
    let listed = Screen::listed(bar);
    // Settings is the last listed, and stays at the foot.
    let list = listed.len() - 1;
    let at = listed.iter().position(|s| *s == screen).filter(|i| *i < list)?;
    Some(at as f32 / (list - 1).max(1) as f32)
}

/// Where the mark sits for `screen`, as `(top, share)`: its offset from the
/// panel's top is `top + share × content_height`.
pub fn mark_anchor(screen: Screen, bar: impl Into<Bar>) -> (f32, f32) {
    match screen {
        Screen::Settings => (-(ROW_HEIGHT - RAIL_PAD), 1.0),
        s => (RAIL_PAD + row_of(s, bar.into()).unwrap_or(0) as f32 * (ROW_HEIGHT + ROW_GAP), 0.0),
    }
}

/// The row of `screen` in the side bar, where it has one.
fn row_of(screen: Screen, bar: Bar) -> Option<usize> {
    Screen::listed(bar).iter().position(|s| *s == screen)
}

/// 3.x's `markOffset`: the mark's offset from the panel's top for `screen`,
/// given the panel's content-box height (`100cqh`: the panel's height less
/// `RAIL_PAD` above and below), with `rows` rows in the rail.
pub fn mark_offset(screen: Screen, content_height: f32, rows: usize) -> f32 {
    placed(mark_anchor(screen, Modules::ALL), content_height, row_fit(content_height, rows))
}

/// How tall a row is and how far apart they are: less than 3.x's in a window too
/// low for all of them, where 3.x's rows run out of the panel.
pub fn row_fit(content_height: f32, rows: usize) -> (f32, f32) {
    let (rows, gaps) = (rows as f32, rows as f32 - 1.0);
    let height = ((content_height - gaps * LEAST_GAP) / rows).clamp(LEAST_HEIGHT, ROW_HEIGHT);
    (height, ((content_height - rows * height) / gaps).clamp(LEAST_GAP, ROW_GAP))
}

/// Where a mark at `(top, share)`, at rest or between two rows, is drawn.
fn placed((top, share): (f32, f32), content_height: f32, (height, gap): (f32, f32)) -> f32 {
    let from_top = top - RAIL_PAD + share * ROW_HEIGHT;
    let rows = from_top / (ROW_HEIGHT + ROW_GAP);
    top + share * (content_height + ROW_HEIGHT - height) - rows * (ROW_HEIGHT + ROW_GAP - height - gap)
}

pub(crate) fn icon_svg(body: &str) -> String {
    format!(
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round">{body}</svg>"#
    )
}

/// NavRail.jsx's line icons, path for path, in `Screen::ORDER`.
const ICON_BODIES: [&str; 21] = [
    // Dashboard: a gauge.
    r#"<path d="M3.6 17a9 9 0 1 1 16.8 0"/><path d="M12 15l4-5"/><path d="M12 15v.01"/>"#,
    // Disk Map: a tiled treemap.
    r#"<rect x="3" y="3" width="10" height="10" rx="1.5"/><rect x="15" y="3" width="6" height="6" rx="1.5"/><rect x="15" y="11" width="6" height="10" rx="1.5"/><rect x="3" y="15" width="10" height="6" rx="1.5"/>"#,
    // Applications: three rows.
    r#"<rect x="3" y="4" width="18" height="4" rx="1"/><rect x="3" y="10" width="18" height="4" rx="1"/><rect x="3" y="16" width="18" height="4" rx="1"/>"#,
    // Quarantine: a shield with a mark.
    r#"<path d="M12 3l8 4v5c0 4.5-3.2 8.4-8 9.5-4.8-1.1-8-5-8-9.5V7l8-4z"/><path d="M12 8v5"/><path d="M12 16.5v.01"/>"#,
    // Startup: a power symbol.
    r#"<path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.8 0"/>"#,
    // Duplicates: two overlapping sheets.
    r#"<rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1"/>"#,
    // Deep Clean: a broom.
    r#"<path d="M12 2.5v7.5"/><path d="M8.8 10h6.4l2.8 10.5H6z"/><path d="M7.8 14.2h8.4"/><path d="M12 14.2v6.3"/>"#,
    // Broken shortcuts: a link in two.
    r#"<path d="M10 6.5l2-2a4.6 4.6 0 0 1 6.5 6.5l-2 2"/><path d="M14 17.5l-2 2A4.6 4.6 0 0 1 5.5 13l2-2"/>"#,
    // Installer: a package.
    r#"<path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/><path d="M4 7.5l8 4.5 8-4.5"/><path d="M12 12v9"/><path d="M8 5.25l8 4.5"/>"#,
    // App updates: round again.
    r#"<path d="M20 11a8 8 0 0 0-14.3-3.9L4 9"/><path d="M4 4v5h5"/><path d="M4 13a8 8 0 0 0 14.3 3.9L20 15"/><path d="M20 20v-5h-5"/>"#,
    // Games: a gamepad.
    r#"<path d="M7.5 6h9a4.5 4.5 0 0 1 4.4 3.7l1 5.6a2.6 2.6 0 0 1-4.4 2.3L15.5 15.500h-7l-2 2.1a2.6 2.6 0 0 1-4.4-2.3l1-5.6A4.500 4.500 0 0 1 7.5 6z"/><path d="M7.500 8.800v4"/><path d="M5.500 10.800h4"/><path d="M15.500 9.800v.01"/><path d="M17.500 12v.01"/>"#,
    // Restore points: back to a flag.
    r#"<path d="M3.5 12a8.5 8.5 0 1 0 2.6-6.1"/><path d="M3.5 4v4h4"/><path d="M10 17V7.5h5.5L14 10l1.5 2.5H10"/>"#,
    // Organizer: a drawer cabinet.
    r#"<rect x="4" y="3" width="16" height="18" rx="2.5"/><path d="M4 12h16"/><path d="M10 7.5h4"/><path d="M10 16.5h4"/>"#,
    // Scheduled clean: a date and a sparkle.
    r#"<rect x="3.5" y="5" width="17" height="16" rx="2.5"/><path d="M3.5 10h17"/><path d="M8 3v4"/><path d="M16 3v4"/><path d="M12 12.5l1 2 2 1-2 1-1 2-1-2-2-1 2-1z"/>"#,
    // Storage watch: a line in a frame.
    r#"<rect x="3" y="3" width="18" height="18" rx="3"/><path d="M7 15l3.500-4 3 2.500L17 9"/>"#,
    // Storage report: a page with bars.
    r#"<path d="M7 3h7l5 5v11a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2z"/><path d="M14 3v3.5A1.5 1.5 0 0 0 15.5 8H19"/><path d="M9 17v-3"/><path d="M12 17v-6"/><path d="M15 17v-4"/>"#,
    // Similar photos: two pictures.
    r#"<rect x="8" y="8" width="13" height="13" rx="2.5"/><path d="M16 8V5.5A2.5 2.5 0 0 0 13.5 3h-8A2.5 2.5 0 0 0 3 5.5v8A2.5 2.5 0 0 0 5.5 16H8"/><path d="M9 19l3.5-4 2.5 2.5 2-2 3 3"/>"#,
    // Game analyzer: a pulse under a glass.
    r#"<circle cx="10.5" cy="10.5" r="7.5"/><path d="M21 21l-5.2-5.2"/><path d="M6.5 11h2l1.5-3 2 6 1.5-3h1"/>"#,
    // Fresh PC setup: switches to set.
    r#"<rect x="3" y="3.5" width="18" height="7" rx="3.5"/><circle cx="17" cy="7" r="1.2"/><rect x="3" y="13.5" width="18" height="7" rx="3.5"/><circle cx="7" cy="17" r="1.2"/>"#,
    // More features: a place for one more.
    r#"<rect x="3.5" y="3.5" width="17" height="17" rx="4"/><path d="M12 8.5v7"/><path d="M8.5 12h7"/>"#,
    // Settings: a gear.
    r#"<circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 0 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 0 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 0 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 0 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/>"#,
];

/// Report a bug: a beetle.
const REPORT_BODY: &str = r#"<path d="m8 2 1.88 1.88"/><path d="M14.12 3.88 16 2"/><path d="M9 7.13v-1a3 3 0 1 1 6 0v1"/><path d="M12 20c-3.3 0-6-2.7-6-6v-3a4 4 0 0 1 4-4h4a4 4 0 0 1 4 4v3c0 3.3-2.7 6-6 6"/><path d="M12 20v-9"/><path d="M6.53 9C4.6 8.8 3 7.1 3 5"/><path d="M6 13H2"/><path d="M3 21c0-2.1 1.7-3.9 3.8-4"/><path d="M20.97 5c0 2.1-1.6 3.8-3.5 4"/><path d="M22 13h-4"/><path d="M17.2 17c2.1.1 3.8 1.9 3.8 4"/>"#;

/// A row of the rail: a screen, the one that opens a dialog, or a newer Prune.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stop {
    Screen(Screen),
    Report,
    Update,
}

impl Stop {
    /// From top to bottom, as Tab goes: the screens as arranged, a newer Prune
    /// when there is one, the report, and Settings at the foot.
    pub fn order(update: bool, bar: impl Into<Bar>) -> Vec<Stop> {
        let mut screens = Screen::listed(bar);
        let foot = screens.pop();
        let mut all: Vec<Stop> = screens.into_iter().map(Stop::Screen).collect();
        all.extend(update.then_some(Stop::Update));
        all.push(Stop::Report);
        all.extend(foot.map(Stop::Screen));
        all
    }

    /// The catalog key of its name, for a row that has only one.
    pub fn key(self, mode: Mode) -> &'static str {
        match self {
            Stop::Screen(screen) => screen.nav_key_in(mode),
            Stop::Report => "nav.reportBug",
            Stop::Update => "updateButton.updateToShort",
        }
    }
}

/// The icon of `screen`'s row.
pub fn icon_source(screen: Screen) -> &'static str {
    static ALL: std::sync::LazyLock<[String; 21]> = std::sync::LazyLock::new(icon_sources);
    &ALL[screen.index()]
}

/// The icons as SVG documents, in `Screen::ORDER`.
pub fn icon_sources() -> [String; 21] {
    ICON_BODIES.map(icon_svg)
}

static ICONS: LazyLock<[svg::Handle; 21]> =
    LazyLock::new(|| icon_sources().map(|s| svg::Handle::from_memory(s.into_bytes())));

static REPORT_ICON: LazyLock<svg::Handle> =
    LazyLock::new(|| svg::Handle::from_memory(icon_svg(REPORT_BODY).into_bytes()));

fn drawn<'a, M: 'a>(handle: svg::Handle, size: f32, color: Color) -> Element<'a, M> {
    svg(handle).width(size).height(size).style(move |_, _| svg::Style { color: Some(color) }).into()
}

/// A screen's own icon, for somewhere else that speaks of it.
pub fn screen_icon<'a, M: 'a>(screen: Screen, size: f32, color: Color) -> Element<'a, M> {
    drawn(ICONS[screen.index()].clone(), size, color)
}

/// The same icon drawn large, with a lighter line: a feature card's picture is
/// the icon its tab will have.
pub fn screen_art<'a, M: 'a>(screen: Screen, size: f32, color: Color) -> Element<'a, M> {
    static ART: LazyLock<[svg::Handle; 21]> = LazyLock::new(|| {
        // The dots stay dots: thinned with the lines they all but vanish.
        let light = |s: String| {
            let thin = s.replace(r#"stroke-width="1.8""#, r#"stroke-width="1.35""#);
            thin.replace(r#"v.01"/>"#, r#"v.01" stroke-width="2.4"/>"#)
        };
        icon_sources().map(|s| svg::Handle::from_memory(light(s).into_bytes()))
    });
    drawn(ART[screen.index()].clone(), size, color)
}

/// Everything the rail draws from.
#[derive(Clone, Copy)]
pub struct Rail<'a> {
    pub active: Screen,
    /// Which screens are listed, and what they are called.
    pub mode: Mode,
    /// The order, what is hidden, the side and the names.
    pub bar: Bar,
    /// The row with keyboard focus (3.x's `:focus-visible`).
    pub focus: Option<Stop>,
    /// The row under the pointer.
    pub hover: Option<Stop>,
    pub width: f32,
    pub label_opacity: f32,
    /// The mark's `(top, share)`, mid-slide or at rest.
    pub mark: (f32, f32),
    pub palette: &'static Palette,
    pub catalog: &'a Catalog,
    /// The newer Prune, when there is one.
    pub update: Option<&'a UpdateButton>,
    /// The update screen is up: its row is the current one, not a screen's.
    pub update_open: bool,
}

/// What the rail's interactions send.
pub struct Events<M> {
    pub press: fn(Stop) -> M,
    pub rail_hover: fn(bool) -> M,
    pub item_hover: fn(Stop, bool) -> M,
}

// Function pointers are Copy whatever `M` is, so no `M: Copy` bound.
impl<M> Clone for Events<M> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<M> Copy for Events<M> {}

fn with_alpha(c: Color, a: f32) -> Color {
    Color { a: c.a * a, ..c }
}

/// `src` painted over opaque `dst`.
fn over(src: Color, dst: Color) -> Color {
    let a = src.a;
    Color {
        r: src.r * a + dst.r * (1.0 - a),
        g: src.g * a + dst.g * (1.0 - a),
        b: src.b * a + dst.b * (1.0 - a),
        a: 1.0,
    }
}

/// `.glass-panel` without the backdrop blur: iced has none, so the glass is
/// painted opaque over the page colour. Unblurred translucency would let
/// the page's text show through the expanded rail, which 3.x's blur hides.
pub fn glass(p: &Palette, _dark: bool) -> container::Style {
    // No drop shadow (3.x has one): the software renderer repaints only what
    // it thinks changed, and a blurred shadow reaches beyond a panel's own
    // bounds, so when the rail shrank or a panel faded, the shadow's old edge
    // was left on screen as dark bands and seams (seen in a real recording).
    container::Style {
        background: Some(Background::Color(over(p.glass_bg, p.bg_base))),
        border: Border { color: p.glass_border, width: 1.0, radius: RADIUS.into() },
        shadow: Shadow::default(),
        ..container::Style::default()
    }
}

pub fn view<'a, M: Clone + 'a>(rail: Rail<'a>, events: Events<M>, dark: bool) -> Element<'a, M> {
    responsive(move |size| layer(rail, events, dark, size)).into()
}

fn layer<'a, M: Clone + 'a>(rail: Rail<'a>, events: Events<M>, dark: bool, size: Size) -> Element<'a, M> {
    let (window, height, right) = (size.width, size.height, rail.bar.right);
    let p = rail.palette;
    let content_height = (height - 2.0 * RAIL_PAD).max(0.0);
    let order = Stop::order(rail.update.is_some(), rail.bar);
    let listed = Screen::listed(rail.bar);
    let tight = crowded(content_height, order.len());
    let fit @ (row_height, gap) =
        if tight { (CROWDED_HEIGHT, CROWDED_GAP) } else { row_fit(content_height, order.len()) };

    let mut rows = order.iter().map(|s| item(rail, events, *s, row_height, tight));
    // Every screen but Settings, which sits with the rows at the bottom.
    let screens = column(rows.by_ref().take(listed.len() - 1)).spacing(gap).width(Length::Fill);
    let middle: Element<'a, M> = if tight {
        let hidden = scrollable::Scrollbar::new().width(0).scroller_width(0);
        let scrolls = scrollable(screens).id(LIST_ID).direction(scrollable::Direction::Vertical(hidden));
        scrolls.width(Length::Fill).height(Length::Fill).into()
    } else {
        column![screens, space().height(Length::Fill)].height(Length::Fill).into()
    };
    let list =
        column![middle].extend(rows).spacing(gap).padding([RAIL_PAD, GUTTER]).width(Length::Fill).height(Length::Fill);

    let mark_y = placed(rail.mark, content_height, fit);
    let tint = container(space().width(Length::Fill).height(Length::Fill)).style(move |_| container::Style {
        background: Some(Background::Color(p.accent_primary_soft)),
        border: Border { radius: RADIUS.into(), ..Border::default() },
        ..container::Style::default()
    });
    let pill = container(space().width(3).height(20)).style(move |_| container::Style {
        background: Some(Background::Color(p.accent_primary)),
        border: Border { radius: 1.5.into(), ..Border::default() },
        ..container::Style::default()
    });
    let mark = pin(stack![
        container(tint).padding([0.0, GUTTER]).height(row_height),
        pin(pill).x(if right { rail.width - 7.0 } else { 4.0 }).y((row_height - 20.0) / 2.0)
    ]
    .height(row_height))
    .y(mark_y)
    .width(Length::Fill)
    .height(Length::Fill);

    let back = container(space().width(Length::Fill).height(Length::Fill)).style(move |_| glass(p, dark));
    // A screen with no row has no mark, and a crowded rail marks the row.
    let mark = (listed.contains(&rail.active) && !rail.update_open && !tight).then_some(mark);
    let panel = container(stack![back].extend(mark.map(Element::from)).push(list))
        .width(rail.width)
        .height(Length::Fill)
        .clip(true);

    let panel = mouse_area(panel).on_enter((events.rail_hover)(true)).on_exit((events.rail_hover)(false));
    let side = if right { alignment::Horizontal::Right } else { alignment::Horizontal::Left };
    let panel = container(panel).width(Length::Fill).height(Length::Fill).align_x(side);

    // The Ctrl+N chip beside the widened rail, for the hovered row and the
    // keyboard-focused one. Not hover-only: focus shows it too.
    let screen = |stop: Option<Stop>| match stop {
        Some(Stop::Screen(screen)) => Some(screen),
        _ => None,
    };
    let mut chips: Vec<Screen> = screen(rail.hover).into_iter().collect();
    if let Some(f) = screen(rail.focus.filter(|f| Some(*f) != rail.hover)) {
        chips.push(f);
    }
    let mut layer = stack![panel].width(Length::Fill).height(Length::Fill);
    let numbered = Screen::numbered(rail.bar);
    // Where a row of a crowded rail stands is not known here.
    chips.retain(|_| !tight);
    for (s, row) in chips.into_iter().filter_map(|s| Some((s, numbered.iter().position(|n| *n == s)?))) {
        let y = placed(mark_anchor(s, rail.bar), content_height, fit);
        let chip = chip(row + 1, row_height, p);
        // Beside the widened bar, on the page's side of it.
        let chip: Element<'a, M> = if right {
            let room = (window - rail.width + 4.0).max(0.0);
            pin(container(chip).width(room).align_x(alignment::Horizontal::Right)).y(y).into()
        } else {
            pin(chip).x(rail.width - 4.0).y(y).width(Length::Fill).height(Length::Fill).into()
        };
        layer = layer.push(chip);
    }
    layer.into()
}

fn chip<'a, M: 'a>(number: usize, height: f32, p: &'static Palette) -> Element<'a, M> {
    let label = text(format!("Ctrl+{number}")).size(11).font(mono(font::Weight::Normal)).color(p.text_muted);
    let boxed = container(label).padding([4, 8]).style(move |_| container::Style {
        background: Some(Background::Color(p.bg_panel)),
        border: Border { color: p.border_subtle, width: 1.0, radius: 6.0.into() },
        shadow: Shadow::default(),
        ..container::Style::default()
    });
    container(boxed).height(height).align_y(alignment::Vertical::Center).into()
}

/// `marks`: the row draws the mark itself, because it does not slide.
fn item<'a, M: Clone + 'a>(rail: Rail<'a>, events: Events<M>, stop: Stop, height: f32, marks: bool) -> Element<'a, M> {
    let p = rail.palette;
    let active = match stop {
        Stop::Update => rail.update_open,
        _ => !rail.update_open && Stop::Screen(rail.active) == stop,
    };
    let hovered = rail.hover == Some(stop);
    let update = rail.update.filter(|_| stop == Stop::Update);
    let color = if active || update.is_some() {
        p.accent_primary
    } else if hovered {
        p.text_primary
    } else {
        p.text_secondary
    };

    // The ring of a download is wider than an icon, around the same centre.
    let icon_size = update.map_or(ICON_SIZE, |u| update_button::mark_size(&u.phase, ICON_SIZE));
    let icon: Element<'a, M> = match stop {
        Stop::Screen(screen) => screen_icon(screen, ICON_SIZE, color),
        Stop::Report | Stop::Update => match update {
            Some(update) => update_button::mark(&update.phase, ICON_SIZE, p),
            None => drawn(REPORT_ICON.clone(), ICON_SIZE, color),
        },
    };
    let wider = (icon_size - ICON_SIZE) / 2.0;
    let word = update.map_or_else(|| rail.catalog.t(stop.key(rail.mode), &[]), |u| u.word(rail.catalog));
    let label = text(word)
        .size(13)
        .line_height(1.15)
        .font(geist(font::Weight::Medium))
        .color(with_alpha(color, rail.label_opacity))
        .width(LABEL_WIDTH)
        .align_x(if rail.bar.right { alignment::Horizontal::Right } else { alignment::Horizontal::Left });
    // Two lines at most (3.x's line-clamp-2).
    let label = container(label).max_height(2.0 * 13.0 * 1.15 + 0.5).clip(true);

    // One layout in both states (3.x: the row is always its full width and
    // the rail clips it): laid out at ROW_CONTENT_WIDTH even while the rail
    // is 72 px, so the icon stays 20 px and the label never re-wraps, and
    // centred in the 44 px row (3.x's h-11 items-center). On the right it is
    // the mirror of that: the icon by the window's edge, the name before it.
    let right = rail.bar.right;
    let body = if right { row![label, icon] } else { row![icon, label] };
    let body = body.spacing(ICON_GAP - wider).height(Length::Fill).align_y(alignment::Vertical::Center);
    let body = overflow(body, ROW_CONTENT_WIDTH).height(Length::Fill).anchor_right(right);
    let (near, far) = (ICON_INSET - wider, 12.0);
    let (left, right) = if right { (far, near) } else { (near, far) };
    let row_button = button(body)
        .padding(Padding { top: 0.0, right, bottom: 0.0, left })
        .width(Length::Fill)
        .height(height)
        .on_press((events.press)(stop))
        .style(move |_, status| {
            let hot = !active && matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: match (hot, update.is_some()) {
                    (_, true) if status == button::Status::Hovered => Some(with_alpha(p.accent_primary, 0.2)),
                    (_, true) => Some(p.accent_primary_soft),
                    (hot, false) => hot.then_some(p.surface_hover),
                }
                .map(Background::Color),
                text_color: color,
                border: Border { radius: RADIUS.into(), ..Border::default() },
                ..button::Style::default()
            }
        });

    let focused = rail.focus == Some(stop);
    let ring = container(space().width(Length::Fill).height(Length::Fill)).style(move |_| container::Style {
        border: Border {
            color: if focused { p.accent_primary } else { Color::TRANSPARENT },
            width: if focused { 2.0 } else { 0.0 },
            radius: RADIUS.into(),
        },
        ..container::Style::default()
    });
    let under = (marks && active).then(|| {
        container(space().width(Length::Fill).height(Length::Fill)).style(move |_| container::Style {
            background: Some(Background::Color(p.accent_primary_soft)),
            border: Border { radius: RADIUS.into(), ..Border::default() },
            ..container::Style::default()
        })
    });
    let cell = stack![row_button].extend(under.map(Element::from)).push(ring).width(Length::Fill).height(height);
    mouse_area(cell).on_enter((events.item_hover)(stop, true)).on_exit((events.item_hover)(stop, false)).into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mark_offset_values() {
        let h = 700.0;
        assert_eq!(mark_offset(Screen::Dashboard, h, 9), 24.0);
        assert_eq!(mark_offset(Screen::DiskMap, h, 9), 76.0);
        assert_eq!(mark_offset(Screen::Applications, h, 9), 128.0);
        assert_eq!(mark_offset(Screen::DeepClean, h, 9), 24.0 + 6.0 * 52.0);
        assert_eq!(mark_offset(Screen::Settings, h, 10), h - 20.0);
        assert_eq!(mark_offset(Screen::Settings, 500.0, 9), 480.0);
    }

    #[test]
    fn settings_row_sits_at_the_bottom() {
        // The Settings row's top is RAIL_PAD + ROW_HEIGHT above the panel's
        // bottom edge; the content box is the panel less RAIL_PAD each side.
        let panel = 800.0;
        let content = panel - 2.0 * RAIL_PAD;
        assert_eq!(mark_offset(Screen::Settings, content, 9), panel - RAIL_PAD - ROW_HEIGHT);
    }

    #[test]
    fn every_row_fits_the_lowest_window_with_the_mark_on_its_row() {
        for (content, rows) in [420.0, 440.0, 460.0, 700.0_f32].into_iter().flat_map(|c| [(c, 9), (c, 10)]) {
            let (height, gap) = row_fit(content, rows);
            assert!(height >= 40.0 && gap >= 2.0, "{content}: {height} {gap}");
            assert!(rows as f32 * (height + gap) - gap <= content + 0.01, "{content}: {height} {gap}");
            for s in &Screen::ORDER[..7] {
                let row = RAIL_PAD + s.index() as f32 * (height + gap);
                assert!((mark_offset(*s, content, rows) - row).abs() < 0.01, "{content}: {s:?}");
            }
            assert!((mark_offset(Screen::Settings, content, rows) - (content + RAIL_PAD - height)).abs() < 0.01);
        }
        assert_eq!(row_fit(700.0, 10), (ROW_HEIGHT, ROW_GAP), "3.x's own, wherever there is room");
    }

    #[test]
    fn a_rail_with_too_many_rows_scrolls_to_the_one_in_use() {
        // The lowest window holds today's rows, and not twenty-three.
        assert!(!may_crowd(14) && may_crowd(23));
        assert!(!crowded(712.0, 23), "they all fit the window Prune opens in");
        let share = |s| list_share(s, Modules::ALL);
        assert_eq!(share(Screen::Dashboard), Some(0.0));
        assert_eq!(share(Screen::Features), Some(1.0));
        assert_eq!(share(Screen::Settings), None, "it stays at the foot");
    }

    #[test]
    fn icon_centre_is_x36() {
        assert_eq!(GUTTER + ICON_INSET + ICON_SIZE / 2.0, 36.0);
        assert_eq!(COLLAPSED_WIDTH / 2.0, 36.0);
        // The label fits the expanded row.
        const { assert!(GUTTER + ICON_INSET + ICON_SIZE + 12.0 + LABEL_WIDTH <= EXPANDED_WIDTH - GUTTER) };
    }

    /// Lays one row out the way the rail does, collapsed and expanded, and
    /// checks where its icon and label land: the icon 20×20 with its centre
    /// at x = 36 of the panel, and both centred in the 44 px row.
    #[test]
    fn row_icon_is_full_size_and_centred() {
        use iced::advanced::layout::{Limits, Node};
        use iced::advanced::widget::Tree;
        use iced::{Font, Pixels, Rectangle};

        #[derive(Clone)]
        struct M;
        let catalog = Catalog::load("en");
        let renderer = iced::Renderer::new(Font::DEFAULT, Pixels(16.0));
        // `path` walks child indices from `node`; bounds are relative to the
        // parent, so offsets add up.
        fn at(node: &Node, path: &[usize]) -> Rectangle {
            let mut b = node.bounds();
            let mut n = node;
            for &i in path {
                n = &n.children()[i];
                let c = n.bounds();
                b = Rectangle { x: b.x + c.x, y: b.y + c.y, width: c.width, height: c.height };
            }
            b
        }

        for width in [COLLAPSED_WIDTH, EXPANDED_WIDTH] {
            let rail = Rail {
                active: Screen::Dashboard,
                focus: None,
                hover: None,
                width,
                label_opacity: 1.0,
                mode: Mode::Full,
                bar: Modules::ALL.into(),
                mark: mark_anchor(Screen::Dashboard, Modules::ALL),
                palette: crate::theme::palette(true),
                catalog: &catalog,
                update: None,
                update_open: false,
            };
            let events = Events { press: |_| M, rail_hover: |_| M, item_hover: |_, _| M };
            let mut element: Element<'_, M> = item(rail, events, Stop::Screen(Screen::Applications), ROW_HEIGHT, false);
            let mut tree = Tree::new(element.as_widget());
            // The row's own box: the panel less its 12 px gutters.
            let limits = Limits::new(Size::ZERO, Size::new(width - 2.0 * GUTTER, 1000.0));
            let node = element.as_widget_mut().layout(&mut tree, &renderer, &limits);
            let row = node.bounds();
            assert_eq!((row.width, row.height), (width - 2.0 * GUTTER, ROW_HEIGHT), "rail {width}");

            // mouse_area (its content's node) = stack > [button > overflow >
            // row > [svg, label], ring]
            let icon = at(&node, &[0, 0, 0, 0]);
            let label = at(&node, &[0, 0, 0, 1]);
            assert_eq!((icon.width, icon.height), (ICON_SIZE, ICON_SIZE), "rail {width}: icon {icon:?}");
            assert_eq!(GUTTER + icon.center_x(), 36.0, "rail {width}: icon centre x");
            assert_eq!(icon.center_y(), ROW_HEIGHT / 2.0, "rail {width}: icon centred in the row");
            assert!((label.center_y() - ROW_HEIGHT / 2.0).abs() < 0.5, "rail {width}: label {label:?}");
            assert_eq!(label.width, LABEL_WIDTH, "rail {width}: the label keeps its width, never re-wraps");
        }

        // The mark's pill is 3×20 and centred on the row it marks.
        assert_eq!(12.0 + 20.0 / 2.0, ROW_HEIGHT / 2.0);
    }

    #[test]
    fn icons_match_navrail_jsx() {
        // Every path and shape in NavRail.jsx's ITEMS, SETTINGS_ITEM and
        // REPORT_ICON appears in ours, in order.
        let src = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../frontend/src/components/NavRail.jsx"),
        )
        .expect("NavRail.jsx");
        // NavRail.jsx has no row for what 4.0 added.
        let new = [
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
            Screen::Features,
        ];
        let added = new.map(|s| s.index());
        let ported = ICON_BODIES.iter().enumerate().filter(|(i, _)| !added.contains(i)).map(|(_, body)| *body);
        let ours = ported.collect::<String>() + REPORT_BODY;
        let end = src.find("function ActionItem").expect("what follows REPORT_ICON");
        let theirs: Vec<String> = src[..end]
            .split('<')
            .skip(1)
            .filter(|t| t.starts_with("path ") || t.starts_with("rect ") || t.starts_with("circle "))
            .map(|t| t.split('>').next().unwrap().trim_end().to_owned())
            .collect();
        assert_eq!(theirs.len(), 34, "21 shapes for 7 screens, the gear's 2 and the beetle's 11");
        let mut at = 0;
        for shape in &theirs {
            let found = ours[at..].find(shape.as_str()).unwrap_or_else(|| panic!("missing {shape}"));
            at += found + shape.len();
        }
        let ours_count =
            ours.matches("<path ").count() + ours.matches("<rect ").count() + ours.matches("<circle ").count();
        assert_eq!(ours_count, theirs.len());
        for s in icon_sources() {
            assert!(s.starts_with("<svg") && s.contains("stroke-width=\"1.8\""));
        }
    }
}
