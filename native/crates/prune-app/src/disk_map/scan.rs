//! Choosing a drive, scanning it, and how the scan is going (3.x `DrivePicker`,
//! `DriveRootPrompt`, `DiskScanProgress`, `LastScanBanner` and `GrowthSummary`).
use iced::widget::{button, column, container, mouse_area, row, space};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, font};
use prune_core::disk::compare::{Caveat, Growth};
use prune_core::disk::memory::{Estimate, estimate};
use prune_core::disk::paths::drive_letter_of;
use prune_core::disk::saved::Source;
use prune_core::disk::view::coverage;
use prune_core::disk::walk::percent;
use prune_core::i18n::{FluentValue, grouped, grouped_count};
use prune_core::relative_time::ago;

use super::state::{DiskMap, DriveInfo, FastRun, GrowthView, Msg, Picture, Walk};
use super::table::{Ctx, panel};
use super::words::{clock, duration, moment, signed};
use crate::applications::widgets::{
    BadgeKind, TICK, badge, checkbox, chip_box, ghost, icon, mono_label, plain, with_alpha,
};
use crate::deep_clean::motion::wash;
use crate::measure;
use crate::reading::reading;
use crate::screen::{geist, mono};
use crate::theme::Palette;
use crate::uninstall::view::{label, primary, working};

const CHEVRON_RIGHT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="9 6 15 12 9 18"/></svg>"##;
const CHEVRON_DOWN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><polyline points="6 9 12 15 18 9"/></svg>"##;
const ALERT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="1.8"><circle cx="12" cy="12" r="10"/><line x1="12" y1="8" x2="12" y2="12"/><line x1="12" y1="16" x2="12.01" y2="16"/></svg>"##;

const CHIP: f32 = 200.0;
const BAR: f32 = 420.0;

fn filled(fill: Color, edge: Color, radius: f32) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style {
        background: Some(Background::Color(fill)),
        border: Border { color: edge, width: if edge.a > 0.0 { 1.0 } else { 0.0 }, radius: radius.into() },
        ..container::Style::default()
    }
}

/* ------------------------------------------------------------ the drives */

pub fn usage(d: &DriveInfo, c: &Ctx) -> String {
    let args = [("a", FluentValue::from(c.size(d.used()))), ("b", FluentValue::from(c.size(d.total)))];
    c.ta("diskMapV3.drives.usage", &args)
}

pub fn drives<'a>(s: &'a DiskMap, c: Ctx<'a>) -> Option<Element<'a, Msg>> {
    let drives = s.drives.as_ref().filter(|d| d.len() > 1)?;
    let chips = drives.iter().map(|d| chip(s, &c, d));
    Some(row(chips).spacing(8).wrap().vertical_spacing(8).into())
}

fn chip<'a>(s: &'a DiskMap, c: &Ctx<'a>, d: &'a DriveInfo) -> Element<'a, Msg> {
    let p = c.palette;
    let on = s.letter() == Some(d.letter);
    let inner = CHIP - 26.0;
    let mut top = row![mono_label(format!("{}:", d.letter), 13.0, p.text_primary).font(mono(font::Weight::Semibold))]
        .spacing(6)
        .height(21)
        .align_y(Alignment::Center);
    let mut badges: Vec<(String, BadgeKind)> = Vec::new();
    if s.has_fast(d.letter) {
        badges.push((c.t("diskMapV3.drives.scanned"), BadgeKind::Accent));
    } else if d.system {
        badges.push((c.t("diskMapV3.drives.system"), BadgeKind::Neutral));
    } else if d.removable {
        badges.push((c.t("diskMapV3.drives.removable"), BadgeKind::Neutral));
    }
    let taken: f32 = badges.iter().map(|(w, _)| measure::width(w, 11.0, true) + 16.0).sum();
    let room = (inner - 24.0 - taken).max(20.0);
    top = top.push(container(plain(measure::fit(&d.label, room, 12.0, false), 12.0).color(p.text_secondary)));
    top = top.push(space().width(Length::Fill));
    for (word, kind) in badges {
        top = top.push(badge(&word, kind, p));
    }
    let share = if d.total > 0 { (d.used() as f32 / d.total as f32).clamp(0.02, 1.0) } else { 0.02 };
    let bar = container(container(space()).width(inner * share).height(5).style(filled(
        p.accent_primary,
        Color::TRANSPARENT,
        2.5,
    )))
    .width(inner)
    .style(filled(p.surface_strong, Color::TRANSPARENT, 2.5));
    let body = column![top, bar, mono_label(usage(d, c), 11.0, p.text_muted)].spacing(6);
    button(body)
        .width(CHIP)
        .padding([8.0, 12.0])
        .on_press(Msg::Drive(d.letter))
        .style(move |_, status| {
            let hot = on || matches!(status, button::Status::Hovered | button::Status::Pressed);
            button::Style {
                background: hot.then_some(Background::Color(p.surface_hover)),
                border: Border {
                    color: if on { p.accent_primary } else { p.border_subtle },
                    width: 1.0,
                    radius: 12.0.into(),
                },
                ..button::Style::default()
            }
        })
        .into()
}

