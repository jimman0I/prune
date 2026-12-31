//! The Startup screen put together: how many entries there are, what can be done
//! with all of them, then the entries by the place Windows reads them from.
use crate::density;
use iced::widget::{Row, button, column, container, mouse_area, responsive, row, space, stack, text, text_input};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, font};
use prune_core::i18n::{FluentValue, count};
use prune_core::startup::careful::careful;
use prune_core::startup::model::{Group, Item};

use super::careful::reason;
use super::picks::mark_words;
use super::state::{Msg, Startup, Which};
use crate::applications::grid::share;
use crate::applications::view::{PAGE_PAD_X, page_padding};
use crate::applications::widgets::{
    ARROW_DOWN, BadgeKind, LINE, SEARCH, TICK, badge, ghost, ghost_box, icon, mono_label, mono_plain, plain,
    recommended_mark, tile, with_alpha,
};
use crate::breath;
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts::{self, hairline};
use crate::disk_map::Ctx;
use crate::lit::lit;
use crate::measure;
use crate::rail::COLLAPSED_WIDTH;
use crate::reading::reading;
use crate::screen::{geist, mono};
use crate::theme::Palette;
use crate::uninstall::view::label;

pub const PAGE_ID: &str = "startup-page";
pub const SEARCH_ID: &str = "startup-search";

const GAP: f32 = 12.0;
/// A row's sides. The tick's target reaches 5 px to the left of the tick.
const PAD_LEFT: f32 = 15.0;
const PAD_RIGHT: f32 = 20.0;
const TICK_COLUMN: f32 = 35.0;
const ICON: f32 = 20.0;
const STATUS: f32 = 104.0;
const ACTIONS: f32 = 28.0;
/// From this wide a window on, the description has a column.
const WIDE: f32 = 1100.0;
const NOTHING: &str = "\u{2014}";

const DOTS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><circle cx="5" cy="12" r="1.8"/><circle cx="12" cy="12" r="1.8"/><circle cx="19" cy="12" r="1.8"/></svg>"##;

/// The columns beside the name that show, in order.
pub type Shown = [Option<&'static str>; 4];

/// Every column, in Prune's own order.
pub const EVERY_COLUMN: Shown = [Some("command"), Some("description"), Some("publisher"), Some("status")];

/// How wide the columns are.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Widths {
    pub name: f32,
    /// 0 where it is hidden.
    pub command: f32,
    /// `None` where it is hidden or there is no room for it.
    pub description: Option<f32>,
    /// 0 where it is hidden.
    pub publisher: f32,
    /// The columns that show.
    pub order: Shown,
}

/// For a table `width` px wide.
pub fn widths(width: f32, wide: bool) -> Widths {
    arranged_widths(width, wide, EVERY_COLUMN)
}

/// The same with the columns Edit layout has showing, in its order.
pub fn arranged_widths(width: f32, wide: bool, shown: Shown) -> Widths {
    let mut showing = shown.into_iter().flatten().filter(|id| wide || *id != "description");
    let order: Shown = std::array::from_fn(|_| showing.next());
    let has = |id: &str| order.iter().flatten().any(|shown| *shown == id);
    // The tick, the icon, the name, the menu, and each column.
    let gaps = 3.0 + order.iter().flatten().count() as f32;
    let status = if has("status") { STATUS } else { 0.0 };
    let fixed = 2.0 + PAD_LEFT + PAD_RIGHT + TICK_COLUMN + ICON + status + ACTIONS + gaps * GAP;
    let flexible = [("command", 1.3), ("publisher", 0.8), ("description", 0.9)];
    let mut tracks = vec![(0.0, 0.9)];
    tracks.extend(flexible.iter().filter(|(id, _)| has(id)).map(|(_, fr)| (0.0, *fr)));
    let mut shares = share((width - fixed).max(0.0), &tracks).into_iter();
    let name = shares.next().unwrap_or_default();
    let mut of = |id: &str| has(id).then(|| shares.next().unwrap_or_default());
    let command = of("command").unwrap_or_default();
    let publisher = of("publisher").unwrap_or_default();
    Widths { name, command, description: of("description"), publisher, order }
}

