//! What the Deep Clean screen and its dialogs say to a screen reader: the same
//! words the views draw, from the same functions, and the same messages.
use accesskit::Toggled;
use prune_core::i18n::{Catalog, FluentValue, count, grouped, grouped_count};
use prune_core::programs::view::{format_bytes, format_short_date_time};

use super::junk_dialog::{self, Junk, Phase, ROWS_PER_GROUP};
use super::shred_dialog::{self, Shred, Stage};
use super::state::{DeepClean, Env, Mode, Msg, Tick};
use super::tree::{Ctx, figure, tags};
use super::wipe_dialog::{self, Wipe};
use super::words::{category_name, rule_description, rule_name};
use super::{banners, footer, log, page, simple, warning};
use crate::access::{Item, MAX_ROWS};
use crate::uninstall::view::Ctx as DialogCtx;

fn toggled(tick: Tick) -> Toggled {
    match tick {
        Tick::None => Toggled::False,
        Tick::Some => Toggled::Mixed,
        Tick::All => Toggled::True,
    }
}

/// The page under its heading.
pub fn page(s: &DeepClean, c: &Ctx, now_ms: u64) -> Vec<Item<Msg>> {
    let t = |key: &str| c.t(key);
    let short = simple::shows(s, c.settings);
    let mut out = Vec::new();
    if !short {
        out.push(Item::button(t("junkFiles.open"), (!s.cleaning).then_some(Msg::OpenJunk)));
        out.push(Item::button(t("deepCleanV3.shred.open"), (!s.cleaning).then_some(Msg::OpenShred)));
        out.push(Item::button(t("freeUp.recentlyRemoved"), (!s.cleaning).then_some(Msg::OpenQuarantine)));
    }
    // Always there, so that a change in them is a change and not a new thing.
    out.push(Item::live(log::announcement(s, c).unwrap_or_default()));
    out.push(Item::live(banners::failures(s, c).join(" ")));
    let said = s.result.as_ref().map(|r| banners::outcome(r, c));
    let words = said.as_ref().map(|o| [Some(o.words.clone()), o.schedule_refused.clone()]);
    out.push(Item::live(words.into_iter().flatten().flatten().collect::<Vec<_>>().join(" ")));
    if said.is_some_and(|o| o.to_quarantine) {
        out.push(Item::button(t("deepClean.openQuarantine"), Some(Msg::OpenQuarantine)));
    }
    if let Some(refused) = banners::refused(s, c) {
        out.push(Item::text(refused.words));
        if refused.can_ask {
            let key = if s.elevating { "deepClean.confirm.cleaning" } else { "deepClean.cleanAsAdmin" };
            out.push(Item::button(t(key), (!s.busy()).then_some(Msg::CleanElevated)));
        }
    }
    if short {
        out.extend(short_list(s, c));
        return out;
    }
    out.extend(page::hidden_note(s, c).map(Item::text));
    if s.groups.is_some() && !s.cleaning {
        out.push(Item::field(t("deepClean.tree.filterPlaceholder"), s.query.clone(), Some(Msg::Filter(String::new()))));
    }
    let env = Env { settings: c.settings, catalog: *c.catalog, now_ms };
    for group in s.shown(&env) {
        let name = category_name(c.catalog, group.category);
        let open = s.cleaning || s.filtering() || !s.folded.contains(group.category);
        let id = group.category.to_owned();
        let mut items = vec![
            // While a filter or a clean decides what is open, folding does nothing.
            Item::button(name.clone(), (!s.cleaning && !s.filtering()).then(|| Msg::Fold(id.clone()))).open(open),
            Item::check(name.clone(), toggled(s.tick(&group.rows)), (!s.cleaning).then_some(Msg::ToggleCategory(id))),
        ];
        // A folded category's rules are not on screen, so they are not read.
        for row in group.rows.iter().filter(|_| open) {
            let ticked = if s.selected.contains(&row.rule.id) { Toggled::True } else { Toggled::False };
            let mut about = vec![figure(row, c).words().replace('\u{2014}', "")];
            about.extend(tags(row, c));
            about.push(rule_description(c.catalog, &row.rule));
            about.retain(|w| !w.trim().is_empty());
            let press = (!s.cleaning).then(|| Msg::Toggle(row.rule.id.clone()));
            let item = Item::check(rule_name(c.catalog, &row.rule), ticked, press).about(about.join(". "));
            items.push(item.recommended(row.recommended().then(|| c.t("guide.recommended"))));
        }
        out.push(Item::group(name, items));
    }
    out.extend(bar(s, c, now_ms));
    out
}

