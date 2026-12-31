//! What the Disk Map and its dialogs say to a screen reader: the same words the
//! views draw, from the same functions, and the same messages. The map says
//! nothing the table does not, so it is not read twice.
use accesskit::Toggled;
use prune_core::disk::Mark;
use prune_core::disk::paths::breadcrumbs;
use prune_core::disk::view::Column;
use prune_core::i18n::FluentValue;

use super::dialogs::{self, Comparing, Dialog, Saved};
use super::state::{DiskMap, Msg, View};
use super::table::{
    Ctx, FILE_SORTS, Shape, arranged_columns, empty_words, file_sort_word, heading, types_footer, value,
};
use super::ticks::Tick;
use super::words::{day, moment, row_name, signed};
use super::{page, scan};
use crate::access::{Item, MAX_ROWS};
use crate::uninstall::view::Ctx as DialogCtx;

fn sorted(c: &Ctx, column: Column, s: &DiskMap) -> Item<Msg> {
    Item::radio(heading(column, c), s.sort.column == column, Some(Msg::SortBy(column)))
}

/// Everything under the screen's heading.
pub fn page(s: &DiskMap, c: &Ctx, shape: Shape) -> Vec<Item<Msg>> {
    let mut out = above_the_bar(s, c, shape);
    if !s.ticks.is_empty() {
        out.push(Item::live(page::ticked_words(s, c)));
        out.push(Item::button(c.t("diskMap.ticks.clear"), Some(Msg::ClearTicks)));
        out.push(Item::button(c.t("diskMap.ticks.review"), Some(Msg::ReviewTicks)));
    }
    out
}

/// A row's box, where it has one.
fn tick(s: &DiskMap, c: &Ctx, path: &str, name: &str) -> Option<Item<Msg>> {
    let state = s.box_of(path)?;
    let press = (state != Tick::Inside).then(|| Msg::Tick(path.to_owned()));
    let on = if state == Tick::No { Toggled::False } else { Toggled::True };
    Some(Item::check(c.a("diskMap.ticks.tick", name), on, press))
}

