//! The lists of the Disk Map: what a folder holds (3.x `FolderTable.jsx`), its
//! largest files (`LargestFilesView.jsx`) and what kinds of files take the space
//! (`ExtensionPanel`).
use crate::density;
use iced::widget::{Space, button, column, container, image, mouse_area, row, scrollable, space, stack, svg};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding};
use prune_core::disk::Mark;
use prune_core::disk::fold::extension_of;
use prune_core::disk::view::{Column, FileRow, Row, Sort, What, measures_allocation};
use prune_core::i18n::{Catalog, FluentValue, grouped_count};
use prune_core::programs::view::format_bytes;
use prune_core::settings::{Settings, SizeUnits};

use super::map::{self, color};
use super::state::{DiskMap, Msg, TYPE_ROWS, View};
use super::ticks::Tick;
use super::words::{day, figure, row_name};
use crate::applications::view::scrollbar_style;
use crate::applications::widgets::{
    ARROW_DOWN, ARROW_UP, IconHandle, TICK, checkbox, icon, mono_label, mono_plain, plain, with_alpha,
};
use crate::layout::{self, Part, Sizing};
use crate::measure;
use crate::screen::Screen;
use crate::theme::Palette;
use crate::uninstall::view::label;

pub const TABLE_ID: &str = "disk-map-table";
/// One row of the folder table, its hairline included.
pub const ROW: f32 = 33.75;
/// The rows scroll from here.
pub const ROWS_HEIGHT: f32 = 520.0;
/// One row of the file list, and what stands above the first.
pub const FILE_ROW: f32 = 46.0;
pub const FILES_TOP: f32 = 48.0;
pub const FILES_ID: &str = "disk-map-files";
const HEADER: f32 = 49.0;
const PAD_X: f32 = 16.0;
const GAP: f32 = 8.0;
const NAME_MIN: f32 = 130.0;
const SCROLLBAR: f32 = 10.0;
const DOTS_SIZE: f32 = 24.0;

const DOTS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><circle cx="5" cy="12" r="2"/><circle cx="12" cy="12" r="2"/><circle cx="19" cy="12" r="2"/></svg>"##;
const FOLDER_ICON: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="1.8" stroke-linejoin="round"><path d="M14 3H7a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h10a2 2 0 0 0 2-2V8z"/><path d="M14 3v5h5"/></svg>"##;

/// What the page reads besides the screen's own state.
#[derive(Clone, Copy)]
pub struct Ctx<'a> {
    pub catalog: &'a Catalog,
    pub palette: &'static Palette,
    pub units: SizeUnits,
    /// Prune runs as administrator, so a fast scan needs no prompt.
    pub elevated: bool,
    /// Simple, before "More options": the advanced controls are put away.
    pub folded: bool,
}

impl Ctx<'_> {
    pub fn t(&self, key: &str) -> String {
        self.catalog.t(key, &[])
    }
    pub fn ta(&self, key: &str, args: &[(&str, FluentValue)]) -> String {
        self.catalog.t(key, args)
    }
    pub fn a(&self, key: &str, a: impl Into<String>) -> String {
        self.catalog.t(key, &[("a", FluentValue::from(a.into()))])
    }
    pub fn size(&self, bytes: u64) -> String {
        format_bytes(Some(bytes), self.units)
    }
}

/// A card.
pub fn panel<'a>(content: impl Into<Element<'a, Msg>>, p: &'static Palette) -> container::Container<'a, Msg> {
    container(content).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.glass_bg)),
        border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    })
}

/// How Edit layout has the Disk Map.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// The panels that show, in order: "table", "types", "map".
    pub panels: [Option<&'static str>; 3],
    /// The columns that show, in order.
    pub columns: [Option<Column>; 7],
    pub table_height: f32,
    pub map_height: f32,
}

impl Shape {
    pub fn of(settings: &Settings) -> Shape {
        let placed = layout::arranged(settings, Screen::DiskMap, Part::Cards);
        let size = |id: &str| placed.iter().find(|p| p.piece.id == id).map_or_else(Sizing::default, |p| p.size);
        let mut panels = placed.iter().filter(|p| !p.hidden).map(|p| p.piece.id);
        let mut columns = layout::shown(settings, Screen::DiskMap, Part::Columns).into_iter().filter_map(column_named);
        Shape {
            panels: std::array::from_fn(|_| panels.next()),
            columns: std::array::from_fn(|_| columns.next()),
            table_height: table_height(size("table")),
            map_height: match size("map") {
                Sizing::Small => 280.0,
                Sizing::Medium => map::HEIGHT,
                Sizing::Large => 640.0,
            },
        }
    }
}

