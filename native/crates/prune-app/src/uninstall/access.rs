//! What the dialogs that take something off the PC say to a screen reader: the
//! words they draw, and the messages their buttons send. What changes while a
//! dialog is open comes first, in a line that is read out by itself.
use prune_core::i18n::{FluentValue, count, grouped};
use prune_core::leftovers::model::{Confidence, ScanMode};
use prune_core::programs::model::Program;
use prune_core::programs::view::format_bytes;
use prune_core::removal::leftovers::RemovalOutcome;

use super::batch::{self, Batch};
use super::dialog::{self, Step, Uninstall, group_key};
use super::find::{self, Find};
use super::flow::{has_tiers, item_total, protected_count, removal_counts_of};
use super::forced::{self, Forced};
use super::hunter::{self, Hunter};
use super::monitor::{self, MonitorDialog};
use super::other_accounts::{self, OtherAccounts};
use super::result::{
    Note, batch_missing_note, destination_word, freed_word, item_phrase, missing_note, restore_words, task_words,
};
use super::review::{
    REMOVABLE, Review, TIERS, failed_groups, group_label_key, is_group_open, offer_bulk_select, row_text, rows,
    selected_size, tier_keys, tier_word, total_items,
};
use super::source::{self, Kind, SourceRemove, State};
use super::view::{Ctx, command_words, scan_mode_key, signature_words, wizard_words};
use crate::access::{Item, MAX_ROWS};

fn said(key: &str, arg: &'static str, value: &str, c: &Ctx) -> String {
    c.catalog.t(key, &[(arg, FluentValue::from(value.to_owned()))])
}

/// The ones there are, as one line.
fn line(parts: impl IntoIterator<Item = Option<String>>) -> String {
    parts.into_iter().flatten().filter(|p| !p.is_empty()).collect::<Vec<_>>().join(" ")
}

fn texts<M>(words: impl IntoIterator<Item = String>) -> impl Iterator<Item = Item<M>> {
    words.into_iter().filter(|w| !w.is_empty()).map(Item::text)
}

/* ------------------------------------------------------------ the review */