/// Simple mode's screen: the two links, the total, its buttons and the list.
fn short_list(s: &DeepClean, c: &Ctx) -> Vec<Item<Msg>> {
    let t = |key: &str| c.t(key);
    let link = |key: &str, msg: Msg| Item::button(t(key), (!s.cleaning).then_some(msg));
    // While it scans the count changes at every location, so it is there to be
    // read and not read out: the scan's beginning and end are said already.
    let headline = simple::headline(s, c);
    let headline = if s.scanning { Item::text(headline) } else { Item::live(headline) };
    let mut out = vec![link("freeUp.recentlyRemoved", Msg::OpenQuarantine), headline];
    if s.scanning {
        out.extend(log::progress(s, c).map(Item::text));
    }
    out.extend(simple::actions(s, c).into_iter().map(|a| Item::button(a.word, a.says)));
    out.push(Item::text(footer::mode_words(super::state::saved_mode(c.settings), c)));
    for line in simple::lines(s, c) {
        let ticked = if line.ticked { Toggled::True } else { Toggled::False };
        let about = format!("{}. {}", line.size, line.reason);
        out.push(Item::check(line.name, ticked, line.toggle).about(about));
    }
    if s.confirming {
        out.extend(asking(s, c));
    }
    out
}

/// The question Clean asks, and what answers it.
fn asking(s: &DeepClean, c: &Ctx) -> Vec<Item<Msg>> {
    let t = |key: &str| c.t(key);
    let q = footer::question(s, c);
    // Asked where the button was: said, since nothing else moves there.
    // While it runs, the same place says that it does.
    let lead = if s.cleaning { c.t("deepClean.confirm.cleaning") } else { q.prompt };
    let asked: Vec<String> = std::iter::once(lead).chain(q.notes).collect();
    let mut out = vec![Item::live(asked.join(" "))];
    if s.cleaning {
        // As plain text: a figure that changes this often is not read out.
        let (far, on) = super::words::cleaning(s, c.catalog);
        out.push(Item::text(on.map_or(far.clone(), |on| format!("{far} \u{b7} {on}"))));
        let key = if s.stopping { "batchUninstallModal.stopping" } else { "deepClean.stop" };
        out.push(Item::button(t(key), (!s.stopping).then_some(Msg::StopClean)));
    } else {
        let delete = s.mode(c.settings) == Mode::Delete;
        let recycle = super::state::saved_mode(c.settings) == Mode::Recycle;
        let keep = if recycle { "deepCleanRunRemovalV1.recycle" } else { "deepCleanRunRemovalV1.quarantine" };
        let kept = Item::radio(t(keep), !delete, Some(Msg::DeleteNow(false)));
        out.push(kept.recommended(Some(t("guide.recommended"))));
        out.push(Item::radio(t("deepCleanRunRemovalV1.deleteNow"), delete, Some(Msg::DeleteNow(true))));
        out.push(Item::button(t("deepClean.confirm.cancel"), Some(Msg::CancelAsk)));
        out.push(Item::button(q.yes, Some(Msg::Clean)));
    }
    out
}

/// The bar under the tree.
fn bar(s: &DeepClean, c: &Ctx, now_ms: u64) -> Vec<Item<Msg>> {
    let t = |key: &str| c.t(key);
    let (lead, amount, missing) = footer::total(s, c);
    let mut out = vec![Item::text(format!("{lead} {amount} {}", missing.unwrap_or_default()).trim_end())];
    if s.groups.is_some() {
        let idle = !s.cleaning;
        let some = idle && !s.selected.is_empty();
        out.push(Item::button(t("guide.recommended"), idle.then_some(Msg::SelectRecommended)));
        out.push(Item::button(t("deepClean.footer.selectEverything"), idle.then_some(Msg::SelectEverything)));
        out.push(Item::button(t("deepClean.footer.clear"), some.then_some(Msg::ClearSelection)));
        let n = [("count", count(s.selected.len()))];
        out.push(Item::text(c.catalog.t("deepClean.footer.selectedCount", &n)));
    }
    if s.confirming {
        out.extend(asking(s, c));
        return out;
    }
    out.push(Item::live(""));
    if s.scanning {
        out.push(Item::button(t("deepClean.stop"), Some(Msg::StopScan)));
    } else {
        let key = if s.has_scanned { "deepClean.rescan" } else { "deepClean.before.preview" };
        out.push(Item::button(t(key), (s.groups.is_some() && !s.busy()).then_some(Msg::Preview)));
    }
    out.extend(footer::measured_when(s, c, now_ms).map(Item::text));
    if s.groups.is_some() {
        out.push(Item::text(footer::mode_words(super::state::saved_mode(c.settings), c)));
    }
    out.extend(footer::preview_first(s, c).map(Item::text));
    out.push(Item::button(t("deepClean.clean"), s.can_clean().then_some(Msg::Ask)));
    out
}