/// The most the list's rows take.
pub fn table_height(size: Sizing) -> f32 {
    match size {
        Sizing::Small => 312.0,
        Sizing::Medium => ROWS_HEIGHT,
        Sizing::Large => 832.0,
    }
}

fn column_named(id: &str) -> Option<Column> {
    Some(match id {
        "percent" => Column::Percent,
        "size" => Column::Size,
        "allocated" => Column::Allocated,
        "items" => Column::Items,
        "files" => Column::Files,
        "folders" => Column::Folders,
        "modified" => Column::Modified,
        _ => return None,
    })
}

/// The figure columns that fit beside the name, each with its width: the first to
/// go are the ones another column nearly says.
pub fn columns(width: f32, allocated: bool, folded: bool) -> Vec<(Column, f32)> {
    let every = [
        Column::Percent,
        Column::Size,
        Column::Allocated,
        Column::Items,
        Column::Files,
        Column::Folders,
        Column::Modified,
    ];
    arranged_columns(width, allocated, folded, &every.map(Some))
}

/// The same with the columns Edit layout has showing, in its order.
pub fn arranged_columns(width: f32, allocated: bool, folded: bool, shown: &[Option<Column>]) -> Vec<(Column, f32)> {
    let wide = |column: Column| match column {
        Column::Percent => 46.0,
        Column::Size => 76.0,
        Column::Allocated => 78.0,
        Column::Items => 58.0,
        Column::Files | Column::Folders => 60.0,
        Column::Name | Column::Modified => 78.0,
    };
    let mut all: Vec<(Column, f32)> = shown.iter().flatten().map(|c| (*c, wide(*c))).collect();
    all.retain(|(c, _)| allocated || *c != Column::Allocated);
    all.retain(|(c, _)| !folded || matches!(c, Column::Percent | Column::Size));
    for spare in [Column::Items, Column::Folders, Column::Files, Column::Allocated, Column::Modified] {
        if name_width(width, &all) >= NAME_MIN {
            break;
        }
        all.retain(|(c, _)| *c != spare);
    }
    all
}

fn name_width(width: f32, columns: &[(Column, f32)]) -> f32 {
    let figures: f32 = columns.iter().map(|(_, w)| w + GAP).sum();
    width - 2.0 - 2.0 * PAD_X - figures - DOTS_SIZE - GAP
}

pub fn heading(column: Column, c: &Ctx) -> String {
    c.t(match column {
        Column::Percent => return "%".into(),
        Column::Name => "diskMap.folderTable.columns.folder",
        Column::Size => "diskMap.folderTable.columns.size",
        Column::Allocated => "diskMapV3.columns.allocated",
        Column::Items => "diskMap.folderTable.columns.items",
        Column::Files => "diskMap.folderTable.columns.files",
        Column::Folders => "diskMap.folderTable.columns.folders",
        Column::Modified => "diskMap.folderTable.columns.modified",
    })
}

pub fn value(row: &Row, column: Column, c: &Ctx) -> String {
    let scanned = row.mark != Mark::Unscanned && row.what != What::NotScanned;
    let bytes = |b: Option<u64>| b.filter(|_| scanned).map_or_else(|| figure(None), |b| c.size(b));
    match column {
        Column::Name => row_name(row, c.catalog),
        Column::Percent if scanned => format!("{:.1}%", row.percent),
        Column::Percent => figure(None),
        Column::Size => bytes(Some(row.size)),
        Column::Allocated => bytes(row.allocated),
        Column::Items => figure(row.items()),
        Column::Files => figure(row.counts.map(|c| c.files)),
        Column::Folders => figure(row.counts.map(|c| c.folders)),
        Column::Modified => day(row.modified),
    }
}

fn arrow<'a>(sort: Sort, p: &'static Palette) -> Element<'a, Msg> {
    icon(if sort.ascending { ARROW_UP } else { ARROW_DOWN }, 9.0, p.text_muted)
}