fn review<M: Clone>(r: Review<'_, M>, c: &Ctx) -> Vec<Item<M>> {
    let t = |key: &str| c.catalog.t(key, &[]);
    let Review { scan, selected, open_groups, destination, on } = r;
    if total_items(scan) == 0 {
        return vec![Item::text(t("leftoverReview.clean")), Item::button(t("leftoverReview.done"), Some(on.skip))];
    }
    let mut out = vec![Item::text(c.catalog.t("leftoverReview.foundWarning", &[("count", count(total_items(scan)))]))];
    out.extend(texts(
        failed_groups(scan)
            .into_iter()
            .map(|g| said("leftoverReview.checkFailed", "label", &t(group_label_key(g)).to_lowercase(), c)),
    ));
    let sections: Vec<Option<Confidence>> = if has_tiers(scan) { TIERS.map(Some).to_vec() } else { vec![None] };
    let all = rows(scan);
    let mut room = MAX_ROWS;
    for section in sections {
        let here: Vec<_> = all.iter().filter(|(_, _, tier)| section.is_none_or(|s| *tier == s)).collect();
        if here.is_empty() {
            continue;
        }
        let mut items = Vec::new();
        if offer_bulk_select(scan, section) {
            let ticked = tier_keys(scan, section).iter().all(|k| selected.contains(k));
            let word = t(if ticked { "leftoverReview.clearAll" } else { "leftoverReview.selectAll" });
            items.push(Item::button(word, Some((on.bulk)(section))));
        }
        for group in ["files", "registryKeys", "scheduledTasks", "services"] {
            let entries: Vec<usize> = here.iter().filter(|(g, _, _)| *g == group).map(|(_, i, _)| *i).collect();
            if entries.is_empty() {
                continue;
            }
            let removable = REMOVABLE.contains(&group);
            let open = is_group_open(open_groups, section, group);
            let head = format!("{} ({})", t(group_label_key(group)), entries.len());
            let about = if removable { String::new() } else { t("leftoverReview.notRemoved") };
            items.push(Item::button(head, Some((on.group)(group_key(section, group)))).open(open).about(about));
            for i in entries.into_iter().filter(|_| open).take(room) {
                room -= 1;
                let key = format!("{group}:{i}");
                let (path, note, size) = row_text(scan, group, i, c);
                let size = size.filter(|b| *b > 0).map(|b| format_bytes(Some(b), c.units));
                let ticked = removable && selected.contains(&key);
                let press = removable.then(|| (on.toggle)(key));
                items.push(Item::check(path, ticked.into(), press).about(line([note, size])));
            }
        }
        match section {
            Some(tier) => {
                let word = tier_word(tier);
                let name = t(&format!("uninstallerV3.review.tier.{word}"));
                let hint = t(&format!("uninstallerV3.review.tier.{word}Hint"));
                out.push(Item::group(name, items).about(hint));
            }
            None => out.extend(items),
        }
    }
    for (n, key, arg) in [
        (protected_count(scan), "uninstallerV3.review.protectedNote", "n"),
        (scan.files.excluded.unwrap_or(0), "leftoverReview.excludedNote", "count"),
        (scan.registry_keys.excluded.unwrap_or(0), "leftoverReview.registryExcludedNote", "count"),
    ] {
        if n > 0 {
            out.push(Item::text(c.catalog.t(key, &[(arg, count(n))])));
        }
    }
    if scan.files.truncated {
        out.push(Item::text(t("uninstallerV3.review.truncatedNote")));
    }
    let n = selected.len();
    let size = selected_size(scan, selected);
    out.push(Item::live(if n == 0 {
        t("leftoverReview.noneSelectedHint")
    } else {
        let chosen = format!("{n} {}", t("leftoverReview.itemsSelected"));
        let freed = format!("{} {}", format_bytes(Some(size), c.units), t("leftoverReview.reclaimable"));
        if size > 0 { format!("{chosen}, {freed}") } else { chosen }
    }));
    let dest = destination_word(destination);
    out.push(Item::button(t("leftoverReview.skip"), Some(on.skip)));
    // What it does goes with the button that does it.
    out.push(
        Item::button(t(&format!("leftoverReview.destinations.{dest}.button")), (n > 0).then_some(on.confirm))
            .about(t(&format!("leftoverReview.destinations.{dest}.text"))),
    );
    out
}

/// The restore point's note, with its button.
fn protection<M>(note: Note, turn_on: M, c: &Ctx) -> Vec<Item<M>> {
    let mut out = vec![Item::text(note.words)];
    if let Some(ready) = note.turn_on {
        let word = c.catalog.t("uninstallModal.protectionTurnOn", &[]);
        out.push(Item::button(word, ready.then_some(turn_on)));
    }
    out
}

/// What a removal did, after its headline.
fn done<M>(removal: &RemovalOutcome, c: &Ctx) -> Vec<Item<M>> {
    let counts = removal_counts_of(removal);
    let t = |key: &str| c.catalog.t(key, &[]);
    let figure = |n: u64, key: &str| format!("{}: {}", t(key), grouped(n));
    let dest = destination_word(removal.destination);
    let mut words = vec![
        [Some(format_bytes(Some(counts.bytes), c.units)), freed_word(removal.destination, c.catalog)]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" "),
        figure(counts.file_count, "uninstallModal.result.files"),
        figure(counts.registry_key_count, "uninstallModal.result.registryKeys"),
        figure(counts.task_count, "uninstallModal.result.tasks"),
        t(&format!("uninstallModal.result.where.{dest}")),
    ];
    if counts.registry_value_count > 0 {
        let n = count(counts.registry_value_count as usize);
        words.insert(3, c.catalog.t("uninstallModal.result.values", &[("n", n)]));
    }
    if !removal.failed_files.is_empty() {
        let n = count(removal.failed_files.len());
        words.push(c.catalog.t("uninstallModal.failedFilesHeading", &[("n", n)]));
        words.extend(removal.failed_files.iter().take(MAX_ROWS).map(|f| format!("{}: {}", f.path, f.reason)));
    }
    if !removal.failed_registry_keys.is_empty() {
        let n = count(removal.failed_registry_keys.len());
        words.push(c.catalog.t("uninstallModal.failedRegistryKeysHeading", &[("n", n)]));
        words.push(t("uninstallModal.failedRegistryKeysNote"));
        words.extend(removal.failed_registry_keys.iter().map(|k| k.path().to_owned()));
    }
    words.extend(task_words(removal, c).into_iter().map(|(w, _)| w));
    words.extend(restore_words(removal, c));
    texts(words).collect()
}