pub fn view<'a>(s: &'a Startup, c: Ctx<'a>, shown: Shown, order: Vec<String>) -> Element<'a, Msg> {
    responsive(move |size| {
        let width = size.width - 2.0 * PAGE_PAD_X;
        let columns = arranged_widths(width, size.width + COLLAPSED_WIDTH >= WIDE, shown);
        let page = container(body(s, c, columns, &order)).padding(page_padding());
        parts::scroll(page.width(Length::Fill), c.palette).id(PAGE_ID).height(Length::Fill).into()
    })
    .into()
}

fn body<'a>(s: &'a Startup, c: Ctx<'a>, w: Widths, order: &[String]) -> Element<'a, Msg> {
    let p = c.palette;
    let title = text(c.t("startup.title"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let about = reading(label(c.t("startup.subtitle"), 13.0, p.text_secondary), 780.0);
    let out = column![title, space().height(8), about, space().height(24)];
    if let Some(error) = &s.error {
        return out.push(panel(label(load_error(error, &c), 13.0, p.danger_ink), p).padding(24)).into();
    }
    let Some(items) = &s.items else { return out.push(skeleton(&c, w)).into() };
    if items.is_empty() {
        let lines = column![
            label(c.t("startup.empty.heading"), 13.5, p.text_secondary),
            container(label(c.t("startup.empty.body"), 12.5, p.text_muted).align_x(Alignment::Center)).max_width(400),
        ]
        .spacing(6)
        .align_x(Alignment::Center);
        return out.push(panel(container(lines).center_x(Length::Fill), p).padding(32)).into();
    }
    let (groups, away) = shown_groups(s, &c, order);
    let list = if groups.is_empty() {
        let words = label(no_matches(s, &c), 13.0, p.text_secondary);
        panel(container(words).center_x(Length::Fill), p).padding(24).into()
    } else {
        table(s, &c, groups, w)
    };
    let note = |key: &str| reading(label(c.t(key), 11.5, p.text_muted), 480.0);
    let out = match folded_note(away, &c) {
        Some(words) => out.push(label(words, 12.5, p.text_secondary)).push(space().height(12)),
        None => out,
    };
    out.push(totals(s, &c))
        .push(space().height(16))
        .push(tools(s, &c))
        .push(space().height(16))
        .push(list)
        .push(space().height(16))
        .push(note("startup.footerNote"))
        .push(space().height(8))
        .push(note("startup.footerNoteSystem"))
        .into()
}

fn panel<'a>(content: impl Into<Element<'a, Msg>>, p: &'static Palette) -> container::Container<'a, Msg> {
    container(content).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.glass_bg)),
        border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    })
}

pub fn load_error(error: &str, c: &Ctx) -> String {
    c.ta("startup.loadError", &[("error", FluentValue::from(error.to_owned()))])
}

pub fn no_matches(s: &Startup, c: &Ctx) -> String {
    c.ta("startup.search.noMatches", &[("query", FluentValue::from(s.query.trim().to_owned()))])
}

/// The groups on show, and how many entries are put away with the folded ones:
/// services and scheduled tasks. A search looks through everything.
pub fn shown_groups(s: &Startup, c: &Ctx, order: &[String]) -> (Vec<Group>, usize) {
    let mut groups = s.groups();
    // Where Edit layout has put them.
    groups.sort_by_key(|g| order.iter().position(|key| *key == g.key));
    if !c.folded || !s.query.trim().is_empty() {
        return (groups, 0);
    }
    let mut away = 0;
    groups.retain(|g| {
        let first = g.items.first().map(|&i| s.list()[i].source);
        let keep = !matches!(
            first,
            Some(prune_core::startup::model::Source::Task | prune_core::startup::model::Source::Service)
        );
        away += if keep { 0 } else { g.items.len() };
        keep
    });
    (groups, away)
}