fn note<'a>(words: String, p: &'static Palette) -> Element<'a, Msg> {
    panel(label(words, 13.0, p.text_muted), p).padding(24).into()
}

/// What stands in the table's place when it has no rows.
pub fn empty_words(s: &DiskMap, c: &Ctx, key: &str) -> String {
    if s.filter.is_active() { c.a("diskMapV3.search.noMatches", s.search.trim()) } else { c.t(key) }
}

pub fn folder_table<'a>(s: &'a DiskMap, c: Ctx<'a>, width: f32, shape: Shape) -> Element<'a, Msg> {
    let p = c.palette;
    let rows = s.table();
    if rows.is_empty() {
        return note(empty_words(s, &c, "diskMap.folderTable.empty"), p);
    }
    let allocated = s.shown().is_some_and(|shown| measures_allocation(shown.node));
    let columns = arranged_columns(width - BOX_ROOM, allocated, c.folded, &shape.columns);
    let name = name_width(width - BOX_ROOM, &columns);

    let head = |column: Column, width: f32| -> Element<'a, Msg> {
        let mut words = row![mono_plain(heading(column, &c), 11.0)].spacing(4).align_y(Alignment::Center);
        if s.sort.column == column {
            words = words.push(arrow(s.sort, p));
        }
        let words = button(container(words).center_y(32))
            .padding(0)
            .on_press(Msg::SortBy(column))
            .style(move |_, status| heading_style(status, p));
        let side = if column == Column::Name { Alignment::Start } else { Alignment::End };
        container(words).width(width).align_x(side).into()
    };
    let mut header = row![space().width(24), head(Column::Name, name)].spacing(GAP).align_y(Alignment::Center);
    for (column, width) in &columns {
        header = header.push(head(*column, *width));
    }
    let header = container(header).padding([8.0, PAD_X]).height(HEADER - 1.0).width(Length::Fill).style(move |_| {
        container::Style {
            background: Some(Background::Color(p.surface_subtle)),
            border: Border { radius: iced::border::top(11.0), ..Border::default() },
            ..container::Style::default()
        }
    });

    // Only the rows in sight are built: a folder can hold tens of thousands.
    let total = rows.len() as f32 * density::row(ROW);
    let height = total.min(shape.table_height);
    let scroll = s.scrolled.min(total - height).max(0.0);
    let first = (scroll / density::row(ROW)) as usize;
    let last = (((scroll + height) / density::row(ROW)).ceil() as usize + 1).min(rows.len());
    let mut list = column![space().height(first as f32 * density::row(ROW))];
    for (i, r) in rows.iter().enumerate().take(last).skip(first) {
        let line = if i > 0 { p.border_subtle } else { Color::TRANSPARENT };
        list = list.push(crate::deep_clean::parts::hairline(line)).push(folder_row(s, &c, r, &columns, name));
    }
    let list = list.push(space().height((rows.len() - last) as f32 * density::row(ROW)));
    let bar = if total > height {
        scrollable::Scrollbar::new().width(SCROLLBAR).scroller_width(6.0)
    } else {
        scrollable::Scrollbar::hidden()
    };
    let body = scrollable(list)
        .id(TABLE_ID)
        .direction(scrollable::Direction::Vertical(bar))
        .on_scroll(|v| Msg::Scrolled(v.absolute_offset().y))
        .height(height)
        .width(Length::Fill)
        .style(move |theme, status| scrollbar_style(theme, status, p));
    panel(column![header, crate::deep_clean::parts::hairline(p.border_subtle), body], p).padding(1).into()
}

/// The room a row's box takes, and the gap after it.
pub const BOX_ROOM: f32 = 24.0 + GAP;

