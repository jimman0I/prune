//! The Disk Map put together (3.x `DiskMap.jsx`): what the scan is of and how it
//! went, then the folder on the page as a table, a map and its file types.
use iced::widget::{button, column, container, responsive, row, space, stack, text, text_input};
use iced::{Alignment, Background, Border, Element, Length, Padding, font};
use prune_core::disk::paths::breadcrumbs;
use prune_core::i18n::FluentValue;
use prune_core::i18n::grouped_count;

use super::state::{DiskMap, Msg, View};
use super::table::{Ctx, Shape, files, folder_table, legend, panel, types};
use super::{map, scan};
use crate::applications::view::{PAGE_PAD_X, page_padding};
use crate::applications::widgets::{SEARCH, ghost, icon, mono_label, mono_plain, plain, with_alpha};
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts;
use crate::rail::COLLAPSED_WIDTH;
use crate::reading::reading;
use crate::screen::geist;
use crate::uninstall::view::{label, primary};

pub const SEARCH_ID: &str = "disk-map-search";
pub const PAGE_ID: &str = "disk-map-page";
/// Of the whole window: from here the file types stand beside the table.
const WIDE: f32 = 1400.0;
const TYPES: f32 = 360.0;
const GAP: f32 = 16.0;

pub fn view<'a>(s: &'a DiskMap, c: Ctx<'a>, shape: Shape) -> Element<'a, Msg> {
    responsive(move |size| {
        let width = size.width - 2.0 * PAGE_PAD_X;
        let page = container(body(s, c, width, size.width + COLLAPSED_WIDTH >= WIDE, shape))
            .padding(page_padding())
            .width(Length::Fill);
        let scrolled = parts::scroll(page, c.palette).id(PAGE_ID).height(Length::Fill);
        if s.ticks.is_empty() {
            return scrolled.into();
        }
        column![scrolled, ticked_bar(s, c)].into()
    })
    .into()
}

/// What the bar says: how many are ticked and how big they are together.
pub fn ticked_words(s: &DiskMap, c: &Ctx) -> String {
    let args = [("count", grouped_count(s.ticks.len() as u64)), ("size", FluentValue::from(c.size(s.ticks.bytes())))];
    c.ta("diskMap.ticks.bar", &args)
}

/// Always in sight while something is ticked, whatever folder is on the page.
fn ticked_bar<'a>(s: &'a DiskMap, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let words = label(ticked_words(s, &c), 13.0, p.text_primary).font(geist(font::Weight::Medium));
    let clear = ghost(c.t("diskMap.ticks.clear"), 12.5, true, Some(Msg::ClearTicks), p);
    let review = primary(c.t("diskMap.ticks.review"), Some(Msg::ReviewTicks), p);
    let line = row![words, space().width(Length::Fill), clear, review].spacing(12).align_y(Alignment::Center);
    let bar = container(line).padding([10.0, PAGE_PAD_X]).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.bg_panel)),
        ..container::Style::default()
    });
    column![parts::hairline(p.border_subtle), bar].into()
}

