//! The Applications screen drawn: heading, tools, search, filter tabs, the
//! table, the footer, and the loading, error and empty states
//! (`ProgramList.jsx`, `App.jsx`'s Applications page, `TableSkeleton.jsx`).

use std::collections::HashMap;

use iced::widget::{
    button, column, container, mouse_area, responsive, row, scrollable, space, stack, text, text_input,
};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Shadow, Size, font};

use prune_core::i18n::{Catalog, FluentValue, count};
use prune_core::programs::accounts::trace_for_program;
use prune_core::programs::hidden::is_program_hidden;
use prune_core::programs::model::{Program, SigStatus, Source};
use prune_core::programs::view::{
    Direction, Filter, Heading, RECENT_DAYS, SortColumn, Tone, batch_summary, can_batch, chip_counts, format_bytes,
    format_short_date, heading, is_recently_installed, size_tone,
};

use super::grid::{self, Columns, GAP, ROW_PAD_X, row_height};
use super::widgets::{
    ARROW_DOWN, ARROW_UP, BadgeKind, FlexWrap, IconHandle, LINE, SEARCH, badge, badge_width, checkbox, chip_box, fit,
    ghost, icon, label, mono_label, mono_plain, over, plain, remove, tile, with_alpha,
};
use super::{Applications, Msg, SEARCH_ID, Tool};
use crate::breath;
use crate::deep_clean::ends::ends_at_top;
use crate::reading::reading;
use crate::screen::{geist, mono};
use crate::soft::{Face, Look, SoftButton};
use crate::theme::Palette;

pub const TABLE_ID: &str = "applications-table";

/// 3.x's `Page`: `px-12 py-10`. Its `max-w-[1400px]` is left out: a maximized
/// window was used on the left only.
pub const PAGE_PAD_X: f32 = 48.0;
pub const PAGE_PAD_Y: f32 = 40.0;
/// Over a page's title: the help strip above it gives the rest of the space.
pub const PAGE_TOP: f32 = 16.0;

/// The space round a page.
pub const fn page_padding() -> Padding {
    Padding { top: PAGE_TOP, right: PAGE_PAD_X, bottom: PAGE_PAD_Y, left: PAGE_PAD_X }
}

/// The header row: 32 px of button and a 1 px rule (`grid::HEADER_HEIGHT`).
const HEADER_ROW: f32 = 32.0;
/// The footer: 8 px above and below an 11.5 px line, and its 1 px rule.
const FOOTER: f32 = 8.0 + 11.5 * LINE + 8.0 + 1.0;
/// The batch bar: its 12 px button (6 px padding, 1 px border) sets the height.
const BATCH_BAR: f32 = 8.0 + (6.0 + 12.0 * LINE + 6.0 + 2.0) + 8.0 + 1.0;
/// The vertical scrollbar takes this much of the row's width (`::-webkit-scrollbar`).
const SCROLLBAR: f32 = 10.0;

/// Everything the view reads besides the state.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub catalog: &'a Catalog,
    pub palette: &'static Palette,
    pub handles: &'a HashMap<String, IconHandle>,
    /// Simple, before "More options": the advanced controls are put away.
    pub folded: bool,
    /// The table's columns beside the name, as Edit layout has them.
    pub columns: [Option<&'static str>; 7],
}

impl Ctx<'_> {
    fn shown(&self) -> Vec<&'static str> {
        self.columns.into_iter().flatten().collect()
    }

    /// Whether the column `id` is one of them.
    pub(super) fn shows(&self, id: &str) -> bool {
        self.columns.iter().flatten().any(|shown| *shown == id)
    }
}

fn t(c: &Ctx, key: &str) -> String {
    c.catalog.t(key, &[])
}

fn ta(c: &Ctx, key: &str, args: &[(&str, FluentValue)]) -> String {
    c.catalog.t(key, args)
}

fn text_arg(s: &str) -> FluentValue<'static> {
    FluentValue::from(s.to_owned())
}

/// The line under the heading (`applicationsSummary`).
pub fn summary(c: &Ctx, s: &Applications) -> String {
    let size = |bytes: u64| text_arg(&format_bytes(Some(bytes), s.units));
    match heading(&s.visible, s.filter) {
        Heading::NoSize { shown, total } => {
            ta(c, "sourcesV4.summaryNoSize", &[("shown", count(shown)), ("total", count(total))])
        }
        Heading::Filtered { shown, total, bytes } => ta(
            c,
            "app.applicationsSummaryFiltered",
            &[("shown", count(shown)), ("total", count(total)), ("size", size(bytes))],
        ),
        Heading::Whole => {
            ta(c, "app.applicationsSummary", &[("count", count(s.lists.programs.len())), ("size", size(s.all_bytes))])
        }
    }
}