pub fn folded_note(away: usize, c: &Ctx) -> Option<String> {
    (away > 0).then(|| c.ta("startup.foldedNote", &[("n", count(away))]))
}

/* --------------------------------------------------------- above the table */

/// How many there are, and how many of them point at nothing.
pub fn total_words(s: &Startup, c: &Ctx) -> (Vec<String>, Option<String>) {
    let n = s.counts();
    let word = |key: &str, n: usize| c.ta(key, &[("n", count(n))]);
    let all = vec![
        word("startup.counts.total", n.total),
        word("startup.counts.enabled", n.enabled),
        word("startup.counts.runningNow", n.running),
    ];
    (all, (n.broken > 0).then(|| word("startup.counts.broken", n.broken)))
}

fn totals<'a>(s: &'a Startup, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let (all, broken) = total_words(s, c);
    let all = all.into_iter().map(|w| plain(w, 12.5).color(p.text_primary).font(geist(font::Weight::Medium)).into());
    let broken = broken.map(|w| plain(w, 12.5).color(p.danger_ink).into());
    Row::with_children(all.chain(broken)).spacing(16).wrap().vertical_spacing(4).into()
}

/// The buttons that take entries away: only where there are any to take.
pub fn removals(s: &Startup, c: &Ctx) -> Vec<(String, Option<Msg>)> {
    // Folded, some of what they would take is not on screen.
    if c.folded {
        return Vec::new();
    }
    let one = |(which, key): (Which, &str)| {
        let n = s.batch(which).ids.len();
        if s.removing_all == Some(which) {
            return Some((c.t(&format!("startup.{key}.removing")), None));
        }
        let word = c.ta(&format!("startup.{key}.button"), &[("n", count(n))]);
        (n > 0).then(|| (word, s.removing_all.is_none().then_some(Msg::RemoveAll(which))))
    };
    [(Which::Broken, "removeInvalid"), (Which::Disabled, "removeDisabled")].into_iter().filter_map(one).collect()
}

fn tools<'a>(s: &'a Startup, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let mut buttons: Vec<Element<'a, Msg>> = Vec::new();
    for (word, press) in removals(s, c) {
        let ink = if press.is_some() { p.danger_ink } else { p.danger_ink.scale_alpha(0.45) };
        buttons.push(ghost_box(plain(word, 12.5).color(ink).font(geist(font::Weight::Medium)), press, p));
    }
    if !c.folded {
        buttons.push(ghost(c.t("startup.add.button"), 12.5, true, Some(Msg::Add), p));
        let export = row![
            plain(c.t("startup.export.button"), 12.5).font(geist(font::Weight::Medium)),
            icon(ARROW_DOWN, 10.0, p.text_primary)
        ]
        .spacing(6)
        .align_y(Alignment::Center);
        buttons.push(ghost_box(export, Some(Msg::ExportMenu), p));
    }
    ends(search(s, c), Row::with_children(buttons).spacing(8).wrap().vertical_spacing(8), 8.0, 8.0)
}

fn search<'a>(s: &'a Startup, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let input = text_input(&c.t("startup.search.placeholder"), &s.query)
        .on_input(Msg::Search)
        .id(SEARCH_ID)
        .padding(Padding { top: 9.0, right: 32.0, bottom: 9.0, left: 34.0 })
        .size(12.5)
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
    let glass = container(icon(SEARCH, 14.0, p.text_muted)).padding([0.0, 12.0]).center_y(Length::Fill);
    let mut all = stack![input, glass];
    if !s.query.is_empty() {
        let clear = parts::cross(Some(Msg::Search(String::new())), p);
        all = all.push(container(clear).padding([0.0, 5.0]).align_right(Length::Fill).center_y(Length::Fill));
    }
    container(all).width(340).into()
}