/* --------------------------------------------------------- one program */

fn modes(d: &Uninstall, c: &Ctx) -> Item<dialog::Msg> {
    let t = |key: &str| c.catalog.t(key, &[]);
    let choice = |m: ScanMode| {
        let key = scan_mode_key(m);
        let one = Item::radio(t(&key), m == d.scan_mode(), Some(dialog::Msg::ChooseScanMode(m)));
        one.about(t(&format!("{key}Hint"))).recommended((m == ScanMode::Moderate).then(|| t("guide.recommended")))
    };
    let all = [ScanMode::Safe, ScanMode::Moderate, ScanMode::Advanced].map(choice);
    Item::group(t("uninstallerV3.scanMode.label"), all.into())
}

fn search(d: &Uninstall, hint: bool, c: &Ctx) -> Vec<Item<dialog::Msg>> {
    let t = |key: &str| c.catalog.t(key, &[]);
    let hint = if hint { said("uninstallModal.searchHint", "name", &d.program.name, c) } else { String::new() };
    let go = (!d.search_term.trim().is_empty()).then_some(dialog::Msg::ForcedScan);
    let written = Some(dialog::Msg::SearchTerm(String::new()));
    vec![
        Item::field(t("uninstallModal.searchForLabel"), d.search_term.clone(), written).about(hint),
        modes(d, c),
        Item::button(t("uninstallModal.searchButton"), go),
    ]
}

/// Where it is, or what went wrong.
fn single_news(d: &Uninstall, c: &Ctx) -> String {
    let t = |key: &str| c.catalog.t(key, &[]);
    let named = |key: &str| said(key, "name", &d.program.name, c);
    let failed = |key: &str| d.error.as_ref().map(|e| said(key, "error", e, c));
    match d.step {
        Step::Confirm if d.broken => line([failed("uninstallModal.scanFailed")]),
        Step::Confirm => line([failed("uninstallModal.uninstallFailed")]),
        Step::Uninstalling => line([
            Some(t(d.progress_title.unwrap_or("uninstallModal.progress.runningNative"))),
            wizard_words(&d.wizard, c).map(|(words, _)| words),
            d.stalled.then(|| t("uninstallModal.stillWaiting")),
        ]),
        Step::ReadyToScan => {
            line([Some(named("uninstallModal.readyToScan.body")), failed("uninstallModal.scanFailed")])
        }
        Step::StillInstalled => {
            line([Some(named("uninstallModal.stillInstalledWarning")), failed("uninstallModal.scanFailed")])
        }
        Step::Scanning if d.broken => t("uninstallModal.progress.searchingLeftovers"),
        Step::Scanning => t("uninstallModal.progress.scanningLeftovers"),
        Step::Removing => t(&format!("uninstallModal.removing.{}.title", destination_word(d.destination()))),
        Step::NoScan => named("uninstallModal.noScan"),
        Step::Review => line([failed("uninstallModal.removalFailed")]),
        Step::Done => d.removal.as_ref().map(|r| headline(r, c)).unwrap_or_default(),
    }
}

fn headline(removal: &RemovalOutcome, c: &Ctx) -> String {
    let items = item_phrase(c, item_total(&removal_counts_of(removal)));
    let key = format!("uninstallModal.result.headline.{}", destination_word(removal.destination));
    said(&key, "items", &items, c)
}