/* ----------------------------------------------------------- the chooser */

/// The other drives one administrator prompt can also read.
pub fn others(s: &DiskMap) -> Vec<&DriveInfo> {
    s.drives.iter().flatten().filter(|d| d.ntfs && Some(d.letter) != s.letter()).collect()
}

fn choice<'a>(word: String, first: bool, on_press: Option<Msg>, p: &'static Palette) -> Element<'a, Msg> {
    if first { primary(word, on_press, p) } else { ghost(word, 12.5, true, on_press, p) }
}

pub fn chooser<'a>(s: &'a DiskMap, c: Ctx<'a>, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let crawl_first = s.memory.scan_mode == Some(Source::Crawl);
    let drive = s.path.trim_end_matches('\\');
    let no_index = s.no_index();

    let title = |word: String| plain(word, 15.0).color(p.text_primary).font(geist(font::Weight::Medium));
    let mut head = row![title(c.t("diskMap.driveRootPrompt.fastTitle"))].spacing(8).align_y(Alignment::Center);
    if !no_index {
        head = head.push(badge(&c.t("diskMap.driveRootPrompt.recommended"), BadgeKind::Accent, p));
    }
    let explain = c.ta("diskMap.driveRootPrompt.fastExplain", &[("path", FluentValue::from(drive))]);
    let mut fast = column![head, label(explain, 13.0, p.text_secondary)].spacing(10);
    if no_index {
        fast = fast.push(label(c.t("diskMapV3.drives.notNtfs"), 12.0, p.text_muted));
    } else if c.elevated {
        fast = fast.push(label(c.t("diskMapV3.elevation.runningAsAdmin"), 12.0, p.text_muted));
    } else {
        for key in ["diskMap.driveRootPrompt.fastNeeds", "diskMapV3.elevation.why", "diskMapV3.elevation.restartHint"] {
            fast = fast.push(label(c.t(key), 12.0, p.text_muted));
        }
        fast = fast.push(crate::admin_restart::view(&s.restart, c.catalog, p, Msg::RestartAdmin));
    }
    let others = others(s);
    if !no_index && !others.is_empty() {
        let mut list = column![plain(c.t("diskMapV3.drives.alsoScan"), 12.0).color(p.text_secondary)].spacing(4);
        for d in others {
            let words = format!("{}:  {}", d.letter, d.label);
            let line = row![
                checkbox(s.also.contains(&d.letter), true, Msg::Also(d.letter), p),
                mouse_area(plain(words, 12.5).color(p.text_primary)).on_press(Msg::Also(d.letter)),
            ]
            .spacing(6)
            .align_y(Alignment::Center);
            list = list.push(line);
        }
        fast = fast.push(list.push(label(c.t("diskMapV3.drives.alsoScanNote"), 11.5, p.text_muted)));
    }
    let fast = fast.push(space().height(2)).push(choice(
        c.t("diskMap.fastScanButton"),
        !crawl_first,
        (!no_index).then_some(Msg::Fast),
        p,
    ));
    let crawl = column![
        title(c.t("diskMap.driveRootPrompt.crawlTitle")),
        label(c.t("diskMap.driveRootPrompt.crawlExplain"), 13.0, p.text_secondary),
        label(c.t("diskMapV3.crawl.limit"), 12.0, p.text_muted),
        space().height(2),
        choice(c.t("diskMap.driveRootPrompt.crawlButton"), crawl_first, Some(Msg::Crawl), p),
    ]
    .spacing(10);
    let card = |body: Element<'a, Msg>, recommended: bool| {
        let edge = if recommended { with_alpha(p.accent_primary, 0.35) } else { p.glass_border };
        container(body).padding(20).width(Length::Fill).style(filled(p.glass_bg, edge, 12.0))
    };
    let (fast, crawl) = (card(fast.into(), !no_index), card(crawl.into(), false));
    let cards: Element<'a, Msg> =
        if width >= 560.0 { row![fast, crawl].spacing(16).into() } else { column![fast, crawl].spacing(16).into() };
    let heading = label(c.t("diskMap.driveRootPrompt.heading"), 18.0, p.text_primary);
    reading(column![heading.font(geist(font::Weight::Semibold)), space().height(16), cards], 860.0)
}