/* --------------------------------------------------------------- the table */

/// The heads of the columns that have one, each with its width.
fn heads(c: &Ctx, w: Widths) -> Vec<(String, f32)> {
    let width = |id: &str| match id {
        "command" => w.command,
        "description" => w.description.unwrap_or_default(),
        "publisher" => w.publisher,
        _ => STATUS,
    };
    let columns = w.order.into_iter().flatten().map(|id| (id, width(id)));
    std::iter::once(("name", w.name))
        .chain(columns)
        .map(|(key, width)| (c.t(&format!("startup.columns.{key}")), width))
        .collect()
}

fn header<'a>(c: &Ctx<'a>, w: Widths) -> Element<'a, Msg> {
    let p = c.palette;
    let mut line = row![space().width(TICK_COLUMN), space().width(ICON)].spacing(GAP);
    for (word, width) in heads(c, w) {
        let word = mono_label(measure::fit(&word, width, 11.0, true), 11.0, p.text_muted);
        line = line.push(container(word).width(width));
    }
    let line = container(line).padding(Padding {
        top: density::pad(8.0),
        right: PAD_RIGHT,
        bottom: density::pad(8.0),
        left: PAD_LEFT,
    });
    line.width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.surface_subtle)),
            border: Border { radius: iced::border::top(11.0), ..Border::default() },
            ..container::Style::default()
        })
        .into()
}

fn table<'a>(s: &'a Startup, c: &Ctx<'a>, groups: Vec<Group>, w: Widths) -> Element<'a, Msg> {
    let p = c.palette;
    let mut out = column![header(c, w)];
    let last = groups.len() - 1;
    for (g, group) in groups.iter().enumerate() {
        let note = group.shared_note(s.list());
        out = out.push(hairline(p.border_subtle)).push(group_head(group, note, c)).push(hairline(p.border_subtle));
        let end = group.items.len() - 1;
        for (i, &item) in group.items.iter().enumerate() {
            if i > 0 {
                out = out.push(hairline(p.border_subtle));
            }
            // The last row's corners are the table's own.
            let radius = if g == last && i == end { iced::border::bottom(11.0) } else { iced::border::radius(0.0) };
            out = out.push(entry(s, &s.list()[item], note.is_some(), c, w, radius));
        }
    }
    panel(out, p).padding(1).into()
}

pub fn group_label(group: &Group, c: &Ctx) -> String {
    let id = format!("startup.groups.{}", group.key);
    if c.catalog.has_id(&prune_core::i18n::fluent_id(&id)) { c.t(&id) } else { group.place().to_owned() }
}

pub fn group_enabled(group: &Group, c: &Ctx) -> String {
    let args = [("enabledCount", count(group.enabled)), ("total", count(group.items.len()))];
    c.ta("startup.groupEnabledOf", &args)
}

fn group_head<'a>(group: &Group, note: Option<&'static str>, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let words = row![
        mono_label(group_label(group, c), 11.0, p.text_secondary),
        mono_label(group_enabled(group, c), 11.0, p.text_muted),
    ]
    .spacing(8);
    let mut lines = column![if group.machine {
        ends(words, plain(c.t("startup.groupAdminNote"), 11.0).color(p.text_muted), 8.0, 2.0)
    } else {
        words.into()
    }];
    if let Some(note) = note {
        lines = lines.push(label(note, 11.0, p.text_muted));
    }
    container(lines.spacing(2))
        .padding([6.0, 20.0])
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.surface_subtle)),
            ..container::Style::default()
        })
        .into()
}