/// The filters in order: each one's catalog key and count (`None` for All).
pub fn filter_entries(s: &Applications) -> Vec<(Filter, Option<(&'static str, usize)>)> {
    let counts = chip_counts(&s.lists);
    let mut entries = vec![(Filter::All, None)];
    for (filter, n, key) in [
        (Filter::Store, counts.store, "applications.filters.storeCount"),
        (Filter::Chocolatey, counts.chocolatey, "applications.filters.chocolateyCount"),
        (Filter::Extensions, counts.extensions, "applications.filters.extensionsCount"),
        (Filter::Unregistered, counts.unregistered, "applications.filters.unregisteredCount"),
        (Filter::Windows, counts.windows, "applications.filters.windowsCount"),
        (Filter::OtherUsers, counts.other_users, "applications.filters.otherUsersCount"),
        (Filter::Unsigned, counts.unsigned, "applications.filters.unsignedCount"),
        (Filter::Broken, counts.broken, "applications.filters.brokenCount"),
    ] {
        if n > 0 {
            entries.push((filter, Some((key, n))));
        }
    }
    entries
}

/// Why the list could not be read, when there is none to show.
pub(super) fn load_error(s: &Applications, c: &Ctx) -> Option<String> {
    let error = s.table.error.as_deref().filter(|_| !s.list_arrived())?;
    Some(ta(c, "applications.loadError", &[("error", text_arg(error))]))
}

/// The screen.
pub fn view<'a>(s: &'a Applications, c: Ctx<'a>) -> Element<'a, Msg> {
    let body: Element<'a, Msg> = if let Some(error) = load_error(s, &c) {
        // The raw error, in the danger colour.
        text(error)
            .size(16)
            .line_height(LINE)
            .color(c.palette.danger)
            .font(geist(font::Weight::Normal))
            .shaping(text::Shaping::Advanced)
            .into()
    } else if s.table.loading() {
        responsive(move |size| skeleton(&c, size.width)).into()
    } else {
        let mut parts = column![controls(s, &c)];
        match definition(s, &c) {
            // `-mt-2 mb-3` under the controls' `mb-4`.
            Some(d) => parts = parts.push(space().height(8)).push(d).push(space().height(12)),
            None => parts = parts.push(space().height(16)),
        }
        parts.push(responsive(move |size| panel(s, &c, size))).height(Length::Fill).into()
    };
    let page = column![head(s, &c), space().height(24), body].width(Length::Fill).height(Length::Fill);
    container(page).padding(page_padding()).width(Length::Fill).height(Length::Fill).into()
}

/// The tools beside the heading; the last goes to its own screen.
pub(super) const TOOLS: [(&str, Option<Tool>); 4] = [
    ("uninstallerV3.hunter.button", Some(Tool::Hunter)),
    ("uninstallerV3.monitor.button", Some(Tool::Monitor)),
    ("uninstallerV3.forced.button", Some(Tool::Forced)),
    ("freeUp.recentlyRemoved", None),
];

/// The heading, its summary and the tools beside it (App.jsx: `flex
/// items-baseline justify-between mb-6`). Baseline-aligned, the 30 px title
/// lands a pixel below the top of the 42 px tool buttons (measured on 3.x:
/// tools at y 80, title at 81, a 60.5 px row, so the controls start at 164.5).
fn head<'a>(s: &'a Applications, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let title = text(t(c, "app.installedApplications"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let heading = column![title, space().height(10), label(summary(c, s), 13.0, p.text_secondary)]
        .padding(Padding { top: 1.0, ..Padding::ZERO });
    // `.btn-ghost` sets no font size, so these are the page's 16 px.
    let tools =
        row(TOOLS
            .map(|(key, tool)| ghost(t(c, key), 16.0, false, Some(tool.map_or(Msg::OpenQuarantine, Msg::Inert)), p)))
        .spacing(8)
        .wrap();
    // Under the title where the window has no room beside it.
    ends_at_top(heading, tools, 16.0, 12.0)
}

/* ------------------------------------------------------------ controls */

/// One segment of a filter group (`px-3 py-1.5 rounded-lg text-[12.5px]
/// font-medium`): selected on the hover surface in the primary ink, the rest
/// muted until pointed at.
pub fn chip<'a, M: Clone + 'a>(word: String, on: bool, msg: M, p: &'static Palette) -> Element<'a, M> {
    let face = |fill: Color, ink: Color| Face { fill, border: Color::TRANSPARENT, ink };
    let look = Look {
        rest: face(Color::TRANSPARENT, p.text_muted),
        hover: face(Color::TRANSPARENT, p.text_primary),
        press: face(Color::TRANSPARENT, p.text_primary),
        selected: Some(face(p.surface_hover, p.text_primary)),
        border_width: 0.0,
        radius: 8.0,
    };
    SoftButton::new(plain(word, 12.5).font(geist(font::Weight::Medium)), look)
        .padding([6.0, 12.0])
        .selected(on)
        .on_press(msg)
        .into()
}

/// A group's frame (`flex items-center gap-1 p-1 bg-panel border rounded-xl`).
pub fn group<'a, M: 'a>(chips: Vec<Element<'a, M>>, p: &'static Palette) -> Element<'a, M> {
    // `p-1` inside the 1 px border: 40.75 px tall around 30.75 px segments.
    container(row(chips).spacing(4).align_y(Alignment::Center))
        .padding(5)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.bg_panel)),
            border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .into()
}

/// The search box (`flex-1 min-w-[240px] max-w-md`, its glass `absolute
/// left-3.5`).
fn search_box<'a>(placeholder: String, query: &str, p: &'static Palette) -> Element<'a, Msg> {
    let input = text_input(&placeholder, query)
        .on_input(Msg::Query)
        .id(SEARCH_ID)
        // `pl-10 pr-4 py-2` inside the 1 px border: 37.5 px tall.
        .padding(Padding { top: 9.0, right: 17.0, bottom: 9.0, left: 41.0 })
        .size(13)
        .line_height(LINE)
        .font(geist(font::Weight::Normal))
        .style(move |_, status| {
            let focused = matches!(status, text_input::Status::Focused { .. });
            text_input::Style {
                background: Background::Color(p.bg_panel),
                border: Border {
                    color: if focused { p.accent_primary } else { p.border_subtle },
                    width: 1.0,
                    radius: 12.0.into(),
                },
                icon: p.text_muted,
                placeholder: p.text_muted,
                value: p.text_primary,
                selection: p.accent_primary_soft,
            }
        });
    // The glass is 16 px, 14 px in from the left and centred on the box.
    let glass = container(icon(SEARCH, 16.0, p.text_muted))
        .padding(Padding { left: 14.0, ..Padding::ZERO })
        .height(Length::Fill)
        .align_y(Alignment::Center);
    container(stack![input, glass]).width(Length::Fill).into()
}