pub fn single(d: &Uninstall, c: &Ctx) -> Vec<Item<dialog::Msg>> {
    use dialog::Msg;
    let t = |key: &str| c.catalog.t(key, &[]);
    let named = |key: &str| said(key, "name", &d.program.name, c);
    let mut out = vec![Item::live(single_news(d, c))];
    if let Some(note) = missing_note(d, c) {
        out.extend(protection(note, dialog::Msg::TurnOnProtection, c));
    }
    match d.step {
        Step::Confirm => {
            if d.running {
                out.push(Item::text(named("uninstallModal.runningWarning")));
            }
            if d.broken {
                if d.standalone {
                    out.push(Item::text(t("uninstallerV3.forced.scanIntro")));
                    let folder = d.program.install_location.as_deref();
                    out.extend(folder.map(|f| Item::text(said("uninstallerV3.forced.folderLine", "f", f, c))));
                } else {
                    let reason = d.program.health.as_ref().and_then(|h| h.reason.clone()).unwrap_or_default();
                    out.push(Item::text(said("uninstallModal.orphanedWarning", "reason", &reason, c)));
                    out.push(Item::text(t("uninstallModal.brokenIntro")));
                }
                out.extend(search(d, !d.standalone, c));
            } else {
                out.push(Item::text(named("uninstallModal.normalIntro")));
                out.push(Item::text(command_words(d, c)));
                out.extend(signature_words(d, c).map(|(words, _)| Item::text(words)));
                if d.auto_remove_offered() {
                    let press = Some(Msg::AutoRemove(!d.auto_remove));
                    out.push(Item::check(t("uninstallModal.autoRemoveLeftovers"), d.auto_remove.into(), press));
                }
                let on = d.opts.restore_point_before_uninstall;
                let press = Some(Msg::RestorePoint(!on));
                let tick = Item::check(t("uninstallModal.restorePointFirst"), on.into(), press);
                out.push(tick.recommended(Some(t("guide.recommended"))));
                out.push(Item::button(t("uninstallModal.startButton"), d.has_command().then_some(Msg::Start)));
            }
        }
        Step::Uninstalling => out.push(Item::text(command_words(d, c))),
        Step::ReadyToScan => {
            out.push(modes(d, c));
            out.push(Item::button(t("uninstallModal.readyToScan.scanButton"), Some(Msg::Scan)));
        }
        Step::StillInstalled => {
            out.push(Item::text(t("uninstallModal.brokenIntro")));
            out.extend(search(d, true, c));
        }
        Step::Scanning | Step::Removing => {}
        Step::NoScan => out.push(Item::button(t("uninstallModal.done"), Some(Msg::Close))),
        Step::Review => out.extend(d.review().into_iter().flat_map(|r| review(r, c))),
        Step::Done => {
            out.extend(d.removal.iter().flat_map(|r| done(r, c)));
            out.push(Item::button(t("uninstallModal.done"), Some(Msg::Close)));
        }
    }
    out.push(Item::button(t("uninstallModal.close"), (!d.busy()).then_some(Msg::Close)));
    out
}

/* ------------------------------------------------------------- several */

fn batch_news(b: &Batch, c: &Ctx) -> String {
    use batch::{Phase, Status};
    let t = |key: &str| c.catalog.t(key, &[]);
    let failed = |key: &str| b.error.as_ref().map(|e| said(key, "error", e, c));
    match b.phase {
        Phase::Confirm => String::new(),
        Phase::Running => {
            let id = b.running_id();
            let name = id.and_then(|id| b.programs.iter().find(|p| p.id == *id)).map(|p| p.name.clone());
            let note = wizard_words(&id.and_then(|id| b.wizard.get(id)).cloned(), c);
            let more = b.count(|s| *s == Status::Pending) > 0;
            let waiting = b.stalled.then(|| said("batchUninstallModal.stillWaiting", "more", &more.to_string(), c));
            let at = name.map(|n| format!("{n}: {}", batch::status_word(&Status::Running, c)));
            line([at, note.map(|(words, _)| words), waiting])
        }
        Phase::ReadyToScan => {
            let n = count(b.scannable.len());
            line([
                Some(c.catalog.t("batchUninstallModal.readyToScan.body", &[("n", n)])),
                failed("uninstallModal.scanFailed"),
            ])
        }
        Phase::Scanning => t("batchUninstallModal.scanningLine"),
        Phase::Removing => t(&format!("batchUninstallModal.removingLine.{}", destination_word(b.opts.destination))),
        Phase::Review => line([Some(b.uninstalled_words(c)), failed("batchUninstallModal.removeLeftoversFailed")]),
        Phase::Done => b.removal.as_ref().map(|r| b.summary_words(r, c)).unwrap_or_default(),
    }
}