fn entry<'a>(
    s: &'a Startup,
    item: &'a Item,
    note_said: bool,
    c: &Ctx<'a>,
    w: Widths,
    radius: iced::border::Radius,
) -> Element<'a, Msg> {
    let p = c.palette;
    let error = s.errors.get(&item.id);
    let mut line = row![
        container(tick(s, item, p)).width(TICK_COLUMN),
        tile(&item.name, item.publisher.as_deref().unwrap_or_default(), s.icons.get(&item.id)),
        names(s, item, error, note_said, c, w.name),
    ]
    .spacing(GAP)
    .align_y(Alignment::Center);
    let plain_cell = |words: Option<&str>, width: f32| {
        let words = measure::fit(words.unwrap_or(NOTHING), width, 11.5, false);
        container(plain(words, 11.5).color(p.text_secondary)).width(width)
    };
    for column in w.order.into_iter().flatten() {
        line = match column {
            "command" => line.push(launch_path(item, p, w.command)),
            "description" => line.push(plain_cell(item.description.as_deref(), w.description.unwrap_or_default())),
            "publisher" => line.push(plain_cell(item.publisher.as_deref(), w.publisher)),
            _ => line.push(container(status(item, c)).width(STATUS)),
        };
    }
    line = line.push(parts::icon_button(DOTS, 14.0, ACTIONS, Some(Msg::Menu(item.id.clone())), p));
    let mut lines = column![line];
    if s.paths.contains(&item.id) {
        let path = text(item.command.as_str())
            .size(11.5)
            .line_height(LINE)
            .font(mono(font::Weight::Normal))
            .shaping(text::Shaping::Advanced)
            .wrapping(text::Wrapping::Glyph)
            .color(p.text_secondary)
            .width(Length::Fill);
        let copy = ghost(c.t("startup.copyPath"), 11.0, true, Some(Msg::Copy(item.id.clone())), p);
        let whole = row![path, copy].spacing(GAP).align_y(Alignment::Start);
        lines = lines.push(container(whole).padding(Padding { top: 8.0, right: 0.0, bottom: 2.0, left: 5.0 }));
    }
    let lines = container(lines)
        .padding(Padding { top: 8.0, right: PAD_RIGHT, bottom: 8.0, left: PAD_LEFT })
        .width(Length::Fill);
    let (rest, hover) =
        if error.is_some() { (p.danger_soft, p.danger_soft) } else { (Color::TRANSPARENT, p.surface_subtle) };
    mouse_area(lit(lines, rest, hover, radius)).on_right_press(Msg::Menu(item.id.clone())).into()
}

/// Green where it is on. One that cannot be switched here is a mark, no button.
fn tick<'a>(s: &Startup, item: &Item, p: &'static Palette) -> Element<'a, Msg> {
    let seen = if s.pending.contains_key(&item.id) { 0.5 } else { 1.0 };
    let (fill, edge) = if item.enabled { (p.success, p.success) } else { (Color::TRANSPARENT, p.control_border) };
    let mark: Element<'a, Msg> =
        if item.enabled { icon(TICK, 8.0, p.bg_base.scale_alpha(seen)) } else { space().into() };
    let square = container(mark).center_x(13).center_y(13).style(move |_| container::Style {
        background: Some(Background::Color(fill.scale_alpha(seen))),
        border: Border { color: edge.scale_alpha(seen), width: 1.0, radius: 3.0.into() },
        ..container::Style::default()
    });
    let target = container(square).center_x(24).center_y(24);
    if item.note.is_some() {
        return target.into();
    }
    button(target)
        .padding(0)
        .on_press(Msg::Toggle(item.id.clone()))
        .style(move |_, status| button::Style {
            background: matches!(status, button::Status::Hovered | button::Status::Pressed)
                .then_some(Background::Color(p.surface_hover)),
            border: Border { radius: 6.0.into(), ..Border::default() },
            ..button::Style::default()
        })
        .into()
}