fn controls<'a>(s: &'a Applications, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let search = search_box(t(c, "applications.search.placeholder"), &s.query, p);

    let (mut sources, mut checks) = (Vec::new(), Vec::new());
    for (filter, label) in filter_entries(s) {
        let word = match label {
            Some((key, n)) => ta(c, key, &[("n", count(n))]),
            None => t(c, "applications.filters.all"),
        };
        let group = if matches!(filter, Filter::Unsigned | Filter::Broken) { &mut checks } else { &mut sources };
        group.push(chip(word, s.filter == filter, Msg::Filter(filter), p));
    }

    if filters_folded(s, c) {
        return FlexWrap::new(vec![search], 12.0, 240.0, 448.0).into();
    }
    let mut items: Vec<Element<'a, Msg>> = vec![search, group(sources, p)];
    // An action, so not a segment: only on a PC with other accounts, and only
    // until their programs have been read (that read is 2c). 3.x puts it
    // right after the sources group.
    if other_accounts_offered(s) {
        items.push(ghost(t(c, "otherV7.button"), 12.5, true, Some(Msg::Inert(Tool::OtherAccounts)), p));
    }
    if !checks.is_empty() {
        items.push(group(checks, p));
    }
    // Not a segment of either group: on or off over whichever list is chosen.
    if s.visible.hidden_count > 0 {
        let word = ta(c, "hiddenProgramsV1.showHidden", &[("n", count(s.visible.hidden_count))]);
        items.push(group(vec![chip(word, s.show_hidden, Msg::ShowHidden(!s.show_hidden), p)], p));
    }
    // Wraps rather than squeezing: with every source present the filters alone
    // are about 660 px, and at the 900 px window the search box was left 58 px
    // wide. The filters drop to their own line instead.
    FlexWrap::new(items, 12.0, 240.0, 448.0).into()
}

/// The filters are put away, unless one of them is on: a list must not be
/// narrowed by a control that cannot be seen.
pub(super) fn filters_folded(s: &Applications, c: &Ctx) -> bool {
    c.folded && s.filter == Filter::All && !s.show_hidden
}

pub(super) fn other_accounts_offered(s: &Applications) -> bool {
    !s.table.profiles.is_empty() && s.lists.other_users.is_empty()
}

/// The sentence under the controls while a filter that needs one is on:
/// what it is based on, said rather than left for a tooltip.
pub(super) fn definition_key(filter: Filter) -> Option<&'static str> {
    match filter {
        Filter::Unsigned => Some("sigV6.definition"),
        Filter::Unregistered => Some("sourcesV4.unregisteredDefinition"),
        Filter::Windows => Some("sourcesV4.windowsDefinition"),
        Filter::OtherUsers => Some("otherV7.definition"),
        _ => None,
    }
}

fn definition<'a>(s: &'a Applications, c: &Ctx<'a>) -> Option<Element<'a, Msg>> {
    let key = definition_key(s.filter)?;
    // `max-w-[72ch]`: Geist's "0" is 0.663 em.
    let sentence = text(t(c, key))
        .size(12)
        .line_height(LINE)
        .color(c.palette.text_secondary)
        .font(geist(font::Weight::Normal))
        .shaping(text::Shaping::Advanced);
    let sentence = reading(sentence, 72.0 * 0.663 * 12.0);
    if s.filter == Filter::OtherUsers {
        // Reading other accounts is 2c.
        let again = ghost(t(c, "otherV7.readAgain"), 11.5, true, Some(Msg::Inert(Tool::OtherAccounts)), c.palette);
        return Some(row![sentence, again].spacing(16).align_y(Alignment::Start).into());
    }
    Some(sentence)
}

/* --------------------------------------------------------------- table */

/// The panel: header, rows and footer. `size` is what the page leaves for
/// it, so the rows' height is known here: a list that fits is drawn without
/// a scrollbar and its rows 10 px wider, as 3.x's are.
fn panel<'a>(s: &'a Applications, c: &Ctx<'a>, size: Size) -> Element<'a, Msg> {
    let p = c.palette;
    let pane = size.width;
    let rows: Vec<&Program> = s.rows().collect();
    let heights = s.row_heights();
    let content: f32 = heights.iter().sum();
    let selected = !s.selected_rows().is_empty();
    let room = (size.height - 2.0 - HEADER_ROW - 1.0 - if selected { BATCH_BAR } else { FOOTER }).max(120.0);
    let scrolls = !rows.is_empty() && content > room;
    let cols = grid::arranged(if scrolls { pane } else { pane + SCROLLBAR }, &c.shown());
    let body_height = content.min(room);

    let body: Element<'a, Msg> = if rows.is_empty() {
        empty_state(s, c)
    } else {
        let scroll = s.scroll.min((content - body_height).max(0.0));
        let (first, last, above, below) = grid::window(&heights, scroll, body_height);
        let keyboard = s.keyboard_row();
        let mut list = column![space().height(above)].width(cols.total);
        for (i, program) in rows.iter().enumerate().take(last).skip(first) {
            if i > 0 {
                list = list.push(divider(p.border_subtle));
            }
            list = list.push(row_view(s, c, program, &cols, keyboard == Some(program.id.as_str())));
        }
        list.push(space().height(below)).into()
    };
    let bar = if scrolls {
        scrollable::Scrollbar::new().width(SCROLLBAR).scroller_width(SCROLLBAR).spacing(0)
    } else {
        scrollable::Scrollbar::hidden()
    };
    let rows_area = scrollable(body)
        .id(TABLE_ID)
        .direction(scrollable::Direction::Vertical(bar))
        .on_scroll(|v| Msg::Scrolled(v.absolute_offset().y, v.bounds().height))
        .height(if rows.is_empty() { Length::Shrink } else { Length::Fixed(body_height) })
        .width(cols.total + if scrolls { SCROLLBAR } else { 0.0 })
        .style(move |theme, status| scrollbar_style(theme, status, p));
    // One sideways scroll for the header and the rows, so a table wider than
    // the window moves them together.
    let table = column![header(s, c, &cols), rows_area];
    let sideways = scrollable(table)
        .direction(scrollable::Direction::Horizontal(scrollable::Scrollbar::new()))
        .width(Length::Fill)
        .style(move |theme, status| scrollbar_style(theme, status, p));
    // No drop shadow (3.x has one): iced paints a shadow under the whole box, so
    // behind this translucent glass it shows as a dark slab over the rows, and
    // the software renderer leaves its old edge behind when the box repaints.
    container(column![sideways, footer(s, c)])
        .padding(1)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.glass_bg)),
            border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
            shadow: Shadow::default(),
            ..container::Style::default()
        })
        .clip(true)
        .into()
}