fn above_the_bar(s: &DiskMap, c: &Ctx, shape: Shape) -> Vec<Item<Msg>> {
    let t = |key: &str| c.t(key);
    let mut out: Vec<Item<Msg>> = page::about(s, c).into_iter().map(Item::text).collect();
    if s.stats().is_some_and(|stats| !stats.complete) {
        out.push(Item::text(t("diskMap.indexIncomplete")));
    }
    out.push(Item::button(t("diskMapV3.saved.title"), Some(Msg::OpenSaved)));
    if let Some((word, can)) = page::rescan(s, c) {
        out.push(Item::button(word, can.then_some(Msg::Fast)));
    }
    // Always there, so that a change in them is read as one.
    out.push(Item::live(progress(s, c)));
    out.push(Item::live(s.note.clone().unwrap_or_default()));
    out.push(Item::live(scan::failure_words(s, c).unwrap_or_default()));
    if s.failure().is_some() {
        out.push(Item::button(t("diskMap.scanProgress.retry"), Some(Msg::ScanAgain)));
    }
    if let Some(old) = s.old() {
        if s.is_last_scan() {
            let (title, when) = scan::last_words(s, old, c);
            out.push(Item::text(format!("{title}. {when}. {}", t("diskMapQolV3.lastScan.note"))));
            let free = s.scanning.is_none();
            let fast = free && s.drive().is_none_or(|d| d.ntfs);
            out.push(Item::button(t("diskMap.fastScanButton"), fast.then_some(Msg::Fast)));
            let crawl = (free && s.walk.is_none()).then_some(Msg::Crawl);
            out.push(Item::button(t("diskMap.driveRootPrompt.crawlButton"), crawl));
        } else {
            out.push(Item::text(scan::viewing_words(old, c)));
            out.push(Item::button(t("diskMapV3.saved.closeView"), Some(Msg::CloseSaved)));
        }
    }
    if let Some(drives) = s.drives.as_ref().filter(|d| d.len() > 1) {
        let drive = |d: &super::state::DriveInfo| {
            let on = s.letter() == Some(d.letter);
            Item::radio(format!("{}: {}", d.letter, d.label), on, Some(Msg::Drive(d.letter))).about(scan::usage(d, c))
        };
        out.push(Item::group(t("diskMapV3.drives.label"), drives.iter().map(drive).collect()));
    }
    for crumb in breadcrumbs(&s.path) {
        out.push(Item::button(crumb.label, Some(Msg::Go(crumb.path))));
    }
    if let Some(walk) = s.walking() {
        let word = t(if walk.stopping { "diskMap.scanProgress.stopping" } else { "deepClean.stop" });
        out.push(Item::button(word, (!walk.stopping).then_some(Msg::StopWalk)));
        out.extend(scan::index_instead(s, c).map(|(word, can)| Item::button(word, can.then_some(Msg::Fast))));
    }
    if s.choosing() {
        out.extend(chooser(s, c));
        return out;
    }
    let Some(shown) = s.shown() else { return out };
    let done = s.finished_walk();
    if let Some(picture) = shown.picture.filter(|p| p.tree.truncated) {
        out.push(Item::text(scan::truncated_words(s, picture, c)));
        let fast = s.drive().is_some_and(|d| d.ntfs) && s.scanning.is_none();
        out.push(Item::button(t("diskMap.truncated.rescanLink"), fast.then_some(Msg::Fast)));
    }
    if done.is_some() {
        out.push(Item::button(t("diskMap.scanProgress.scanAgain"), Some(Msg::ScanAgain)));
    }
    out.extend(growth(s, c));
    out.push(Item::radio(t("diskMap.view.tree"), s.view == View::Tree, Some(Msg::Show(View::Tree))));
    out.push(Item::radio(t("diskMap.view.files"), s.view == View::Files, Some(Msg::Show(View::Files))));
    out.push(Item::field(t("diskMapV3.search.label"), s.search.clone(), Some(Msg::Search(String::new()))));
    out.push(Item::live(if s.invalid { t("diskMapV3.search.invalid") } else { String::new() }));
    out.push(Item::button(t("diskMapV3.export.csv"), Some(Msg::ExportCsv)));
    if s.view == View::Tree {
        out.push(Item::button(t("diskMapV3.export.png"), Some(Msg::ExportPng)));
        for panel in shape.panels.into_iter().flatten() {
            match panel {
                "table" => out.extend(folders(s, c, shape)),
                "types" => out.extend(types(s, c).filter(|_| !c.folded)),
                _ => {}
            }
        }
    } else {
        out.extend(files(s, c));
    }
    out
}

/// How a scan is going, without the numbers that change all the time.
fn progress(s: &DiskMap, c: &Ctx) -> String {
    let words = |what: &str| c.ta("diskMap.scanProgress.scanning", &[("path", FluentValue::from(what))]);
    if let Some(walk) = s.walking() {
        return words(&walk.path);
    }
    if let Some(run) = &s.scanning {
        return words(&scan::fast_what(run));
    }
    s.finished_walk().map(|p| scan::finished_words(p, c)).unwrap_or_default()
}