fn names<'a>(
    s: &'a Startup,
    item: &'a Item,
    error: Option<&'a String>,
    note_said: bool,
    c: &Ctx<'a>,
    width: f32,
) -> Element<'a, Msg> {
    let p = c.palette;
    let ink = if item.enabled { p.text_primary } else { p.text_secondary };
    let mut lines = column![plain(measure::fit(&item.name, width, 12.5, false), 12.5).color(ink)].spacing(2);
    lines = lines.push(mark_words(item, c.catalog).map(|w| recommended_mark(w, p)));
    if let Some(why) = careful(item) {
        lines = lines.push(label(reason(c.catalog, why), 11.0, p.warning));
    }
    if let Some(note) = item.note.filter(|_| !note_said) {
        lines = lines.push(label(note, 11.0, p.text_muted));
    }
    if let Some(error) = error {
        lines = lines.push(label(error.as_str(), 11.0, p.danger_ink));
    }
    if prune_core::startup::model::removal(item).is_some() {
        let going = s.removing.contains(&item.id);
        let word = c.t(if going { "startup.remove.removing" } else { "startup.remove.button" });
        let press = (!going).then(|| Msg::Remove(item.id.clone()));
        lines = lines.push(
            button(plain(word, 11.0).font(geist(font::Weight::Medium)))
                .padding([2.0, 0.0])
                .on_press_maybe(press)
                .style(move |_, status| button::Style {
                    text_color: match status {
                        _ if going => with_alpha(p.danger_ink, 0.5),
                        button::Status::Hovered | button::Status::Pressed => p.text_primary,
                        _ => p.danger_ink,
                    },
                    ..button::Style::default()
                }),
        );
    }
    lines.width(width).into()
}

/// Cut to its column; a press shows the whole of it under the row.
fn launch_path<'a>(item: &'a Item, p: &'static Palette, width: f32) -> Element<'a, Msg> {
    button(mono_plain(measure::fit(&item.command, width, 11.0, true), 11.0))
        .padding([4.0, 0.0])
        .width(width)
        .on_press(Msg::Path(item.id.clone()))
        .style(move |_, status| {
            let hot = matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style { text_color: if hot { p.text_secondary } else { p.text_muted }, ..button::Style::default() }
        })
        .into()
}

pub fn status_key(item: &Item) -> &'static str {
    match item {
        i if i.broken() => "startup.status.invalid",
        i if !i.enabled => "startup.status.off",
        i if i.running => "startup.status.running",
        i if i.exists.is_none() => "startup.status.notChecked",
        _ => "startup.status.notRunning",
    }
}

fn status<'a>(item: &Item, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let key = status_key(item);
    let word = measure::fit(&c.t(key), STATUS - 10.0, 11.0, true);
    match key {
        "startup.status.invalid" => badge(&word, BadgeKind::Danger, p),
        "startup.status.running" => badge(&word, BadgeKind::Success, p),
        "startup.status.notChecked" => badge(&word, BadgeKind::Muted, p),
        "startup.status.off" => mono_label(word, 11.0, p.text_secondary).into(),
        _ => mono_label(word, 11.0, p.text_muted).into(),
    }
}

/* --------------------------------------------------------- while it is read */

fn skeleton<'a>(c: &Ctx<'a>, w: Widths) -> Element<'a, Msg> {
    let p = c.palette;
    let mut out = column![header(c, w)];
    for i in 0..7usize {
        let mut line = row![space().width(TICK_COLUMN), space().width(ICON)].spacing(GAP).align_y(Alignment::Center);
        for (n, (_, width)) in heads(c, w).into_iter().enumerate() {
            let share = (45 + (i * 7 + n * 11) % 45) as f32 / 100.0;
            let bar = breath::bar(width * share, 9.0, p.surface_subtle, p.surface_strong, breath::row_delay(i));
            line = line.push(container(bar).width(width));
        }
        out = out.push(hairline(p.border_subtle)).push(container(line).padding(Padding {
            top: 14.0,
            right: PAD_RIGHT,
            bottom: 14.0,
            left: PAD_LEFT,
        }));
    }
    let words = mono_label(c.t("startup.loading"), 11.5, p.text_muted);
    let out = out.push(hairline(p.border_subtle)).push(container(words).padding([10.0, 20.0]));
    panel(out, p).padding(1).into()
}