/// 3.x's `::-webkit-scrollbar`: a 10 px bar, no track, the thumb in the
/// subtle border colour with a 2 px ring of the page colour.
pub(crate) fn scrollbar_style(
    theme: &iced::Theme,
    status: scrollable::Status,
    p: &'static Palette,
) -> scrollable::Style {
    let base = scrollable::default(theme, status);
    let rail = scrollable::Rail {
        background: None,
        border: Border::default(),
        scroller: scrollable::Scroller {
            background: Background::Color(p.border_subtle),
            border: Border { color: p.bg_base, width: 2.0, radius: 8.0.into() },
        },
    };
    scrollable::Style { vertical_rail: rail, horizontal_rail: rail, gap: None, ..base }
}

fn divider<'a>(color: Color) -> Element<'a, Msg> {
    container(space().height(1))
        .width(Length::Fill)
        .style(move |_| container::Style { background: Some(Background::Color(color)), ..container::Style::default() })
        .into()
}

fn cell<'a>(w: f32, content: impl Into<Element<'a, Msg>>) -> Element<'a, Msg> {
    container(content).width(w).clip(true).align_y(Alignment::Center).into()
}

fn header<'a>(s: &'a Applications, c: &Ctx<'a>, cols: &Columns) -> Element<'a, Msg> {
    let p = c.palette;
    let head = |w: f32, key: &str, col: SortColumn, right: bool| -> Element<'a, Msg> {
        let active = s.sort.column == col;
        let mut inner = row![mono_plain(t(c, key), 11.0)].spacing(4).align_y(Alignment::Center);
        if active {
            inner = inner.push(icon(
                if s.sort.direction == Direction::Asc { ARROW_UP } else { ARROW_DOWN },
                9.0,
                p.text_primary,
            ));
        }
        button(
            container(inner)
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(if right { Alignment::End } else { Alignment::Start })
                .align_y(Alignment::Center),
        )
        .padding(0)
        .height(HEADER_ROW)
        .width(w)
        .on_press(Msg::Sort(col))
        .style(move |_, status| button::Style {
            text_color: if active || matches!(status, button::Status::Hovered | button::Status::Pressed) {
                p.text_primary
            } else {
                p.text_muted
            },
            ..button::Style::default()
        })
        .into()
    };
    let plain_head = |w: f32, key: &str| -> Element<'a, Msg> { cell(w, mono_label(t(c, key), 11.0, p.text_muted)) };
    let selectable = !s.selectable().is_empty();
    let mut r = row![
        cell(cols.select, checkbox(s.all_selected(), selectable, Msg::ToggleAll, p)),
        head(cols.name, "applications.columns.application", SortColumn::Name, false),
    ];
    for id in &cols.order {
        r = r.push(match *id {
            "size" => head(cols.size, "applications.columns.size", SortColumn::SizeBytes, true),
            "version" => {
                let w = cols.version.unwrap_or_default();
                head(w, "applications.columns.version", SortColumn::Version, false)
            }
            "type" => head(cols.kind, "applications.columns.type", SortColumn::Architecture, false),
            "installed" => head(cols.installed, "applications.columns.installed", SortColumn::InstallDate, false),
            "new" => head(cols.new, "applications.columns.new", SortColumn::Recent, false),
            "company" => head(cols.publisher, "applications.columns.company", SortColumn::Publisher, false),
            _ => plain_head(cols.website.unwrap_or_default(), "applications.columns.website"),
        });
    }
    r = r.push(space().width(cols.action));
    let bar = container(r.spacing(GAP).padding([0.0, ROW_PAD_X]).height(HEADER_ROW).align_y(Alignment::Center))
        .width(cols.total)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.glass_bg)),
            ..container::Style::default()
        });
    column![bar, container(divider(p.border_subtle)).width(cols.total)].into()
}

/// The size ramp: quiet, brighter, amber, amber and heavier. Never red.
fn size_look(tone: Tone, p: &Palette) -> (Color, font::Weight) {
    match tone {
        Tone::Low => (p.text_secondary, font::Weight::Normal),
        Tone::Moderate => (p.text_primary, font::Weight::Normal),
        // Amber only for the largest band (3.3.0): 2 GB and up was most of
        // a sorted list, so the colour said nothing.
        Tone::High => (p.text_primary, font::Weight::Medium),
        Tone::Peak => (p.warning, font::Weight::Semibold),
    }
}