pub fn several(b: &Batch, c: &Ctx) -> Vec<Item<batch::Msg>> {
    use batch::{Msg, Phase, Status};
    let t = |key: &str| c.catalog.t(key, &[]);
    let mut out = vec![Item::live(batch_news(b, c))];
    if let Some(note) = batch_missing_note(b, c) {
        out.extend(protection(note, batch::Msg::TurnOnProtection, c));
    }
    match b.phase {
        Phase::Confirm => {
            out.extend(texts(b.intro_words(c)));
            for program in &b.programs {
                let before = b.runs_before.get(&program.id);
                let before = before.map(|host| said("batchUninstallModal.runsBefore", "name", host, c));
                out.push(Item::text(line([Some(program.name.clone()), before])));
            }
            out.push(Item::text(b.size_words(c)));
            out.extend(texts(b.store_words(c)));
            out.push(Item::button(t("batchUninstallModal.cancel"), Some(Msg::Close)));
            if b.restore_point_offered() {
                let on = b.opts.restore_point_before_uninstall;
                let press = Some(batch::Msg::RestorePoint(!on));
                let tick = Item::check(t("uninstallModal.restorePointFirst"), on.into(), press);
                out.push(tick.recommended(Some(t("guide.recommended"))));
            }
            out.push(Item::button(t("batchUninstallModal.startButton"), Some(Msg::Start)));
        }
        Phase::Running | Phase::Scanning | Phase::Removing => {
            out.extend(b.programs.iter().map(|program| {
                let status = b.statuses.get(&program.id).unwrap_or(&Status::Pending);
                Item::text(format!("{}: {}", program.name, batch::status_word(status, c)))
            }));
            if b.phase == Phase::Running && b.count(|s| *s == Status::Pending) > 0 {
                let word =
                    if b.stopping { "batchUninstallModal.stopping" } else { "batchUninstallModal.stopAfterThis" };
                out.push(Item::button(t(word), (!b.stopping).then_some(Msg::Stop)));
            }
        }
        Phase::ReadyToScan => {
            out.push(Item::button(t("batchUninstallModal.readyToScan.scanButton"), Some(Msg::Scan)));
        }
        Phase::Review => {
            let skipped = b.count(|s| *s == Status::Skipped);
            if skipped > 0 {
                out.push(Item::text(c.catalog.t("batchUninstallModal.stoppedNote", &[("n", count(skipped))])));
            }
            let failed = b.failed(c.catalog);
            if !failed.is_empty() {
                let n = count(failed.len());
                out.push(Item::text(c.catalog.t("batchUninstallModal.failedHeading", &[("n", n)])));
                out.extend(failed.iter().map(|(p, why): &(&Program, String)| Item::text(format!("{}: {why}", p.name))));
            }
            match b.review() {
                Some(r) => out.extend(review(r, c)),
                None => {
                    out.push(Item::text(t(b.no_scan_key())));
                    out.push(Item::button(t("batchUninstallModal.done"), Some(Msg::Close)));
                }
            }
        }
        Phase::Done => {
            out.extend(texts(b.removal.iter().flat_map(|r| b.done_notes(r, c)).map(|(words, _)| words)));
            out.push(Item::button(t("batchUninstallModal.done"), Some(Msg::Close)));
        }
    }
    out.push(Item::button(t("batchUninstallModal.close"), (!b.busy()).then_some(Msg::Close)));
    out
}

/* ------------------------------------------------- Store, Windows, Chocolatey */

pub fn source(d: &SourceRemove, c: &Ctx) -> Vec<Item<source::Msg>> {
    use source::Msg;
    let t = |key: &str| c.catalog.t(key, &[]);
    let working = d.busy().then(|| source::confirm_words(d, c));
    let mut out =
        vec![Item::live(line([working, d.note.map(t), d.error.clone(), source::news(d, c).map(|(words, _)| words)]))];
    if source::news(d, c).is_none() {
        out.extend(texts(source::body(d, c)));
    }
    if d.kind == Kind::Store {
        out.extend(texts(d.program.package_full_name.clone()));
    }
    out.push(Item::button(source::close_words(d, c), (!d.busy()).then_some(Msg::Close)));
    if d.state != State::Done {
        out.push(Item::button(source::confirm_words(d, c), (!d.busy()).then_some(Msg::Confirm)));
    }
    out
}

/* ---------------------------------------------------------- not in the list */