fn body<'a>(s: &'a DiskMap, c: Ctx<'a>, width: f32, wide: bool, shape: Shape) -> Element<'a, Msg> {
    let p = c.palette;
    let mut out = column![scan::under(header(s, c), 24.0)];
    if let Some(old) = s.old() {
        let banner = if s.is_last_scan() { scan::last_scan(s, old, c) } else { scan::viewing(old, c) };
        out = out.push(scan::under(banner, 20.0));
    }
    if let Some(note) = &s.note {
        out = out.push(scan::under(label(note.clone(), 12.5, p.text_secondary), 16.0));
    }
    if let Some(drives) = scan::drives(s, c) {
        out = out.push(scan::under(drives, 20.0));
    }
    if !s.path.is_empty() {
        out = out.push(scan::under(crumbs(s, c), 20.0));
    }
    if let Some(walk) = s.walking() {
        out = out.push(scan::under(scan::walk(s, walk, c, width), 20.0));
    }
    if s.choosing() {
        return out.push(scan::chooser(s, c, width)).into();
    }
    if let Some(run) = &s.scanning
        && s.walking().is_none()
    {
        out = out.push(scan::under(scan::fast(s, run, c, width), 20.0));
    }
    if let Some(words) = scan::failure_words(s, &c) {
        out = out.push(scan::under(scan::failed(words, c), 20.0));
    }
    let done = s.finished_walk();
    if let Some(picture) = done {
        out = out.push(scan::under(scan::finished(s, picture, c), 20.0));
    }
    let Some(shown) = s.shown() else { return out.into() };
    if let Some(picture) = shown.picture.filter(|p| p.tree.truncated && done.is_none()) {
        out = out.push(scan::under(scan::truncated(s, picture, c), 20.0));
    }
    if let Some(growth) = s.grown() {
        out = out.push(scan::under(scan::growth(s, growth, c, width), 16.0));
    } else if s.comparing() {
        out = out.push(scan::under(scan::comparing(c), 16.0));
    }
    if shown.picture.is_none() {
        out = out.push(scan::under(label(c.t("diskMapV3.crawl.partialNote"), 12.5, p.text_secondary), 12.0));
    }
    out = out.push(scan::under(toolbar(s, c), 12.0));
    if s.view == View::Files {
        return out.push(files(s, c, width)).into();
    }
    let has_types = !c.folded && (!s.figures.breakdown.rows.is_empty() || s.counting);
    let cells = map::cells(s, c.catalog);
    let drawn = |id: &str| match id {
        "types" => has_types,
        "map" => !cells.is_empty(),
        _ => true,
    };
    let panels: Vec<&str> = shape.panels.into_iter().flatten().filter(|id| drawn(id)).collect();
    let mut cells = Some(cells);
    let mut at = 0;
    while let Some(&id) = panels.get(at) {
        // The list and the types stand side by side where one follows the other.
        let beside = wide && matches!((id, panels.get(at + 1)), ("table", Some(&"types")) | ("types", Some(&"table")));
        let one = if beside {
            let list = || -> Element<'a, Msg> {
                container(folder_table(s, c, width - TYPES - GAP, shape)).width(width - TYPES - GAP).into()
            };
            let kinds = || -> Element<'a, Msg> { container(types(s, c, TYPES)).width(TYPES).into() };
            let pair = if id == "table" { [list(), kinds()] } else { [kinds(), list()] };
            at += 1;
            iced::widget::Row::with_children(pair).spacing(GAP).into()
        } else {
            match id {
                "table" => folder_table(s, c, width, shape),
                "types" => types(s, c, width),
                _ => {
                    let cells = cells.take().unwrap_or_default();
                    let picture = map::map(cells, s.path.clone(), shape.map_height, p);
                    panel(column![picture, legend(s, &c, width - 34.0)], p).padding(16).into()
                }
            }
        };
        at += 1;
        out = out.push(scan::under(one, GAP));
    }
    out.into()
}

/* ------------------------------------------------------------ the header */

/// The line under the title: what the scan read, or what the page is for.
pub fn about(s: &DiskMap, c: &Ctx) -> Vec<String> {
    let Some(stats) = s.stats() else { return vec![c.t("diskMap.subtitle")] };
    let mut words = c.ta("diskMap.fastIndexSummary", &[("count", grouped_count(stats.records_read))]);
    words.push(' ');
    words.push_str(&c.t("diskMap.browsingInstant"));
    let mut out = vec![words];
    out.extend(scan::totals(s, c).into_iter().flatten());
    out
}

/// The scan button by the title: its word, and whether it can be pressed.
pub fn rescan(s: &DiskMap, c: &Ctx) -> Option<(String, bool)> {
    if s.walking().is_some() || s.choosing() || s.is_last_scan() || s.looking() {
        return None;
    }
    if s.scanning.is_some() {
        return Some((c.t("diskMap.scanningDrive"), false));
    }
    let done = s.letter().is_some_and(|l| s.has_fast(l));
    let word = c.t(if done { "diskMap.rescanButton" } else { "diskMap.fastScanButton" });
    Some((word, s.drive().is_some_and(|d| d.ntfs)))
}