/// The badges after a row's name, in 3.x's order, with the width each takes.
pub(super) fn badges(s: &Applications, c: &Ctx, program: &Program) -> Vec<(String, BadgeKind)> {
    let word = |key: &str| t(c, key);
    let mut out = Vec::new();
    if s.show_hidden && is_program_hidden(program, &s.hidden) {
        out.push((word("hiddenProgramsV1.badge"), BadgeKind::Muted));
    }
    if program.is_orphaned() {
        out.push((word("applications.badges.broken"), BadgeKind::Danger));
    }
    if s.running.contains_key(&program.id) {
        out.push((word("applications.badges.running"), BadgeKind::Success));
    }
    if program.source == Source::Store {
        out.push((word("applications.badges.store"), BadgeKind::Neutral));
    }
    if program.source == Source::Extension {
        out.push((program.browser.clone().unwrap_or_default(), BadgeKind::Neutral));
    }
    if program.source == Source::Chocolatey || program.chocolatey_id.is_some() {
        out.push((word("sourcesV4.badges.chocolatey"), BadgeKind::Neutral));
    }
    if program.source == Source::OtherUser {
        out.push((program.owner.clone().unwrap_or_default(), BadgeKind::Neutral));
    }
    if program.source == Source::Unregistered {
        out.push((word("sourcesV4.badges.unregistered"), BadgeKind::Neutral));
    }
    match program.source {
        Source::Feature => out.push((word("sourcesV4.badges.feature"), BadgeKind::Neutral)),
        Source::Update => out.push((word("sourcesV4.badges.update"), BadgeKind::Neutral)),
        _ => {}
    }
    match program.signature.as_ref().map(|g| g.status) {
        Some(SigStatus::Unsigned) => out.push((word("sigV6.badges.unsigned"), BadgeKind::Muted)),
        Some(SigStatus::Broken) => out.push((word("sigV6.badges.broken"), BadgeKind::Danger)),
        _ => {}
    }
    if program.source == Source::Extension && program.enabled == Some(false) {
        out.push((word("applications.badges.disabled"), BadgeKind::Muted));
    }
    // 3.x decides Monitored over the programs list only.
    if s.showing_programs() && trace_for_program(program, &s.table.traces).is_some() {
        out.push((word("uninstallerV3.monitor.badge"), BadgeKind::Accent));
    }
    out
}

fn row_view<'a>(
    s: &'a Applications,
    c: &Ctx<'a>,
    program: &'a Program,
    cols: &Columns,
    focused: bool,
) -> Element<'a, Msg> {
    let p = c.palette;
    let id = program.id.clone();
    // 3.x shades a row on `hover:` and `focus-visible:` (keyboard focus) only,
    // and shows its actions on hover or `focus-within`: a click does neither
    // once the pointer has gone.
    let hot = s.hover.as_deref() == Some(program.id.as_str()) || focused;

    // The name keeps at least 9ch; the badges clip after it.
    let tags = badges(s, c, program);
    let taken: f32 = tags.iter().map(|(w, _)| badge_width(w.chars().count()) + GAP).sum();
    let name_room = (cols.name - 20.0 - GAP - taken).max(9.0 * 0.663 * 12.5);
    let mut name_cell = row![
        tile(&program.name, &program.publisher, c.handles.get(&program.id)),
        container(label(fit(&program.name, name_room, 12.5, false), 12.5, p.text_primary))
            .max_width(name_room)
            .clip(true),
    ]
    .spacing(GAP)
    .align_y(Alignment::Center);
    for (word, kind) in &tags {
        name_cell = name_cell.push(badge(word, *kind, p));
    }

    let (size_ink, size_weight) = size_look(size_tone(program.size_bytes), p);
    let size = mono_label(format_bytes(program.size_bytes, s.units), 12.0, size_ink).font(mono(size_weight));
    let dash = "\u{2014}".to_owned();
    let installed = program.install_date.as_deref().and_then(format_short_date).unwrap_or_else(|| dash.clone());
    let installed_ink = if program.install_date_approximate { p.text_muted } else { p.text_secondary };
    // Blank, not a dash, for everything that is not new.
    let new_cell: Element<'a, Msg> = if is_recently_installed(program, s.today) {
        chip_box(t(c, "applications.columns.new"), p.surface_hover, p.text_secondary, p.control_border)
    } else {
        space().into()
    };

    let mut r = row![
        cell(cols.select, checkbox(s.selected.contains(&program.id), can_batch(program), Msg::Toggle(id.clone()), p)),
        cell(cols.name, name_cell),
    ];
    let arch = program.architecture.map_or_else(|| dash.clone(), |a| a.label().to_owned());
    // Each is made once: an order names a column only once.
    let mut size = Some(size);
    let mut new_cell = Some(new_cell);
    for column in &cols.order {
        r = r.push(match *column {
            "size" => cell(
                cols.size,
                size.take().map_or_else(
                    || space().into(),
                    |size| Element::from(container(size).width(Length::Fill).align_x(Alignment::End)),
                ),
            ),
            "version" => {
                let w = cols.version.unwrap_or_default();
                let v = if program.version.is_empty() { dash.clone() } else { fit(&program.version, w, 11.5, true) };
                cell(w, mono_label(v, 11.5, p.text_secondary))
            }
            "type" => cell(cols.kind, mono_label(arch.clone(), 11.5, p.text_muted)),
            "installed" => cell(cols.installed, mono_label(installed.clone(), 11.5, installed_ink)),
            "new" => cell(cols.new, new_cell.take().unwrap_or_else(|| space().into())),
            "company" => cell(
                cols.publisher,
                label(fit(&program.publisher, cols.publisher, 11.5, false), 11.5, p.text_secondary),
            ),
            _ => {
                let w = cols.website.unwrap_or_default();
                let site = program.website.as_deref().map_or_else(
                    || dash.clone(),
                    |u| {
                        let bare = u.strip_prefix("https://").or_else(|| u.strip_prefix("http://")).unwrap_or(u);
                        fit(bare, w, 11.5, true)
                    },
                );
                cell(w, mono_label(site, 11.5, p.text_muted))
            }
        });
    }
    r = r.push(cell(cols.action, container(actions(s, c, program, hot)).width(Length::Fill).align_x(Alignment::End)));

    mouse_area(
        container(r.spacing(GAP).padding([0.0, ROW_PAD_X]).align_y(Alignment::Center))
            .height(row_height(program))
            .width(cols.total)
            .align_y(Alignment::Center)
            .style(move |_| container::Style {
                background: hot.then_some(Background::Color(p.surface_hover)),
                ..container::Style::default()
            }),
    )
    .on_enter(Msg::Hover(Some(id.clone())))
    .on_exit(Msg::Unhover(id.clone()))
    .on_press(Msg::FocusRow(id))
    .into()
}