/// The warning before a risky rule: its title, then what is in it.
pub fn warning(s: &DeepClean, c: &Ctx) -> Option<(String, Vec<Item<Msg>>)> {
    let words = warning::words(s.warning()?, c);
    let remember = if s.remember { Toggled::True } else { Toggled::False };
    let items = vec![
        Item::text(words.body),
        Item::check(words.remember, remember, Some(Msg::WarningRemember(!s.remember))),
        Item::button(c.t("deepClean.warning.cancel"), Some(Msg::WarningNo)),
        Item::button(c.t("deepClean.warning.enableAnyway"), Some(Msg::WarningYes(s.remember))),
    ];
    Some((words.title, items))
}

fn passes<M>(c: &Catalog, chosen: u32, choose: impl Fn(u32) -> Option<M>) -> [Item<M>; 2] {
    [1, 3].map(|n| {
        let one = Item::radio(c.t(&format!("deepCleanV3.overwrite.pass{n}"), &[]), chosen == n, choose(n));
        one.recommended((n == 1).then(|| c.t("guide.recommended", &[])))
    })
}

pub fn wipe(w: &Wipe, c: &DialogCtx) -> Vec<Item<wipe_dialog::Msg>> {
    use wipe_dialog::Msg;
    let t = |key: &str| c.catalog.t(key, &[]);
    let mut out = vec![Item::text(t("deepCleanV3.wipe.body")), Item::text(t("deepClean.wipe.ssdWarning"))];
    if w.drives.len() > 1 {
        let drives = w.drives.iter().map(|d| {
            let on = w.selected() == Some(d.drive.as_str());
            Item::radio(wipe_dialog::drive_words(d, c), on, Some(Msg::Drive(d.drive.clone())))
        });
        out.push(Item::group(t("deepCleanV3.wipe.driveLabel"), drives.collect()));
    }
    out.extend(passes(c.catalog, w.passes, |n| Some(Msg::Passes(n))));
    out.push(Item::live(wipe_dialog::facts(w, c).join(" ")));
    out.push(Item::text(t("deepClean.wipe.stopNote")));
    out.push(Item::button(t("deepClean.wipe.cancel"), Some(Msg::Cancel)));
    out.push(Item::button(t("deepClean.wipe.confirm"), (!w.blocked()).then_some(Msg::Confirm)));
    out
}