/// A row's box: nothing where the thing cannot be ticked, and a dimmed tick
/// inside a ticked folder.
pub fn tick_box<'a>(s: &DiskMap, path: Option<&str>, p: &'static Palette) -> Element<'a, Msg> {
    let state = path.and_then(|path| s.box_of(path).map(|state| (path.to_owned(), state)));
    match state {
        Some((path, Tick::Inside)) => {
            let held =
                container(icon(TICK, 9.0, p.text_muted)).center_x(15).center_y(15).style(move |_| container::Style {
                    background: Some(Background::Color(p.surface_strong)),
                    border: Border { color: p.border_subtle, width: 1.0, radius: 4.0.into() },
                    ..container::Style::default()
                });
            let _ = path;
            container(held).center_x(24).center_y(20).into()
        }
        Some((path, state)) => checkbox(state == Tick::Yes, true, Msg::Tick(path), p),
        None => space().width(24).into(),
    }
}

fn heading_style(status: button::Status, p: &'static Palette) -> button::Style {
    let hot = matches!(status, button::Status::Hovered | button::Status::Pressed);
    button::Style { text_color: if hot { p.text_primary } else { p.text_muted }, ..button::Style::default() }
}

fn folder_row<'a>(
    s: &'a DiskMap,
    c: &Ctx<'a>,
    r: &Row,
    columns: &[(Column, f32)],
    name_width: f32,
) -> Element<'a, Msg> {
    let p = c.palette;
    let path = s.path_of(r).filter(|_| r.mark != Mark::Unscanned);
    let selected = path.is_some() && path == s.selected;
    let unscanned = r.mark == Mark::Unscanned && r.what != What::NotScanned;
    let mut name = row![].spacing(8).align_y(Alignment::Center);
    let mut room = name_width;
    let tag = unscanned.then(|| c.t("diskMap.folderTable.notScanned"));
    if let Some(tag) = &tag {
        room -= measure::width(tag, 11.0, true) + 8.0;
    }
    name = name.push(plain(measure::fit(&row_name(r, c.catalog), room, 12.5, false), 12.5).color(p.text_primary));
    if let Some(tag) = tag {
        name = name.push(mono_label(tag, 11.0, p.text_muted));
    }
    let ticked = tick_box(s, path.as_deref(), p);
    let mut line = row![ticked, container(name).width(name_width).clip(true)].spacing(GAP).align_y(Alignment::Center);
    for (column, width) in columns {
        let (size, ink) = match column {
            Column::Size => (12.0, p.text_primary),
            Column::Allocated => (12.0, p.text_secondary),
            Column::Percent | Column::Modified => (11.5, p.text_muted),
            _ => (11.5, p.text_secondary),
        };
        line = line.push(container(mono_label(value(r, *column, c), size, ink)).width(*width).align_x(Alignment::End));
    }
    line = line.push(match &path {
        Some(path) => dots(path.clone(), p),
        None => space().width(DOTS_SIZE).into(),
    });
    let line = container(line).padding([0.0, PAD_X]).height(density::row(ROW) - 1.0).align_y(Alignment::Center);
    let opens = s.opens(r).then(|| path.clone()).flatten();
    pointed(line.into(), selected, opens, path, p)
}

/// The "…" that opens the menu for what a right-click does.
fn dots<'a>(path: String, p: &'static Palette) -> Element<'a, Msg> {
    crate::deep_clean::parts::icon_button(DOTS, 14.0, DOTS_SIZE, Some(Msg::Menu(path)), p)
}

/// A row that is selected while the pointer is on it, and perhaps opens.
fn pointed<'a>(
    line: Element<'a, Msg>,
    selected: bool,
    opens: Option<String>,
    path: Option<String>,
    p: &'static Palette,
) -> Element<'a, Msg> {
    let fill = if selected { p.surface_hover } else { Color::TRANSPARENT };
    let edge = if selected { p.accent_primary } else { Color::TRANSPARENT };
    let body = container(line)
        .width(Length::Fill)
        .style(move |_| container::Style { background: Some(Background::Color(fill)), ..container::Style::default() });
    let mark = container(Space::new())
        .width(2)
        .height(density::row(ROW) - 1.0)
        .style(move |_| container::Style { background: Some(Background::Color(edge)), ..container::Style::default() });
    let mut area = mouse_area(stack![body, mark]);
    if let Some(path) = path {
        area = area.on_enter(Msg::Select(Some(path.clone()))).on_exit(Msg::Leave(path));
    }
    if let Some(path) = opens {
        area = area.on_press(Msg::Go(path)).interaction(iced::mouse::Interaction::Pointer);
    }
    area.into()
}