/// The row's buttons, shown on hover or when the row has the keyboard, on
/// their own opaque backing. All of them change the machine and are inert
/// until 2b and 2c, except Folder. An extension's "via browser" is always shown.
fn actions<'a>(s: &'a Applications, c: &Ctx<'a>, program: &'a Program, shown: bool) -> Element<'a, Msg> {
    let p = c.palette;
    let mut backing: Vec<Element<'a, Msg>> = Vec::new();
    if shown {
        if let Some(location) = &program.install_location {
            let missing = s.folder_missing.contains(location);
            let word = t(c, if missing { "applications.reveal.notFound" } else { "applications.reveal.button" });
            backing.push(ghost(word, 11.0, true, Some(Msg::OpenFolder(location.clone())), p));
        }
        let quiet = |key: &str| -> Element<'a, Msg> {
            container(mono_label(t(c, key), 11.0, p.text_muted)).padding([0.0, 8.0]).into()
        };
        match program.source {
            Source::Extension => {
                backing.push(ghost(
                    t(c, "uninstallerV3.extensions.manage"),
                    11.0,
                    true,
                    Some(Msg::ManageExtension(program.id.clone())),
                    p,
                ));
            }
            Source::Feature if program.feature_protected => backing.push(quiet("sourcesV4.actions.required")),
            Source::Feature => {
                backing.push(remove(t(c, "sourcesV4.actions.turnOff"), Msg::RemoveSource(program.id.clone()), p))
            }
            Source::Update | Source::Chocolatey => {
                backing.push(remove(t(c, "applications.uninstall"), Msg::RemoveSource(program.id.clone()), p))
            }
            Source::OtherUser => {
                if program.install_location.is_some() {
                    backing.push(remove(t(c, "sourcesV4.actions.remove"), Msg::RemoveLeftover(program.id.clone()), p));
                }
            }
            Source::Unregistered => {
                backing.push(remove(t(c, "sourcesV4.actions.remove"), Msg::RemoveLeftover(program.id.clone()), p))
            }
            // 3.x: `program.nonRemovable` truthy. The merge already reads an
            // unknown flag as "not removable", so a Store row always has one.
            Source::Store if program.non_removable == Some(true) => {
                backing.push(ghost(t(c, "applications.inWindows.button"), 11.0, true, Some(Msg::InWindows), p));
            }
            Source::Store => {
                backing.push(remove(t(c, "applications.uninstall"), Msg::RemoveStore(program.id.clone()), p))
            }
            Source::Registry => {
                let (word, msg) = if program.is_orphaned() {
                    ("applications.forceRemove", Msg::ForceRemove(program.id.clone()))
                } else {
                    ("applications.uninstall", Msg::Uninstall(program.id.clone()))
                };
                backing.push(remove(t(c, word), msg, p));
            }
        }
    }
    let mut r = row![].spacing(6).align_y(Alignment::Center);
    if !backing.is_empty() {
        let fill = over(p.surface_hover, p.bg_panel);
        r = r.push(container(row(backing).spacing(6).align_y(Alignment::Center)).padding([2.0, 4.0]).style(
            move |_| container::Style {
                background: Some(Background::Color(fill)),
                border: Border { radius: 6.0.into(), ..Border::default() },
                ..container::Style::default()
            },
        ));
    }
    if program.source == Source::Extension {
        // Removing one is a browser operation, not an uninstaller.
        r = r.push(mono_label(t(c, "applications.viaBrowser"), 11.0, p.text_muted));
    }
    r.into()
}

/* -------------------------------------------------------------- footer */

/// The footer's count, when nothing is ticked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FooterCount {
    /// "N installations".
    Installations(usize),
    /// "Showing N of M": M is the list being filtered.
    ShowingOf(usize, usize),
}

/// 3.x (ProgramList.jsx) compares the shown rows with the programs list's
/// length whatever the filter; otherwise it counts against the list being
/// filtered (extensions are their own list).
pub fn footer_count(s: &Applications) -> FooterCount {
    let shown = s.visible.rows.len();
    if shown == s.lists.programs.len() {
        FooterCount::Installations(s.lists.programs.len())
    } else {
        FooterCount::ShowingOf(shown, s.list().len())
    }
}

/// "3 selected · 1.2 GB (1 of unknown size)", in the footer's three inks.
fn selected_parts(s: &Applications, selected: &[&Program], c: &Ctx) -> (String, String, Option<String>) {
    let (n, bytes, unknown) = batch_summary(selected);
    let more = (unknown > 0).then(|| ta(c, "applications.footer.unknownSizes", &[("count", count(unknown))]));
    (ta(c, "applications.footer.selected", &[("count", count(n))]), format_bytes(Some(bytes), s.units), more)
}