pub fn shred(s: &Shred, c: &DialogCtx) -> Vec<Item<shred_dialog::Msg>> {
    use shred_dialog::Msg;
    let t = |key: &str| c.catalog.t(key, &[]);
    let mut out = Vec::new();
    match &s.stage {
        Stage::Choose | Stage::Checking => {
            let free = s.stage == Stage::Choose && !s.picking;
            out.push(Item::text(t("deepCleanV3.shred.intro")));
            if s.from_explorer {
                out.push(Item::live(t("explorerV3.shred.fromExplorer")));
            }
            out.push(Item::button(t("deepCleanV3.shred.chooseFiles"), free.then_some(Msg::ChooseFiles)));
            out.push(Item::button(t("deepCleanV3.shred.chooseFolders"), free.then_some(Msg::ChooseFolders)));
            let typed = s.typed();
            let add = free && !typed.trim().is_empty();
            out.push(Item::field(t("deepCleanV3.shred.typeLabel"), typed, free.then(|| Msg::Write(String::new()))));
            out.push(Item::button(t("deepCleanV3.shred.add"), add.then_some(Msg::AddTyped)));
            if s.paths.is_empty() {
                out.push(Item::text(t("deepCleanV3.shred.empty")));
            }
            for path in &s.paths {
                let words = c.catalog.t("deepCleanV3.shred.remove", &[("a", FluentValue::from(path.as_str()))]);
                out.push(Item::text(path.clone()));
                out.push(Item::button(words, free.then(|| Msg::Remove(path.clone()))));
            }
            out.extend(passes(c.catalog, s.passes, |n| free.then_some(Msg::Passes(n))));
            out.push(Item::text(t("deepCleanV3.shred.ssdNote")));
            let failed = s.error.as_deref().map(|why| shred_dialog::error_words(why, c));
            out.push(Item::live(failed.unwrap_or_default()));
            out.push(Item::button(t("deepClean.confirm.cancel"), (!s.busy()).then_some(Msg::Close)));
            let go = free && !s.paths.is_empty();
            out.push(Item::button(t("deepCleanV3.shred.continue"), go.then_some(Msg::Continue)));
        }
        Stage::Confirm(preview) => {
            let body = shred_dialog::sum(c, "deepCleanV3.shred.confirmBody", preview.files, preview.bytes);
            out.push(Item::live(format!("{} {body}", t("deepCleanV3.shred.confirmTitle"))));
            if preview.truncated {
                out.push(Item::text(t("deepCleanV3.shred.truncated")));
            }
            out.push(Item::text(t("deepCleanV3.shred.ssdNote")));
            out.extend(problems("deepCleanV3.shred.refusedHeading", &preview.refused, c));
            out.push(Item::button(t("deepClean.confirm.cancel"), Some(Msg::Back)));
            out.push(Item::button(t("deepCleanV3.shred.confirmButton"), (preview.files > 0).then_some(Msg::Shred)));
        }
        Stage::Running => {
            // Not each file: that would be read without end.
            out.push(Item::live(t("deepCleanV3.shred.running")));
            let so_far = shred_dialog::sum(c, "deepCleanV3.shred.progress", s.progress.files, s.progress.bytes);
            out.push(Item::text(so_far));
            out.push(Item::button(t("deepClean.stop"), (!s.stopping).then_some(Msg::Stop)));
        }
        Stage::Done(end) => {
            match end {
                Err(why) => out.push(Item::live(shred_dialog::error_words(why, c))),
                Ok(r) => {
                    out.push(Item::live(shred_dialog::result_words(r, c)));
                    out.extend(problems("deepCleanV3.shred.failedHeading", &r.failed, c));
                    out.extend(problems("deepCleanV3.shred.refusedHeading", &r.held, c));
                }
            }
            out.push(Item::button(t("deepCleanV3.shred.done"), Some(Msg::Close)));
        }
    }
    out
}

fn problems<M>(heading: &str, list: &prune_core::clean::shred_tool::Listed, c: &DialogCtx) -> Option<Item<M>> {
    if list.count == 0 {
        return None;
    }
    let n = [("a", FluentValue::from(grouped(list.count as u64)))];
    let items = list.items.iter().map(|h| Item::text(format!("{}: {}", h.path, h.reason))).collect();
    Some(Item::group(c.catalog.t(heading, &n), items))
}