fn chooser(s: &DiskMap, c: &Ctx) -> Vec<Item<Msg>> {
    let t = |key: &str| c.t(key);
    let drive = s.path.trim_end_matches('\\');
    let can = !s.no_index();
    let mut out = vec![
        Item::text(t("diskMap.driveRootPrompt.heading")),
        Item::text(c.ta("diskMap.driveRootPrompt.fastExplain", &[("path", FluentValue::from(drive))])),
    ];
    if can {
        let key = if c.elevated { "diskMapV3.elevation.runningAsAdmin" } else { "diskMap.driveRootPrompt.fastNeeds" };
        out.push(Item::text(t(key)));
        if !c.elevated {
            let press = (!s.restart.restarting).then_some(Msg::RestartAdmin);
            out.push(Item::button(t("diskMapV3.elevation.restartButton"), press));
        }
        let also = |d: &&super::state::DriveInfo| {
            let on = if s.also.contains(&d.letter) { Toggled::True } else { Toggled::False };
            Item::check(format!("{}: {}", d.letter, d.label), on, Some(Msg::Also(d.letter)))
        };
        let others: Vec<_> = scan::others(s).iter().map(also).collect();
        if !others.is_empty() {
            out.push(Item::group(t("diskMapV3.drives.alsoScan"), others));
        }
    } else {
        out.push(Item::text(t("diskMapV3.drives.notNtfs")));
    }
    out.push(Item::button(t("diskMap.fastScanButton"), can.then_some(Msg::Fast)));
    let about = format!("{} {}", t("diskMap.driveRootPrompt.crawlExplain"), t("diskMapV3.crawl.limit"));
    out.push(Item::button(t("diskMap.driveRootPrompt.crawlButton"), Some(Msg::Crawl)).about(about));
    out
}

fn growth(s: &DiskMap, c: &Ctx) -> Vec<Item<Msg>> {
    let Some(g) = s.grown() else {
        let words = || format!("{}: {}", c.t("diskMapQolV3.growth.title"), c.t("diskMapV3.compare.loading"));
        return s.comparing().then(|| Item::live(words())).into_iter().collect();
    };
    let open = !s.memory.growth_collapsed;
    let total = c.a("diskMapV3.compare.total", signed(g.delta, c.units));
    let mut out = vec![Item::button(c.t("diskMapQolV3.growth.title"), Some(Msg::FoldGrowth)).open(open).about(total)];
    if open {
        out.push(Item::text(c.a("diskMapQolV3.growth.comparedWith", moment(Some(g.older.saved_at.cast_signed())))));
        if g.rows.is_empty() {
            out.push(Item::text(c.t("diskMapQolV3.growth.nothing")));
        }
        out.extend(g.rows.iter().map(|r| {
            let grown = signed(i64::try_from(r.bytes).unwrap_or(i64::MAX), c.units);
            let changed = r.changed.map(|at| {
                format!("{}: {}", c.t("diskMap.folderTable.columns.modified"), moment(Some(at.cast_signed())))
            });
            let new = r.is_new.then(|| c.t("diskMapQolV3.growth.newFolder"));
            let about = new.into_iter().chain(changed).collect::<Vec<_>>().join(", ");
            Item::button(format!("{} {grown}", r.path), Some(Msg::Go(scan::grown_path(g, &r.path)))).about(about)
        }));
        out.extend(g.caveats.iter().map(|k| Item::text(c.t(scan::caveat(*k)))));
        out.push(Item::text(c.t("diskMapQolV3.growth.foldedNote")));
    }
    out
}

fn folders(s: &DiskMap, c: &Ctx, shape: Shape) -> Vec<Item<Msg>> {
    let rows = s.table();
    if rows.is_empty() {
        return vec![Item::text(empty_words(s, c, "diskMap.folderTable.empty"))];
    }
    let allocated = rows.iter().any(|r| r.allocated.is_some());
    let shown = arranged_columns(f32::INFINITY, allocated, c.folded, &shape.columns);
    let mut out = vec![sorted(c, Column::Name, s)];
    out.extend(shown.iter().map(|(column, _)| sorted(c, *column, s)));
    for r in rows.into_iter().take(MAX_ROWS) {
        let name = row_name(r, c.catalog);
        let about = (shown.iter())
            .filter(|(column, _)| *column != Column::Size)
            .map(|(column, _)| format!("{} {}", heading(*column, c), value(r, *column, c)))
            .collect::<Vec<_>>()
            .join(", ");
        let size = value(r, Column::Size, c);
        let path = s.path_of(r);
        let mut items: Vec<Item<Msg>> = path.as_deref().and_then(|p| tick(s, c, p, &name)).into_iter().collect();
        match path.clone().filter(|_| s.opens(r)) {
            Some(path) => {
                let args = [("a", FluentValue::from(name.as_str())), ("b", FluentValue::from(size))];
                items.push(Item::button(c.ta("diskMap.folderTable.rowLabel", &args), Some(Msg::Go(path))).about(about));
            }
            None => items.push(Item::text(format!("{name}, {size}, {about}"))),
        }
        if let Some(path) = path.filter(|_| r.mark != Mark::Unscanned) {
            items.push(Item::button(c.a("diskMap.rowActionsLabel", name.as_str()), Some(Msg::Menu(path))));
        }
        out.push(Item::group(name, items));
    }
    out
}