/* ------------------------------------------------------------ under way */

fn bar<'a>(share: Option<f32>, width: f32, p: &'static Palette) -> Element<'a, Msg> {
    let inside: Element<'a, Msg> = match share {
        Some(share) => container(space())
            .width(width * share.clamp(0.0, 1.0))
            .height(8)
            .style(filled(p.accent_primary, Color::TRANSPARENT, 4.0))
            .into(),
        None => wash(container(space()).width(width).height(8), p.accent_primary),
    };
    container(inside).width(width).clip(true).style(filled(p.surface_hover, Color::TRANSPARENT, 4.0)).into()
}

fn card<'a>(body: iced::widget::Column<'a, Msg>, p: &'static Palette) -> Element<'a, Msg> {
    let body = body.align_x(Alignment::Center).width(Length::Fill);
    panel(body, p).padding([48.0, 24.0]).into()
}

fn centred<'a>(words: String, size: f32, ink: Color) -> Element<'a, Msg> {
    container(label(words, size, ink).align_x(Alignment::Center)).max_width(440).into()
}

fn scanning<'a>(what: &str, width: f32, c: &Ctx<'a>) -> Element<'a, Msg> {
    let words = c.ta("diskMap.scanProgress.scanning", &[("path", FluentValue::from(what))]);
    let room = (width - 50.0).min(620.0);
    mono_label(measure::fit(&words, room, 13.0, true), 13.0, c.palette.text_primary).into()
}

/// The words under a fast scan's bar: how long it has left, or has taken.
pub fn fast_words(run: &FastRun, now_ms: u64, c: &Ctx) -> (String, String) {
    let elapsed = now_ms.saturating_sub(run.started_ms);
    let time = |key: &str, time: String| c.ta(key, &[("time", FluentValue::from(time))]);
    let (words, note) = match estimate(run.expected_ms, elapsed) {
        Estimate::Left(s) => {
            (time("diskMap.scanProgress.aboutLeft", duration(c.catalog, s * 1000)), "indexNoteEstimate")
        }
        Estimate::Overrun => (c.t("diskMap.scanProgress.takingLonger"), "indexNoteEstimate"),
        Estimate::None => (time("diskMap.scanProgress.elapsed", clock(elapsed)), "indexNote"),
    };
    (words, c.t(&format!("diskMap.scanProgress.{note}")))
}

pub fn fast_what(run: &FastRun) -> String {
    run.letters.iter().map(|l| format!("{l}:")).collect::<Vec<_>>().join(" ")
}

pub fn fast<'a>(s: &'a DiskMap, run: &'a FastRun, c: Ctx<'a>, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let (words, note) = fast_words(run, s.now_ms, &c);
    let body = column![
        working(p),
        space().height(20),
        scanning(&fast_what(run), width, &c),
        space().height(20),
        bar(None, BAR.min(width - 50.0), p),
        space().height(12),
        centred(words, 12.5, p.text_primary),
        space().height(8),
        centred(note, 12.0, p.text_secondary),
    ];
    card(body, p)
}

pub fn walk_counts(files: u64, bytes: u64, key: &str, c: &Ctx) -> String {
    c.ta(key, &[("files", FluentValue::from(grouped(files))), ("size", FluentValue::from(c.size(bytes)))])
}