fn picture<'a>(handle: Option<&IconHandle>, p: &'static Palette) -> Element<'a, Msg> {
    match handle {
        Some(IconHandle::Raster(h)) => image(h.clone()).width(16).height(16).into(),
        Some(IconHandle::Svg(h)) => svg(h.clone()).width(16).height(16).into(),
        None => icon(FOLDER_ICON, 16.0, p.text_muted),
    }
}

/// The sort columns of the file list.
pub const FILE_SORTS: [Column; 3] = [Column::Size, Column::Modified, Column::Name];

pub fn file_sort_word(column: Column, c: &Ctx) -> String {
    if column == Column::Name { c.t("diskMapV3.columns.name") } else { heading(column, c) }
}

pub fn files<'a>(s: &'a DiskMap, c: Ctx<'a>, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let files = s.files();
    if files.is_empty() {
        let key = if s.counting { "diskMapCountingV1.counting" } else { "diskMap.largestFiles.empty" };
        return note(if s.counting { c.t(key) } else { empty_words(s, &c, key) }, p);
    }
    let mut sorts =
        row![mono_label(c.t("diskMapV3.filesView.sortBy"), 11.0, p.text_muted)].spacing(4).align_y(Alignment::Center);
    sorts = sorts.push(space().width(4));
    for column in FILE_SORTS {
        let on = s.file_sort.column == column;
        let mut words = row![mono_plain(file_sort_word(column, &c), 11.0)].spacing(4).align_y(Alignment::Center);
        if on {
            words = words.push(arrow(s.file_sort, p));
        }
        sorts =
            sorts.push(button(words).padding([4.0, 8.0]).on_press(Msg::SortFiles(column)).style(move |_, status| {
                button::Style {
                    background: on.then_some(Background::Color(p.surface_hover)),
                    border: Border { radius: 6.0.into(), ..Border::default() },
                    ..heading_style(if on { button::Status::Hovered } else { status }, p)
                }
            }));
    }
    let room = width - 34.0;
    let mut list = column![container(sorts).height(FILES_TOP - 16.0)];
    for file in &files {
        list = list.push(file_row(s, &c, file, room));
    }
    panel(list, p).padding(16).id(FILES_ID).into()
}

fn file_row<'a>(s: &'a DiskMap, c: &Ctx<'a>, f: &FileRow, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let names = (width - 16.0 - 24.0 - 86.0 - 84.0 - DOTS_SIZE - 6.0 * 12.0).max(80.0);
    let kind = picture(extension_of(&f.name).and_then(|e| s.icons.get(&e)), p);
    let folder = f.path.strip_suffix(f.name.as_str()).unwrap_or(&f.path);
    let words = column![
        plain(measure::fit(&f.name, names, 12.5, false), 12.5).color(p.text_primary),
        mono_label(measure::fit(folder, names, 11.0, true), 11.0, p.text_muted),
    ];
    let line = row![
        tick_box(s, Some(&f.path), p),
        kind,
        container(mono_label(c.size(f.size), 12.0, p.text_primary)).width(86).align_x(Alignment::End),
        container(words).width(names).clip(true),
        container(mono_label(day(f.modified), 11.5, p.text_muted)).width(84).align_x(Alignment::End),
        dots(f.path.clone(), p),
    ]
    .spacing(12)
    .align_y(Alignment::Center);
    let on = s.selected.as_deref() == Some(&f.path);
    let line =
        container(line).padding([0.0, 6.0]).center_y(density::row(FILE_ROW)).width(Length::Fill).style(move |_| {
            container::Style {
                background: on.then_some(Background::Color(p.surface_hover)),
                border: Border { radius: 6.0.into(), ..Border::default() },
                ..container::Style::default()
            }
        });
    mouse_area(line).on_enter(Msg::Select(Some(f.path.clone()))).on_exit(Msg::Leave(f.path.clone())).into()
}

/// What the panel says under its rows.
pub fn types_footer(s: &DiskMap, c: &Ctx) -> String {
    let b = &s.figures.breakdown;
    let args = [("bytes", FluentValue::from(c.size(b.bytes))), ("count", grouped_count(b.files))];
    let mut words = c.ta("diskMap.extensionPanel.footer", &args);
    if b.unopened_bytes > 0 {
        let args = [("bytes", FluentValue::from(c.size(b.unopened_bytes)))];
        words.push_str(&c.ta("diskMap.extensionPanel.unopenedFolders", &args));
    }
    words
}