fn files(s: &DiskMap, c: &Ctx) -> Vec<Item<Msg>> {
    let files = s.files();
    if files.is_empty() {
        let words = if s.counting {
            c.t("diskMapCountingV1.counting")
        } else {
            empty_words(s, c, "diskMap.largestFiles.empty")
        };
        return vec![Item::text(words)];
    }
    let sort = |column: Column| {
        Item::radio(file_sort_word(column, c), s.file_sort.column == column, Some(Msg::SortFiles(column)))
    };
    let mut out = vec![Item::group(c.t("diskMapV3.filesView.sortBy"), FILE_SORTS.map(sort).into())];
    for f in files.iter().take(MAX_ROWS) {
        let words = format!("{}, {}, {}", f.path, c.size(f.size), day(f.modified));
        let menu = Item::button(c.a("diskMap.rowActionsLabel", f.name.as_str()), Some(Msg::Menu(f.path.clone())));
        let mut items: Vec<Item<Msg>> = tick(s, c, &f.path, &f.name).into_iter().collect();
        items.extend([Item::text(words), menu]);
        out.push(Item::group(f.name.clone(), items));
    }
    out
}

fn types(s: &DiskMap, c: &Ctx) -> Option<Item<Msg>> {
    let b = &s.figures.breakdown;
    if b.rows.is_empty() {
        return None;
    }
    let row = |r: &prune_core::disk::view::TypeRow| {
        let word = if r.extension.is_empty() { c.t("diskMap.extensionPanel.noType") } else { r.extension.clone() };
        Item::text(format!("{word}, {}, {:.1}%", c.size(r.bytes), r.percent))
    };
    let mut items: Vec<_> = b.rows.iter().take(super::state::TYPE_ROWS).map(row).collect();
    items.push(Item::text(types_footer(s, c)));
    Some(Item::group(c.t("diskMap.extensionPanel.header"), items))
}

/// The open menu, over everything else on the page.
pub fn menu(s: &DiskMap, c: &Ctx) -> Option<Vec<Item<Msg>>> {
    let menu = s.menu.as_ref()?;
    Some(menu.items.iter().map(|a| Item::button(c.t(a.key()), Some(Msg::Choose(*a)))).collect())
}

pub fn dialog(d: &Dialog, c: &DialogCtx) -> Vec<Item<dialogs::Msg>> {
    use dialogs::Msg;
    let t = |key: &str| c.catalog.t(key, &[]);
    match d {
        Dialog::Properties(s) => {
            let mut out: Vec<_> =
                dialogs::facts(s, c).into_iter().map(|(name, value)| Item::text(format!("{name}: {value}"))).collect();
            out.push(Item::button(t("diskMapV3.props.close"), Some(Msg::Close)));
            out
        }
        Dialog::Move(s) => vec![
            Item::live(t("diskMap.removeModal.heading")),
            Item::text(format!("{}: {}", dialogs::kind(s, c.catalog), s.path)),
            Item::text(t("diskMap.removeModal.note")),
            Item::button(t("diskMap.removeModal.cancel"), Some(Msg::Close)),
            Item::button(t("diskMap.removeModal.label"), Some(Msg::Confirm)),
        ],
        Dialog::Saved(s) => saved(s, c),
        Dialog::Ticked(list, why) => {
            let mut out = vec![Item::live(t("diskMap.ticks.title"))];
            out.push(Item::text(dialogs::ticked_total(list, c)));
            for (subject, why) in list.iter().zip(why) {
                let size = prune_core::programs::view::format_bytes(Some(subject.size), c.units);
                let mut words = format!("{}, {size}, {}", subject.path, dialogs::kind(subject, c.catalog));
                if let Some(why) = why {
                    words.push_str(". ");
                    words.push_str(why);
                }
                out.push(Item::text(words));
                let press = Some(Msg::Untick(subject.path.clone()));
                out.push(Item::button(t("diskMap.ticks.untick"), press).about(subject.path.clone()));
            }
            out.push(Item::text(t("diskMap.ticks.note")));
            out.push(Item::button(t("diskMap.removeModal.cancel"), Some(Msg::Close)));
            out.push(Item::button(t("diskMap.removeModal.label"), Some(Msg::Confirm)));
            out
        }
    }
}