pub fn walk<'a>(s: &'a DiskMap, w: &'a Walk, c: Ctx<'a>, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let done = percent(w.bytes, s.used());
    let long = BAR.min(width - 50.0);
    let mut body = column![];
    if done.is_none() {
        body = body.push(working(p)).push(space().height(20));
    }
    body = body.push(scanning(&w.path, width, &c)).push(space().height(20));
    if let Some(done) = done {
        let number = plain(format!("{done}%"), 12.5).color(p.text_primary).font(geist(font::Weight::Medium));
        body = body.push(container(number).width(long).align_x(Alignment::End)).push(space().height(6));
    }
    body = body.push(bar(done.map(|d| f32::from(d) / 100.0), long, p)).push(space().height(12));
    if let Some(left) = w.left_ms {
        let words = c.ta("diskMap.scanProgress.upToLeft", &[("time", FluentValue::from(duration(c.catalog, left)))]);
        body = body.push(centred(words, 12.5, p.text_primary)).push(space().height(6));
    }
    let counts = walk_counts(w.files, w.bytes, "diskMap.scanProgress.filesProcessed", &c);
    body = body.push(centred(counts, 12.5, p.text_primary)).push(space().height(8));
    let note = if done.is_some() { "diskMapV3.crawl.note" } else { "diskMap.scanProgress.noTotalNote" };
    body = body.push(centred(c.t(note), 12.0, p.text_secondary)).push(space().height(16));
    let word = c.t(if w.stopping { "diskMap.scanProgress.stopping" } else { "deepClean.stop" });
    let mut ways = row![ghost(word, 12.5, true, (!w.stopping).then_some(Msg::StopWalk), p)].spacing(10);
    if let Some((word, can)) = index_instead(s, &c) {
        ways = ways.push(ghost(word, 12.5, true, can.then_some(Msg::Fast), p));
    }
    card(body.push(ways.wrap().vertical_spacing(8)), p)
}

/// The quicker way, beside a walk of a drive that has an index: its word, and
/// whether it can be pressed.
pub fn index_instead(s: &DiskMap, c: &Ctx) -> Option<(String, bool)> {
    s.drive().filter(|d| d.ntfs)?;
    let busy = s.scanning.is_some();
    Some((c.t(if busy { "diskMap.readingDrive" } else { "diskMap.loading.indexButton" }), !busy))
}

/* ------------------------------------------------------------- the ends */

pub fn failure_words(s: &DiskMap, c: &Ctx) -> Option<String> {
    let why = s.failure()?;
    let args = [("path", FluentValue::from(s.path.as_str())), ("error", FluentValue::from(why))];
    Some(c.ta("diskMap.scanFailure", &args))
}

pub fn failed<'a>(words: String, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let retry = ghost(c.t("diskMap.scanProgress.retry"), 12.5, true, Some(Msg::ScanAgain), p);
    let line = row![label(words, 13.0, p.danger_ink).width(Length::Fill), retry].spacing(16);
    container(line.align_y(Alignment::Center))
        .padding([14.0, 16.0])
        .width(Length::Fill)
        .style(filled(p.danger_soft, p.danger_edge, 12.0))
        .into()
}

/// What a cut-short scan did not reach.
pub fn truncated_words(s: &DiskMap, picture: &Picture, c: &Ctx) -> String {
    let known = coverage(&picture.tree, s.used());
    match (known, picture.stopped) {
        (Some(k), true) => {
            let args = [
                ("a", FluentValue::from(c.size(k.measured))),
                ("b", FluentValue::from(c.size(k.used))),
                ("c", FluentValue::from(k.percent)),
            ];
            c.ta("diskMap.truncated.stoppedWithCoverage", &args)
        }
        (Some(k), false) => {
            let args = [
                ("measured", FluentValue::from(c.size(k.measured))),
                ("used", FluentValue::from(c.size(k.used))),
                ("percent", FluentValue::from(k.percent)),
            ];
            c.ta("diskMap.truncated.withCoverage", &args)
        }
        (None, true) => c.t("diskMap.truncated.stoppedWithoutCoverage"),
        (None, false) => c.t("diskMap.truncated.withoutCoverage"),
    }
}