pub(super) fn selected_words(s: &Applications, selected: &[&Program], c: &Ctx) -> String {
    let (n, size, more) = selected_parts(s, selected, c);
    [Some(format!("{n}, {size}")), more].into_iter().flatten().collect::<Vec<_>>().join(" ")
}

/// What the footer says with nothing ticked: how many are shown, how many are
/// new, and what they take.
pub(super) fn shown_words(s: &Applications, c: &Ctx) -> Vec<String> {
    let [line, new, total] = shown_parts(s, c);
    [line, new, total].into_iter().flatten().collect()
}

fn shown_parts(s: &Applications, c: &Ctx) -> [Option<String>; 3] {
    let v = &s.visible;
    let line = match footer_count(s) {
        FooterCount::Installations(n) => ta(c, "applications.footer.installations", &[("count", count(n))]),
        FooterCount::ShowingOf(shown, total) => {
            ta(c, "applications.footer.showingOf", &[("shown", count(shown)), ("total", count(total))])
        }
    };
    let new = (v.new_count > 0).then(|| {
        let args = [("count", count(v.new_count)), ("days", count(RECENT_DAYS as usize))];
        ta(c, "applications.footer.newInDays", &args)
    });
    // Windows' features and updates have no size to add up.
    let total = (s.filter != Filter::Windows)
        .then(|| format!("{} {}", format_bytes(Some(v.total_bytes), s.units), t(c, "applications.footer.total")));
    [Some(line), new, total]
}

fn footer<'a>(s: &'a Applications, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let selected = s.selected_rows();
    if !selected.is_empty() {
        // The footer becomes the batch bar once anything is ticked.
        let (words, size, more) = selected_parts(s, &selected, c);
        let mut left = row![
            label(words, 12.0, p.text_primary).font(geist(font::Weight::Medium)),
            label(" \u{b7} ", 12.0, p.text_secondary),
            mono_label(size, 12.0, p.text_secondary),
        ]
        .align_y(Alignment::Center);
        if let Some(more) = more {
            left = left.push(label(format!(" {more}"), 12.0, p.text_muted));
        }
        let clear = button(plain(t(c, "applications.footer.clear"), 11.5))
            .padding([0.0, 8.0])
            .height(24)
            .on_press(Msg::ClearSelection)
            .style(move |_, status| button::Style {
                text_color: if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                    p.accent_primary
                } else {
                    p.text_secondary
                },
                ..button::Style::default()
            });
        // `.btn-danger`. The batch uninstall is 2b.
        let uninstall = button(
            plain(ta(c, "applications.footer.uninstallCount", &[("count", count(selected.len()))]), 12.0)
                .font(geist(font::Weight::Medium)),
        )
        // `.btn-danger`'s 6 px by 14 inside its 1 px border.
        .padding([7.0, 15.0])
        .on_press(Msg::BatchUninstall)
        .style(move |_, status| {
            let (fill, ink, edge) = match status {
                button::Status::Pressed => (p.danger_soft_active, p.danger_ink_hover, p.danger_edge_hover),
                button::Status::Hovered => (p.danger_soft_hover, p.danger_ink_hover, p.danger_edge_hover),
                _ => (p.danger_soft, p.danger_ink, p.danger_edge),
            };
            button::Style {
                background: Some(Background::Color(fill)),
                border: Border { color: edge, width: 1.0, radius: 9999.0.into() },
                text_color: ink,
                ..button::Style::default()
            }
        });
        let bar =
            row![left, space().width(Length::Fill), row![clear, uninstall].spacing(10).align_y(Alignment::Center)]
                .spacing(16)
                .align_y(Alignment::Center)
                .padding([8.0, 16.0]);
        let tint = with_alpha(p.accent_primary, 0.07);
        return column![
            divider(with_alpha(p.accent_primary, 0.25)),
            container(bar).width(Length::Fill).style(move |_| container::Style {
                background: Some(Background::Color(tint)),
                ..container::Style::default()
            }),
        ]
        .into();
    }
    let [line, new, total] = shown_parts(s, c);
    let mut left = row![line.map(|line| mono_label(line, 11.5, p.text_muted))];
    if let Some(new) = new {
        left = left.push(mono_label(format!(" \u{b7} {new}"), 11.5, p.text_secondary));
    }
    let r = row![left, space().width(Length::Fill)]
        .push(total.map(|total| mono_label(total, 11.5, p.text_muted)))
        .spacing(16)
        .align_y(Alignment::Center);
    column![
        divider(p.border_subtle),
        container(r.padding([8.0, 16.0])).width(Length::Fill).style(move |_| container::Style {
            background: Some(Background::Color(p.surface_subtle)),
            ..container::Style::default()
        }),
    ]
    .into()
}

/* -------------------------------------------------------------- states */

/// Why no row is shown, and the button that brings some back.
pub(super) struct Empty {
    pub message: String,
    pub second: Option<String>,
    pub word: String,
    pub press: Msg,
}