pub fn forced(f: &Forced, c: &Ctx) -> Vec<Item<forced::Msg>> {
    use forced::Msg;
    let t = |key: &str| c.catalog.t(key, &[]);
    let need = if f.ready() { String::new() } else { t("uninstallerV3.forced.needOne") };
    vec![
        Item::live(line([f.error.as_ref().map(|e| said("uninstallerV3.forced.pickFailed", "m", e, c))])),
        Item::text(t("uninstallerV3.forced.intro")),
        Item::field(t("uninstallerV3.forced.nameLabel"), f.name.clone(), Some(Msg::Name(String::new()))),
        Item::field(t("uninstallerV3.forced.folderLabel"), f.folder.clone(), Some(Msg::Folder(String::new()))),
        Item::button(t("uninstallerV3.forced.browse"), (!f.picking).then_some(Msg::Browse)),
        Item::button(t("uninstallerV3.forced.continue"), f.ready().then_some(Msg::Continue)).about(need),
        Item::button(t("uninstallModal.close"), (!f.busy()).then_some(Msg::Close)),
    ]
}

pub fn find(d: &Find, c: &Ctx) -> Vec<Item<find::Msg>> {
    use find::Msg;
    let t = |key: &str| c.catalog.t(key, &[]);
    let (news, _) = find::words(d, c);
    let mut out = vec![Item::live(news), Item::text(d.path.clone())];
    if find::offers_forced(d) {
        out.push(Item::text(t("explorerV3.find.unmatchedHint")));
        out.push(Item::button(t("uninstallerV3.forced.button"), Some(Msg::Forced)));
    }
    out.push(Item::button(t("uninstallModal.close"), (!d.busy()).then_some(Msg::Close)));
    out
}

/// The crosshair is dragged with a pointer; what it landed on is all here.
pub fn hunter(h: &Hunter, c: &Ctx) -> Vec<Item<hunter::Msg>> {
    use hunter::{Msg, Phase};
    let t = |key: &str| c.catalog.t(key, &[]);
    let news = match h.phase {
        Phase::Hunting => Some(t("uninstallerV3.hunter.hunting")),
        Phase::Intro => None,
        Phase::Result => Some(hunter::outcome_words(h, c)),
    };
    let notice = h.notice.as_ref().map(|n| n.words(c));
    let error = h.error.as_ref().map(|e| e.words(c));
    // The question the buttons then answer.
    let asked = h.confirm_end.then(|| t("uninstallerV3.hunter.endConfirm"));
    let mut out = vec![Item::live(line([news, notice, error, asked]))];
    match h.phase {
        Phase::Intro => {
            out.push(Item::text(t("uninstallerV3.hunter.intro")));
            out.push(Item::button(t("uninstallerV3.hunter.start"), Some(Msg::Start)));
        }
        Phase::Hunting => out.push(Item::button(t("uninstallerV3.hunter.cancel"), Some(Msg::CancelHunt))),
        Phase::Result => {
            if let Some(f) = h.found() {
                out.extend(texts([f.shown(), f.path()]));
                out.extend(hunter::actions(h, c).into_iter().map(|(words, press, _)| Item::button(words, press)));
            }
            if h.offers_restart() {
                out.extend(crate::admin_restart::access(&h.admin, c.catalog, Msg::RestartAdmin));
            }
            out.push(Item::button(t("uninstallerV3.hunter.again"), Some(Msg::Start)));
        }
    }
    out.push(Item::button(t("uninstallModal.close"), (!h.busy()).then_some(Msg::Close)));
    out
}

/* ------------------------------------------------------ recorded installs */