/// `width`: the panel's own.
pub fn types<'a>(s: &'a DiskMap, c: Ctx<'a>, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let b = &s.figures.breakdown;
    let mut title =
        row![mono_label(c.t("diskMap.extensionPanel.header"), 11.0, p.text_secondary), space().width(Length::Fill)]
            .align_y(Alignment::Center);
    if s.counting && b.rows.is_empty() {
        let waiting = plain(c.t("diskMapCountingV1.countingTypes"), 12.5).color(p.text_muted);
        return panel(column![title, waiting].spacing(10), p).padding(16).into();
    }
    if !s.counting {
        let n = [("n", grouped_count(b.rows.len() as u64))];
        title = title.push(mono_label(c.ta("diskMap.extensionPanel.typeCount", &n), 11.0, p.text_muted));
    }
    // px-4, the swatch, the icon, five figures and the gaps between them.
    let bar = (width - 34.0 - 10.0 - 16.0 - 62.0 - 62.0 - 42.0 - 52.0 - 6.0 * 8.0).max(16.0);
    let mut list = column![title, space().height(10)].spacing(0);
    for r in b.rows.iter().take(TYPE_ROWS) {
        let none = r.extension.is_empty();
        let word = if none { c.t("diskMap.extensionPanel.noType") } else { r.extension.clone() };
        let ink = color(s.colors.of(&r.extension));
        let square = move |fill: Color, radius: f32| {
            move |_: &iced::Theme| container::Style {
                background: Some(Background::Color(fill)),
                border: Border { radius: radius.into(), ..Border::default() },
                ..container::Style::default()
            }
        };
        let share = (r.percent as f32 / 100.0).clamp(0.006, 1.0);
        let filled = container(space()).width(bar * share).height(6).style(square(ink, 3.0));
        let right = |words: String, width: f32, ink: Color| {
            container(mono_label(words, 11.0, ink)).width(width).align_x(Alignment::End)
        };
        let line = row![
            container(space()).width(10).height(10).style(square(ink, 2.0)),
            picture(s.icons.get(&r.extension), p),
            container(mono_label(measure::fit(&word, 62.0, 11.5, true), 11.5, p.text_primary)).width(62),
            container(filled).width(bar).style(square(p.surface_hover, 3.0)),
            right(c.size(r.bytes), 62.0, p.text_secondary),
            right(format!("{:.1}%", r.percent), 42.0, p.text_muted),
            right(prune_core::i18n::grouped(r.files), 52.0, p.text_muted),
        ]
        .spacing(8)
        .align_y(Alignment::Center);
        list = list.push(container(line).center_y(26));
    }
    let foot = Padding { top: 8.0, ..Padding::ZERO };
    let list = list.push(container(label(types_footer(s, &c), 11.5, p.text_muted)).padding(foot));
    panel(list, p).padding(16).into()
}

/// What is selected, in words: under the map, so that no fact about a thing on it
/// needs the pointer (3.x says this in a box that follows it).
pub fn about_selected(s: &DiskMap, c: &Ctx) -> Option<(String, String)> {
    let subject = s.selected.as_deref().filter(|_| s.view == View::Tree).and_then(|path| s.subject(path))?;
    Some((format!("{} \u{b7} {}", subject.name, c.size(subject.size)), subject.path))
}

pub fn legend<'a>(s: &'a DiskMap, c: &Ctx<'a>, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let line: Element<'a, Msg> = match about_selected(s, c) {
        Some((what, path)) => {
            let what = measure::fit(&what, width * 0.5, 12.0, false);
            let room = width - measure::width(&what, 12.0, false) - 12.0;
            row![
                plain(what, 12.0).color(p.text_primary),
                mono_label(measure::fit(&path, room, 11.0, true), 11.0, p.text_muted)
            ]
            .spacing(12)
            .align_y(Alignment::Center)
            .into()
        }
        None => plain(" ", 12.0).color(with_alpha(p.text_muted, 0.0)).into(),
    };
    container(line).padding(Padding { top: 10.0, ..Padding::ZERO }).into()
}