fn saved(s: &Saved, c: &DialogCtx) -> Vec<Item<dialogs::Msg>> {
    use dialogs::Msg;
    let t = |key: &str| c.catalog.t(key, &[]);
    let mut out = vec![Item::live(dialogs::error_words(s, c).unwrap_or_default())];
    match &s.comparing {
        Some(Comparing::Working) => out.push(Item::live(t("diskMapV3.compare.loading"))),
        Some(Comparing::Done(d)) => {
            out.push(Item::button(t("diskMapV3.compare.back"), Some(Msg::Back)));
            out.push(Item::live(dialogs::compared_title(d, c.catalog)));
            out.push(Item::text(dialogs::compared_total(d, c)));
            for (key, changes) in dialogs::groups(&d.comparison) {
                let mut items: Vec<_> =
                    changes.iter().map(|r| Item::text(format!("{} {}", r.path, signed(r.delta(), c.units)))).collect();
                if items.is_empty() {
                    items.push(Item::text(t("diskMapV3.compare.none")));
                }
                out.push(Item::group(t(key), items));
            }
        }
        None => {
            if s.current.is_some() {
                out.push(Item::field(t("diskMapV3.saved.nameField"), s.name.clone(), Some(Msg::Name(String::new()))));
                let word = t(if s.saving { "diskMapV3.saved.saving" } else { "diskMapV3.saved.save" });
                out.push(Item::button(word, (!s.saving).then_some(Msg::Save)));
            } else {
                out.push(Item::text(t("diskMapV3.saved.nothingToSave")));
            }
            let scans = s.scans.as_deref().unwrap_or_default();
            if s.scans.is_some() && scans.is_empty() {
                out.push(Item::text(t("diskMapV3.saved.empty")));
            }
            for m in scans {
                let pick =
                    c.catalog.t("diskMapV3.saved.selectForCompare", &[("a", FluentValue::from(m.label.as_str()))]);
                let on = if s.picked.contains(&m.id) { Toggled::True } else { Toggled::False };
                let id = || m.id.clone();
                let mut items = vec![Item::check(pick, on, Some(Msg::Pick(id()))), Item::text(dialogs::about(m, c))];
                if s.asking.as_ref() == Some(&m.id) {
                    items.push(Item::live(dialogs::delete_words(m, c.catalog)));
                    items.push(Item::button(t("diskMap.removeModal.cancel"), Some(Msg::KeepIt)));
                    items.push(Item::button(t("diskMapV3.saved.delete"), Some(Msg::Delete(id()))));
                } else {
                    items.push(Item::button(t("diskMapV3.saved.load"), (!s.opening).then(|| Msg::Open(id()))));
                    items.push(Item::button(t("diskMapV3.saved.delete"), (!s.opening).then(|| Msg::AskDelete(id()))));
                }
                out.push(Item::group(m.label.clone(), items));
            }
            if scans.len() > 1 {
                let ready = (s.picked.len() == 2).then_some(Msg::Compare);
                out.push(Item::button(t("diskMapV3.saved.compare"), ready).about(t("diskMapV3.saved.pickTwo")));
            }
        }
    }
    out.push(Item::button(t("diskMapV3.props.close"), Some(Msg::Close)));
    out
}