pub fn monitor(d: &MonitorDialog, c: &Ctx) -> Vec<Item<monitor::Msg>> {
    use monitor::Msg;
    let t = |key: &str| c.catalog.t(key, &[]);
    let error = d.error.as_ref().map(|e| monitor::error_words(e, *c));
    let mut out = vec![Item::live(line([Some(monitor::state_words(d, *c)), error]))];
    if d.starting {
    } else if d.running() {
        out.extend(texts(d.status.installer_path.clone()));
        let idle = d.status.state != Some(prune_core::monitor::session::State::Analyzing);
        out.push(Item::button(t("uninstallerV3.monitor.doneInstalling"), idle.then_some(Msg::Finish)));
        out.push(Item::button(t("uninstallerV3.monitor.cancel"), idle.then_some(Msg::Cancel)));
    } else {
        let written = Some(Msg::Path(String::new()));
        let go = (!d.installer_path.trim().is_empty()).then_some(Msg::Start);
        out.push(Item::text(t("uninstallerV3.monitor.intro")));
        out.push(Item::field(t("uninstallerV3.monitor.installerLabel"), d.installer_path.clone(), written));
        out.push(Item::button(t("uninstallerV3.forced.browse"), Some(Msg::Browse)));
        out.push(Item::button(t("uninstallerV3.monitor.start"), go));
        out.push(traces(d, c));
    }
    out.push(Item::button(t("uninstallModal.close"), (!d.busy()).then_some(Msg::Close)));
    out
}

fn traces(d: &MonitorDialog, c: &Ctx) -> Item<monitor::Msg> {
    use monitor::Msg;
    let t = |key: &str| c.catalog.t(key, &[]);
    let free = !d.transferring;
    let mut has = vec![
        Item::live(d.file_error.as_ref().map(|e| monitor::file_error_words(e, *c)).unwrap_or_default()),
        Item::button(t("uninstallerV3.monitor.traceFile.import"), free.then_some(Msg::Import)),
    ];
    if d.traces.is_empty() {
        has.push(Item::text(t("uninstallerV3.monitor.traceFile.empty")));
    } else {
        has.push(Item::button(t("uninstallerV3.monitor.traceFile.exportAll"), free.then_some(Msg::Export(None))));
    }
    for trace in d.traces.iter().take(MAX_ROWS) {
        let name = trace.program_name.clone().unwrap_or_else(|| t("uninstallerV3.monitor.unlinked"));
        let gone = monitor::installed_here(trace, &d.programs) == Some(false);
        let counts = monitor::trace_counts(trace, *c);
        let about = line([gone.then(|| t("uninstallerV3.monitor.traceFile.notInstalled")), Some(counts)]);
        let export = said("uninstallerV3.monitor.traceFile.exportFor", "n", &name, c);
        let delete = said("uninstallerV3.monitor.deleteTraceFor", "n", &name, c);
        let buttons = vec![
            Item::button(export, free.then(|| Msg::Export(Some(trace.id.clone())))),
            Item::button(delete, Some(Msg::Delete(trace.id.clone()))),
        ];
        has.push(Item::group(name, buttons).about(about).keyed(trace.id.clone()));
    }
    Item::group(t("uninstallerV3.monitor.tracesHeading"), has).about(t("uninstallerV3.monitor.traceFile.hint"))
}

/* --------------------------------------------------------- other accounts */

pub fn accounts(d: &OtherAccounts, c: &Ctx) -> Vec<Item<other_accounts::Msg>> {
    use other_accounts::{Msg, Phase};
    let t = |key: &str| c.catalog.t(key, &[]);
    let scan = d.scan.as_ref().filter(|_| d.phase == Phase::Done);
    let ended = scan.map(|s| t(if s.programs.is_empty() { "otherV7.nothingFound" } else { "otherV7.whereToFind" }));
    let mut out = vec![Item::live(line([
        d.busy().then(|| t("otherV7.scanning")),
        d.cancelled.then(|| t("otherV7.cancelled")),
        d.error.clone(),
        ended,
    ]))];
    match scan {
        Some(scan) => out.extend(scan.accounts.iter().map(|account| {
            let status = match &account.error {
                Some(_) => t("otherV7.unreadable"),
                None => c.catalog.t("otherV7.found", &[("n", count(account.count))]),
            };
            Item::text(format!("{}: {status}", account.name))
        })),
        None => {
            let names = d.profiles.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", ");
            out.push(Item::text(t("otherV7.intro")));
            out.push(Item::text(said("otherV7.accounts", "names", &names, c)));
        }
    }
    let word = if scan.is_some() { "otherV7.close" } else { "otherV7.cancel" };
    out.push(Item::button(t(word), (!d.busy()).then_some(Msg::Close)));
    if scan.is_none() {
        let word = if d.busy() { "otherV7.scanning" } else { "otherV7.scan" };
        out.push(Item::button(t(word), (!d.busy()).then_some(Msg::Scan)));
    }
    out
}