fn header<'a>(s: &'a DiskMap, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let title = text(c.t("diskMap.title"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let mut tools = row![ghost(c.t("diskMapV3.saved.title"), 12.5, true, Some(Msg::OpenSaved), p)].spacing(8);
    if let Some((word, can)) = rescan(s, &c) {
        tools = tools.push(ghost(word, 12.5, true, can.then_some(Msg::Fast), p));
    }
    let mut out = column![ends(title, tools, 16.0, 8.0), space().height(8)];
    let mut lines = about(s, &c).into_iter();
    if let Some(first) = lines.next() {
        out = out.push(reading(label(first, 13.0, p.text_secondary), 780.0));
    }
    if s.stats().is_some_and(|stats| !stats.complete) {
        out = out.push(label(c.t("diskMap.indexIncomplete"), 13.0, p.warning));
    }
    if let Some(line) = lines.next() {
        let line = mono_label(line, 11.5, p.text_muted).wrapping(text::Wrapping::Word);
        out = out.push(space().height(6)).push(line);
    }
    for line in lines {
        let line = reading(label(line, 12.0, p.text_muted), 780.0);
        out = out.push(space().height(6)).push(line);
    }
    out.into()
}

fn crumbs<'a>(s: &'a DiskMap, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let crumbs = breadcrumbs(&s.path);
    let last = crumbs.len().saturating_sub(1);
    let mut line = row![].align_y(Alignment::Center);
    for (i, crumb) in crumbs.into_iter().enumerate() {
        if i > 0 {
            line = line.push(mono_label("/", 12.5, p.text_muted));
        }
        let here = i == last;
        let press = button(mono_plain(crumb.label, 12.5)).padding([4.0, 6.0]).on_press(Msg::Go(crumb.path)).style(
            move |_, status| {
                let hot = matches!(status, button::Status::Hovered | button::Status::Pressed);
                button::Style {
                    text_color: if here || hot { p.text_primary } else { p.text_muted },
                    background: hot.then_some(Background::Color(p.surface_hover)),
                    border: Border { radius: 6.0.into(), ..Border::default() },
                    ..button::Style::default()
                }
            },
        );
        line = line.push(press);
    }
    line.wrap().into()
}

/* ----------------------------------------------------------- the toolbar */

fn toolbar<'a>(s: &'a DiskMap, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let tab = |view: View, key: &str| {
        let on = s.view == view;
        button(plain(c.t(key), 12.5).font(geist(font::Weight::Medium)))
            .padding([6.0, 14.0])
            .on_press(Msg::Show(view))
            .style(move |_, status| {
                let hot = matches!(status, button::Status::Hovered | button::Status::Pressed);
                button::Style {
                    background: on.then_some(Background::Color(p.accent_primary)),
                    text_color: match (on, hot) {
                        (true, _) => p.accent_ink,
                        (_, true) => p.text_primary,
                        _ => p.text_secondary,
                    },
                    border: Border { radius: 8.0.into(), ..Border::default() },
                    ..button::Style::default()
                }
            })
    };
    let tabs = container(row![tab(View::Tree, "diskMap.view.tree"), tab(View::Files, "diskMap.view.files")].spacing(2))
        .padding(3)
        .style(move |_| container::Style {
            border: Border { color: p.border_subtle, width: 1.0, radius: 11.0.into() },
            ..container::Style::default()
        });
    let mut tools = row![search(s, &c), ghost(c.t("diskMapV3.export.csv"), 12.0, false, Some(Msg::ExportCsv), p)]
        .spacing(8)
        .align_y(Alignment::Center);
    if s.view == View::Tree {
        tools = tools.push(ghost(c.t("diskMapV3.export.png"), 12.0, false, Some(Msg::ExportPng), p));
    }
    let line = ends(tabs, tools.wrap().vertical_spacing(8), 16.0, 10.0);
    if !s.invalid {
        return line;
    }
    let wrong = container(label(c.t("diskMapV3.search.invalid"), 11.5, p.danger_ink)).align_right(Length::Fill);
    column![line, wrong].spacing(6).into()
}

fn search<'a>(s: &'a DiskMap, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let invalid = s.invalid;
    let input = text_input(&c.t("diskMapV3.search.placeholder"), &s.search)
        .on_input(Msg::Search)
        .id(SEARCH_ID)
        .padding(Padding { top: 8.0, right: 30.0, bottom: 8.0, left: 32.0 })
        .size(12.5)
        .font(geist(font::Weight::Normal))
        .style(move |_, status| {
            let focused = matches!(status, text_input::Status::Focused { .. });
            text_input::Style {
                background: Background::Color(p.surface_hover),
                border: Border {
                    color: match (invalid, focused) {
                        (true, _) => p.danger,
                        (_, true) => with_alpha(p.accent_primary, 0.5),
                        _ => p.border_subtle,
                    },
                    width: 1.0,
                    radius: 10.0.into(),
                },
                icon: p.text_muted,
                placeholder: p.text_muted,
                value: p.text_primary,
                selection: p.accent_primary_soft,
            }
        });
    let glass = container(icon(SEARCH, 14.0, p.text_muted)).padding([0.0, 11.0]).center_y(Length::Fill);
    let mut all = stack![input, glass];
    if !s.search.is_empty() {
        let clear = parts::cross(Some(Msg::Search(String::new())), p);
        all = all.push(container(clear).padding([0.0, 4.0]).align_right(Length::Fill).center_y(Length::Fill));
    }
    container(all).width(260).into()
}