/// "Run a fast scan instead", where there is an index to read.
fn instead<'a>(s: &DiskMap, c: &Ctx<'a>) -> Option<Element<'a, Msg>> {
    let p = c.palette;
    let can = s.drive().is_some_and(|d| d.ntfs) && s.scanning.is_none();
    can.then(|| {
        button(plain(c.t("diskMap.truncated.rescanLink"), 12.5))
            .padding([4.0, 0.0])
            .on_press(Msg::Fast)
            .style(move |_, status| button::Style {
                text_color: match status {
                    button::Status::Hovered | button::Status::Pressed => p.accent_primary_deep,
                    _ => p.accent_primary,
                },
                ..button::Style::default()
            })
            .into()
    })
}

pub fn truncated<'a>(s: &'a DiskMap, picture: &'a Picture, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let mut words = column![label(truncated_words(s, picture, &c), 12.5, p.warning)].spacing(4);
    if let Some(link) = instead(s, &c) {
        words = words.push(link);
    }
    container(row![icon(ALERT, 15.0, p.warning), words.width(Length::Fill)].spacing(10))
        .padding([12.0, 14.0])
        .width(Length::Fill)
        .style(filled(p.warning_soft, with_alpha(p.warning, 0.25), 12.0))
        .into()
}

pub fn finished_words(picture: &Picture, c: &Ctx) -> String {
    let (files, bytes) = picture.read.unwrap_or_default();
    let key = if picture.tree.truncated { "stoppedEarlyCounts" } else { "completeCounts" };
    walk_counts(files, bytes, &format!("diskMap.scanProgress.{key}"), c)
}

pub fn finished<'a>(s: &'a DiskMap, picture: &'a Picture, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let cut = picture.tree.truncated;
    let (mark, ink) = if cut { (ALERT, p.warning) } else { (TICK, p.success) };
    let mut words =
        column![label(finished_words(picture, &c), 13.0, p.text_primary).font(geist(font::Weight::Medium))].spacing(4);
    if cut {
        words = words.push(label(truncated_words(s, picture, &c), 12.5, p.text_secondary));
        if let Some(link) = instead(s, &c) {
            words = words.push(link);
        }
    }
    let again = ghost(c.t("diskMap.scanProgress.scanAgain"), 12.5, true, Some(Msg::ScanAgain), p);
    let line = row![icon(mark, 16.0, ink), words.width(Length::Fill), again].spacing(12).align_y(Alignment::Center);
    panel(line, p).padding([12.0, 16.0]).into()
}

/* --------------------------------------------------- the remembered scan */

pub fn letter_words(letter: Option<char>) -> String {
    letter.map_or_else(String::new, |l| format!("{l}:"))
}

pub fn last_words(s: &DiskMap, picture: &Picture, c: &Ctx) -> (String, String) {
    let saved = picture.saved.as_ref().map_or(0, |m| m.saved_at);
    let when = ago(c.catalog.code(), saved, s.now_ms);
    (c.a("diskMapQolV3.lastScan.title", letter_words(s.letter())), c.a("diskMapQolV3.lastScan.scanned", when))
}

pub fn last_scan<'a>(s: &'a DiskMap, picture: &'a Picture, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let (title, when) = last_words(s, picture, &c);
    let title = row![
        plain(title, 13.0).color(p.text_primary).font(geist(font::Weight::Medium)),
        plain(format!("\u{b7} {when}"), 13.0).color(p.text_secondary),
    ]
    .spacing(5)
    .wrap();
    let words = column![title, label(c.t("diskMapQolV3.lastScan.note"), 12.0, p.text_secondary)].spacing(3);
    let crawl_first = s.memory.scan_mode == Some(Source::Crawl);
    let busy = s.scanning.is_some();
    let fast_word = c.t(if busy { "diskMap.scanningDrive" } else { "diskMap.fastScanButton" });
    let can = !busy && s.drive().is_none_or(|d| d.ntfs);
    let fast = choice(fast_word, !crawl_first, can.then_some(Msg::Fast), p);
    let crawl = choice(
        c.t("diskMap.driveRootPrompt.crawlButton"),
        crawl_first,
        (!busy && s.walk.is_none()).then_some(Msg::Crawl),
        p,
    );
    let buttons = if crawl_first { row![crawl, fast] } else { row![fast, crawl] };
    let line = crate::deep_clean::ends::ends(
        container(words).max_width(560),
        buttons.spacing(8).align_y(Alignment::Center),
        20.0,
        12.0,
    );
    container(line)
        .padding([12.0, 16.0])
        .width(Length::Fill)
        .style(filled(p.surface_hover, p.border_subtle, 12.0))
        .into()
}