pub(super) fn empty_words(s: &Applications, c: &Ctx) -> Empty {
    let q = s.query.trim();
    let filter_word = t(c, &format!("applications.filters.{}", s.filter.key()));
    let all_hidden =
        q.is_empty() && !s.show_hidden && s.visible.hidden_count > 0 && s.visible.hidden_count == s.visible.in_filter;
    if q.is_empty() && s.filter == Filter::All && s.lists.programs.is_empty() {
        // 'all' plus an empty query never filters anything out, so this means
        // the read itself found no programs, and a real Windows install always
        // has dozens (a fresh Windows 10 once showed this screen empty).
        return Empty {
            message: t(c, "applications.empty.noPrograms"),
            second: None,
            word: t(c, "applications.retry"),
            press: Msg::Retry,
        };
    }
    if all_hidden {
        // "Clear search and filters" would bring nothing back.
        return Empty {
            message: t(c, "hiddenProgramsV1.allHidden"),
            second: None,
            word: ta(c, "hiddenProgramsV1.showHidden", &[("n", count(s.visible.hidden_count))]),
            press: Msg::ShowHidden(true),
        };
    }
    // Almost always a filter the person forgot, not an empty machine.
    let message = match (q.is_empty(), s.filter == Filter::All) {
        (false, false) => ta(
            c,
            "applications.empty.withQueryAndFilter",
            &[("query", text_arg(q)), ("filterLabel", text_arg(&filter_word))],
        ),
        (false, true) => ta(c, "applications.empty.withQuery", &[("query", text_arg(q))]),
        _ => ta(c, "applications.empty.withFilter", &[("filterLabel", text_arg(&filter_word))]),
    };
    Empty {
        message,
        second: Some(ta(c, "applications.empty.hiddenCount", &[("count", count(s.list().len()))])),
        word: t(c, "applications.empty.clear"),
        press: Msg::ClearFilters,
    }
}

fn empty_state<'a>(s: &'a Applications, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let Empty { message, second, word, press } = empty_words(s, c);
    let mut col = column![label(message, 13.0, p.text_secondary)].align_x(Alignment::Center);
    if let Some(second) = second {
        col = col.push(space().height(6)).push(label(second, 12.5, p.text_muted));
    }
    let col = col.push(space().height(16)).push(ghost(word, 12.5, true, Some(press), p));
    container(col).width(Length::Fill).padding([64.0, 24.0]).align_x(Alignment::Center).into()
}

/// `TableSkeleton.jsx`: the real column headers and ten rows of bars, in
/// its own grid (`gap-3 px-5`, every column but the checkbox and the action,
/// Version and Website included). The bars breathe as 3.x's rows do, at 30
/// frames a second and only while the list loads ([`breath`]).
fn skeleton<'a>(c: &Ctx<'a>, pane: f32) -> Element<'a, Msg> {
    let p = c.palette;
    // (catalog word, 3.x column key, fixed width or (floor, fr)).
    const TRACKS: [(&str, &str, f32, f32); 8] = [
        ("application", "name", 190.0, 1.0),
        ("size", "size", 72.0, 0.0),
        ("version", "version", 128.0, 0.0),
        ("type", "architecture", 52.0, 0.0),
        ("installed", "installDate", 74.0, 0.0),
        ("new", "recent", 46.0, 0.0),
        ("company", "publisher", 112.0, 0.7),
        ("website", "website", 92.0, 0.6),
    ];
    let fixed: f32 = TRACKS.iter().filter(|t| t.3 == 0.0).map(|t| t.2).sum();
    let flexible: Vec<(f32, f32)> = TRACKS.iter().filter(|t| t.3 > 0.0).map(|t| (t.2, t.3)).collect();
    let free = pane - 2.0 - 40.0 - fixed - 12.0 * (TRACKS.len() as f32 - 1.0);
    let mut shared = grid::share(free, &flexible).into_iter();
    let widths: Vec<f32> = TRACKS.iter().map(|t| if t.3 > 0.0 { shared.next().unwrap_or(t.2) } else { t.2 }).collect();

    let head = TRACKS.iter().zip(&widths).fold(row![].spacing(12), |r, (track, w)| {
        let word = t(c, &format!("applications.columns.{}", track.0));
        r.push(cell(*w, mono_label(word, 11.0, p.text_muted)))
    });
    let head = container(head.padding([8.0, 20.0])).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.surface_subtle)),
        ..container::Style::default()
    });
    let mut body = column![head, divider(p.border_subtle)].width(Length::Fill);
    for i in 0..10usize {
        let bars = TRACKS.iter().zip(&widths).fold(row![].spacing(12).align_y(Alignment::Center), |r, (track, w)| {
            // Seeded off the row and the column key, as 3.x's are.
            let share = (45 + (i * 7 + track.1.len() * 11) % 45) as f32 / 100.0;
            let bar = breath::bar(w * share, 9.0, p.surface_subtle, p.surface_strong, breath::row_delay(i));
            r.push(cell(*w, bar))
        });
        if i > 0 {
            body = body.push(divider(p.border_subtle));
        }
        body = body.push(bars.padding([10.0, 20.0]));
    }
    body = body
        .push(divider(p.border_subtle))
        .push(container(mono_label(t(c, "applications.loading"), 11.5, p.text_muted)).padding([10.0, 20.0]));
    container(body)
        .padding(1)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.glass_bg)),
            border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .clip(true)
        .into()
}

#[cfg(test)]
mod tests {
    use super::super::widgets::laid_out;
    use super::{Filter, Msg, chip, group, search_box};
    use crate::theme::palette;

    /// Measured on 3.x at 1264 x 800: the search box is 37.5 px tall and a
    /// filter group 40.75 px around its 30.75 px segments (each with the
    /// 1 px border outside its padding, as CSS lays it out).
    #[test]
    fn the_search_box_and_filter_groups_are_as_tall_as_3x_draws_them() {
        let p = palette(false);
        assert_eq!(laid_out(search_box("Search applications".into(), "", p)).height, 37.5);
        let segment = || chip("All".into(), true, Msg::Filter(Filter::All), p);
        assert_eq!(laid_out(segment()).height, 30.75);
        assert_eq!(laid_out(group(vec![segment(), segment()], p)).height, 40.75);
    }
}
