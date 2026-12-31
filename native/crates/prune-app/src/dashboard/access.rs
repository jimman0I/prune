//! What the Dashboard says to a screen reader: the words the page draws, from
//! the same functions, and the same messages.
use prune_core::relative_time::ago;

use super::state::{Dashboard, Msg, Want, breakdown, largest};
use super::words::{self, Button, Data, Line};
use crate::access::Item;
use crate::disk_map::Ctx;
use crate::screen::Screen;

fn joined(lines: Vec<Line>) -> String {
    lines.into_iter().map(|(_, words)| words).collect::<Vec<_>>().join(", ")
}

fn button(b: Button) -> Item<Msg> {
    Item::button(b.word, b.press)
}

pub fn page(d: &Dashboard, data: &Data, c: &Ctx) -> Vec<Item<Msg>> {
    let mut out = Vec::new();
    if let Some(words) = words::schedule(d, c) {
        out.push(Item::button(words, Some(Msg::Go(Screen::Settings))));
    }
    out.push(Item::button(c.t("windowsToolsV1.button"), Some(Msg::OpenTools)));
    let low = words::low_lines(d, c);
    let short = !low.is_empty();
    // Always there, so that one that appears is read.
    out.push(Item::live(low.join(" ")));
    if short {
        out.push(Item::button(c.t("dashboard.quiet.openDeepClean"), Some(Msg::Go(Screen::DeepClean))));
        out.push(Item::button(c.t("dashboardQolV3.lowDisk.openDiskMap"), Some(Msg::Go(Screen::DiskMap))));
    }

    let chosen = d.volume().map(|v| v.space.letter);
    let drives: Vec<Item<Msg>> = d
        .look
        .drives
        .iter()
        .map(|v| {
            let letter = v.space.letter;
            Item::radio(words::drive_name(v), chosen == Some(letter), Some(Msg::Pick(letter)))
        })
        .collect();
    if !drives.is_empty() {
        out.push(Item::group(c.t("diskMapV3.drives.label"), drives));
    }

    // Where each card starts, to put them in the person's order afterwards.
    let mut starts = Vec::new();
    starts.push(("actions", out.len()));
    out.extend(Want::ALL.map(|want| Item::button(c.t(want.words()), Some(Msg::Do(want)))));
    starts.push(("space", out.len()));
    let programs = words::programs(d, data);
    let mut space = vec![Item::text(words::summary(d, c))];
    if let Some(known) = words::space_known(d) {
        let legend = words::legend(known, &programs, data, c);
        space.extend(legend.parts.into_iter().map(|(_, name, value)| Item::text(format!("{name} {value}"))));
        space.extend(legend.notes.into_iter().map(Item::text));
    }
    out.push(Item::group(c.t("dashboard.space.heading"), space));

    starts.push(("largest", out.len()));
    let open = || Some(Msg::Go(Screen::Applications));
    let mut top = vec![Item::button(c.t("dashboard.largest.openApplications"), open())];
    if data.measured {
        let rows = largest(programs.iter().copied());
        if rows.is_empty() {
            top.push(Item::text(words::nothing_listed(&programs, c)));
        }
        top.extend(rows.into_iter().map(|(p, bytes, _)| {
            let press = Some(Msg::Uninstall(p.id.clone()));
            Item::button(format!("{}, {}", p.name, c.size(bytes)), press).about(c.t("applications.uninstall"))
        }));
        let other = words::space_known(d).map_or(0, |s| breakdown(s, programs.iter().copied()).other);
        if other > 0 {
            let size = [("size", c.size(other).into())];
            top.push(Item::text(c.ta("dashboard.largest.notInList", &size)));
            top.push(Item::button(c.t("dashboard.largest.seeDiskMap"), Some(Msg::SeeMap)));
        }
    } else {
        top.push(Item::live(c.t("dashboard.largest.measuring")));
    }
    out.push(Item::group(c.t("dashboard.largest.heading"), top));

    starts.push(("clean", out.len()));
    let card = words::card(d, data, c);
    let mut clean = vec![Item::live(joined(card.body))];
    clean.extend(card.buttons.into_iter().map(button));
    let notes = [words::freed(d, c), words::last_clean(d, data.now_ms, c)];
    clean.extend(notes.into_iter().flatten().map(Item::text));
    out.push(Item::group(c.t("dashboardQolV3.clean.title"), clean));
    starts.push(("waiting", out.len()));
    if data.waiting > 0 {
        let (title, review) = words::waiting(data.waiting, c);
        out.push(Item::group(title, vec![Item::button(review, Some(Msg::ReviewStartup))]));
    }

    starts.push(("checks", out.len()));
    for quiet in words::quiet(d, data, c) {
        let folds = quiet.button.as_ref().is_some_and(|b| b.press == Some(Msg::DriveDetails));
        let mut items = vec![Item::text(joined(quiet.lines))];
        items.extend(quiet.button.map(|b| if folds { button(b).open(d.drive_open) } else { button(b) }));
        out.push(Item::group(quiet.title, items));
        if let Some(disk) = d.disk().filter(|_| folds && d.drive_open) {
            let mut items = vec![Item::text(words::made_of(disk)), Item::text(words::more_life(disk, c))];
            items.extend(words::wear_button(d, disk, c).map(button));
            items.push(Item::live(d.note.as_ref().map(|n| words::note(n, c)).unwrap_or_default()));
            if let Some(smart) = disk.smart.as_ref().filter(|_| !c.folded) {
                let rows = words::smart(smart, c);
                items.extend(rows.into_iter().map(|(name, value, _)| Item::text(format!("{name}: {value}"))));
            }
            items.extend(words::uncorrected(disk, c).map(Item::text));
            out.push(Item::group(c.t("dashboard.systemHealth.driveDetailHeading"), items));
        }
    }

    starts.push(("activity", out.len()));
    let title = c.t("dashboard.recentActivity.title");
    out.push(Item::button(title.clone(), Some(Msg::Activity)).open(!d.activity_folded));
    if !d.activity_folded {
        let mut items: Vec<Item<Msg>> = Vec::new();
        if d.look.history.is_empty() {
            items.push(Item::text(c.t("dashboard.recentActivity.empty")));
        } else {
            items.extend(d.look.history.iter().map(|e| {
                let when = e.at.map(|at| ago(c.catalog.code(), at, data.now_ms)).unwrap_or_default();
                Item::text(format!("{}, {when}, {}", e.name, words::entry_size(e, c)))
            }));
            items.push(Item::button(c.t("uninstallerV3.history.viewAll"), Some(Msg::OpenHistory)));
        }
        out.push(Item::group(title, items));
    }
    let mut cards: Vec<(&str, Vec<Item<Msg>>)> =
        starts.into_iter().rev().map(|(id, at)| (id, out.split_off(at))).collect();
    for placed in data.cards.iter().filter(|p| !p.hidden) {
        if let Some((_, items)) = cards.iter_mut().find(|(id, _)| *id == placed.piece.id) {
            out.append(items);
        }
    }
    out
}