pub fn viewing_words(picture: &Picture, c: &Ctx) -> String {
    let (name, at) = picture.saved.as_ref().map_or((String::new(), 0), |m| (m.label.clone(), m.saved_at));
    let args = [("a", FluentValue::from(name)), ("b", FluentValue::from(super::words::moment(Some(at as i64))))];
    c.ta("diskMapV3.saved.viewing", &args)
}

pub fn viewing<'a>(picture: &'a Picture, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let back = ghost(c.t("diskMapV3.saved.closeView"), 12.5, true, Some(Msg::CloseSaved), p);
    let line = row![label(viewing_words(picture, &c), 12.5, p.warning).width(Length::Fill), back];
    container(line.spacing(16).align_y(Alignment::Center))
        .padding([10.0, 14.0])
        .width(Length::Fill)
        .style(filled(p.warning_soft, with_alpha(p.warning, 0.25), 12.0))
        .into()
}

/* ------------------------------------------------------------- what grew */

pub fn caveat(caveat: Caveat) -> &'static str {
    match caveat {
        Caveat::Partial => "diskMapQolV3.growth.partial",
        Caveat::DifferentSize => "diskMapQolV3.growth.differentSize",
        Caveat::DifferentMethod => "diskMapQolV3.growth.differentMethod",
    }
}

/// Where a grown folder is on this drive: `C:\Games`, whatever its scan's root.
pub fn grown_path(g: &GrowthView, path: &str) -> String {
    match drive_letter_of(path) {
        Some(_) => path.to_owned(),
        None => prune_core::disk::paths::join(&g.newer.root, path),
    }
}

/// In the place of what grew, until the new scan has been compared.
pub fn comparing<'a>(c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let title = container(plain(c.t("diskMapQolV3.growth.title"), 13.0).font(geist(font::Weight::Medium))).center_y(28);
    let word = mono_label(c.t("diskMapV3.compare.loading"), 12.5, p.text_secondary);
    let line = row![title, space().width(Length::Fill), word].align_y(Alignment::Center);
    panel(container(line).padding([0.0, 4.0]), p).padding([12.0, 16.0]).into()
}