pub fn junk(j: &Junk, c: &DialogCtx) -> Vec<Item<junk_dialog::Msg>> {
    use junk_dialog::Msg;
    let t = |key: &str| c.catalog.t(key, &[]);
    let size = |bytes: u64| format_bytes(Some(bytes), c.units);
    let free = j.free();
    let mut out = vec![Item::text(t("junkFiles.intro"))];
    let mut places: Vec<Item<Msg>> = Vec::new();
    for d in &j.drives {
        let used = d.disk.total_bytes.saturating_sub(d.disk.free_bytes);
        let usage = [("a", FluentValue::from(size(used))), ("b", FluentValue::from(size(d.disk.total_bytes)))];
        let on = if j.picked.contains(&d.disk.drive) { Toggled::True } else { Toggled::False };
        let press = free.then(|| Msg::ToggleDrive(d.disk.drive.clone()));
        let name = format!("{} {}", d.disk.drive, d.disk.label);
        places.push(Item::check(name.trim_end(), on, press).about(c.catalog.t("diskMapV3.drives.usage", &usage)));
    }
    let mut folders: Vec<Item<Msg>> = Vec::new();
    for folder in &j.folders {
        let path = [("path", FluentValue::from(folder.as_str()))];
        folders.push(Item::text(folder.clone()));
        let words = c.catalog.t("junkFiles.removeFolder", &path);
        folders.push(Item::button(words, free.then(|| Msg::RemoveFolder(folder.clone()))));
    }
    if !folders.is_empty() {
        places.push(Item::group(t("junkFiles.foldersLabel"), folders));
    }
    places.push(Item::field(t("junkFiles.folderAria"), j.typed.clone(), free.then(|| Msg::Typed(String::new()))));
    let add = free && !j.typed.trim().is_empty();
    places.push(Item::button(t("junkFiles.addFolder"), add.then_some(Msg::AddTyped)));
    places.push(Item::button(t("uninstallerV3.forced.browse"), free.then_some(Msg::Browse)));
    out.push(Item::group(t("junkFiles.where"), places));
    let patterns: Vec<&str> = j.enabled_patterns().map(|p| p.pattern.as_str()).collect();
    out.push(Item::text(match patterns.is_empty() {
        true => t("junkFiles.errors.noPatterns"),
        false => format!("{} {}", t("junkFiles.lookingFor"), patterns.join(", ")),
    }));
    out.push(Item::button(t("junkFiles.editPatterns"), (!j.busy()).then_some(Msg::EditPatterns)));
    if j.phase == Phase::Scanning {
        out.push(Item::button(t("deepClean.stop"), (!j.stopping).then_some(Msg::Stop)));
    } else {
        let key = if j.phase == Phase::Done { "junkFiles.scanAgain" } else { "junkFiles.scan" };
        out.push(Item::button(t(key), j.can_scan().then_some(Msg::Scan)));
    }
    let mut said: Vec<String> = j.error.iter().map(|e| junk_dialog::error_words(e, c)).collect();
    said.extend(j.refused.iter().map(|r| junk_dialog::refused_words(r, c)));
    said.extend(junk_dialog::outcome(j, c).into_iter().map(|(_, words)| words));
    if j.phase == Phase::Scanning {
        said.push(t("deepClean.before.scanning"));
    }
    out.push(Item::live(said.join(" ")));

    let mut room = MAX_ROWS;
    for g in &j.groups {
        let all = j.shows_all(&g.pattern);
        let shown = if all { g.files.len() } else { g.files.len().min(ROWS_PER_GROUP) }.min(room);
        room -= shown;
        let args = [("pattern", FluentValue::from(g.pattern.as_str()))];
        let press = (!j.removing).then(|| Msg::ToggleGroup(g.pattern.clone()));
        let total = junk_dialog::sized(c, "junkFiles.found", "count", g.files.len(), g.bytes);
        let mut items =
            vec![Item::check(c.catalog.t("junkFiles.group.tickAll", &args), toggled(g.tick()), press).about(total)];
        for f in &g.files[..shown] {
            let on = if j.selected.contains(&f.path) { Toggled::True } else { Toggled::False };
            let when = format_short_date_time(f.mtime_ms).unwrap_or_default();
            let press = (!j.removing).then(|| Msg::ToggleFile(f.path.clone()));
            items.push(Item::check(f.path.clone(), on, press).about(format!("{}, {when}", size(f.size_bytes))));
        }
        if g.files.len() > ROWS_PER_GROUP {
            let n = [("n", grouped_count(g.files.len() as u64))];
            let words = if all { t("junkFiles.group.showFewer") } else { c.catalog.t("junkFiles.group.showAll", &n) };
            items.push(Item::button(words, Some(Msg::Expand(g.pattern.clone()))));
        }
        out.push(Item::group(g.pattern.clone(), items));
    }

    let remove = t(&format!("junkFiles.removeButton.{}", junk_dialog::mode_key(j.mode)));
    if j.confirming {
        out.push(Item::live(junk_dialog::question(j, c)));
        out.push(Item::button(t("deepClean.confirm.cancel"), Some(Msg::CancelAsk)));
        out.push(Item::button(remove, Some(Msg::Remove)));
    } else {
        let (n, bytes) = j.chosen();
        out.push(Item::live(if j.removing { t("junkFiles.removing") } else { String::new() }));
        out.push(Item::text(junk_dialog::sized(c, "junkFiles.selected", "n", n, bytes)));
        out.push(Item::button(t("junkFiles.close"), (!j.busy()).then_some(Msg::Close)));
        out.push(Item::button(remove, j.can_remove().then_some(Msg::Ask)));
    }
    out
}