pub fn growth<'a>(s: &'a DiskMap, g: &'a GrowthView, c: Ctx<'a>, width: f32) -> Element<'a, Msg> {
    let p = c.palette;
    let open = !s.memory.growth_collapsed;
    let title = row![
        icon(if open { CHEVRON_DOWN } else { CHEVRON_RIGHT }, 12.0, p.text_secondary),
        plain(c.t("diskMapQolV3.growth.title"), 13.0).font(geist(font::Weight::Medium)),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let title =
        button(container(title).center_y(28)).padding([0.0, 4.0]).on_press(Msg::FoldGrowth).style(move |_, status| {
            button::Style {
                text_color: match status {
                    button::Status::Hovered | button::Status::Pressed => p.accent_primary,
                    _ => p.text_primary,
                },
                ..button::Style::default()
            }
        });
    let date = |r: &Growth| r.changed.map(|at| moment(Some(at.cast_signed())));
    let dates = g.rows.iter().filter_map(date).map(|d| measure::width(&d, 11.5, true)).fold(0.0, f32::max).ceil();
    let total = mono_label(c.a("diskMapV3.compare.total", signed(g.delta, c.units)), 12.5, p.text_secondary);
    let mut out = column![row![title, space().width(Length::Fill), total].align_y(Alignment::Center)];
    if open {
        let when = moment(Some(g.older.saved_at.cast_signed()));
        let compared = label(c.a("diskMapQolV3.growth.comparedWith", when), 11.5, p.text_muted);
        let mut heads = row![container(compared).width(Length::Fill)].spacing(12).align_y(Alignment::End);
        if dates > 0.0 {
            let word = mono_label(c.t("diskMap.folderTable.columns.modified"), 11.5, p.text_muted);
            heads = heads.push(container(word).padding(Padding::ZERO.right(4)));
        }
        out = out.push(heads).push(space().height(6));
        if g.rows.is_empty() {
            out = out.push(label(c.t("diskMapQolV3.growth.nothing"), 12.5, p.text_secondary));
        }
        for r in &g.rows {
            let new = r.is_new.then(|| c.t("diskMapQolV3.growth.newFolder"));
            let tag = new.as_ref().map_or(0.0, |w| measure::width(w, 11.0, true) + 24.0);
            let room =
                (width - 34.0 - 92.0 - 12.0 - 8.0 - tag - if dates > 0.0 { dates + 12.0 } else { 0.0 }).max(60.0);
            let grown = i64::try_from(r.bytes).unwrap_or(i64::MAX);
            let mut line = row![
                container(mono_label(signed(grown, c.units), 12.0, p.text_primary)).width(92).align_x(Alignment::End),
                mono_label(measure::fit(&r.path, room, 11.5, true), 11.5, p.text_secondary),
            ]
            .spacing(12)
            .align_y(Alignment::Center);
            if let Some(word) = new {
                line = line.push(chip_box(word, Color::TRANSPARENT, p.text_secondary, p.control_border));
            }
            if let Some(date) = date(r) {
                line = line.push(space().width(Length::Fill)).push(mono_label(date, 11.5, p.text_muted));
            }
            let press = button(container(line).center_y(26).width(Length::Fill))
                .padding([0.0, 4.0])
                .on_press(Msg::Go(grown_path(g, &r.path)))
                .style(move |_, status| button::Style {
                    background: matches!(status, button::Status::Hovered | button::Status::Pressed)
                        .then_some(Background::Color(p.surface_hover)),
                    border: Border { radius: 6.0.into(), ..Border::default() },
                    ..button::Style::default()
                });
            out = out.push(press);
        }
        out = out.push(space().height(8));
        for k in &g.caveats {
            out = out.push(label(c.t(caveat(*k)), 11.5, p.warning));
        }
        out = out.push(label(c.t("diskMapQolV3.growth.foldedNote"), 11.5, p.text_muted));
    }
    panel(out, p).padding([12.0, 16.0]).into()
}

/// What a finished fast scan read, in one line, and what it folded.
pub fn totals(s: &DiskMap, c: &Ctx) -> Option<Vec<String>> {
    let stats = s.stats()?;
    let (counted, on_disk) = (c.size(stats.total_bytes), c.size(stats.allocated_bytes));
    let mut line = match s.drive().map(DriveInfo::used).or(stats.bitmap_used) {
        Some(used) => {
            let args = [
                ("a", FluentValue::from(counted)),
                ("b", FluentValue::from(on_disk)),
                ("c", FluentValue::from(c.size(used))),
            ];
            c.ta("diskMapV3.totals.line", &args)
        }
        None => c.ta(
            "diskMapV3.totals.lineNoVolume",
            &[("a", FluentValue::from(counted)), ("b", FluentValue::from(on_disk))],
        ),
    };
    if stats.hard_linked_files > 0 {
        line.push_str(" \u{b7} ");
        line.push_str(&c.ta("diskMapV3.totals.hardLinkNote", &[("a", grouped_count(stats.hard_linked_files))]));
    }
    let mut out = vec![line];
    let left = stats.left_out;
    if let Some(floor) = left.size_floor {
        let args = [("a", grouped_count(left.folded_files)), ("b", FluentValue::from(c.size(floor)))];
        out.push(c.ta("diskMapV3.large.foldedFloorNote", &args));
    } else if left.folded_files > 0 {
        out.push(
            c.ta("diskMapV3.large.foldedNote", &[("a", grouped_count(200)), ("b", grouped_count(left.folded_files))]),
        );
    }
    Some(out)
}

/// A gap under whatever is above it.
pub fn under<'a>(what: impl Into<Element<'a, Msg>>, gap: f32) -> Element<'a, Msg> {
    container(what).padding(Padding { bottom: gap, ..Padding::ZERO }).width(Length::Fill).into()
}
