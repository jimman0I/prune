//! What the Quarantine screen says to a screen reader: the words the page draws,
//! from the same functions, and the same messages.
use super::backups::delete_word;
use super::state::{FILES_COLLAPSED, Msg, Quarantine, Tab, Work, entry_id};
use super::words::{self, Rules};
use crate::access::{Item, MAX_ROWS};
use crate::disk_map::Ctx;

pub fn page(q: &Quarantine, rules: Rules, c: &Ctx) -> Vec<Item<Msg>> {
    let tabs = Tab::ALL.map(|tab| Item::radio(words::tab(tab, c), tab == q.tab, Some(Msg::Show(tab))));
    let mut out = vec![Item::group(c.t("quarantine.title"), tabs.into())];
    match q.tab {
        Tab::Quarantine => batches(q, rules, c, &mut out),
        Tab::Backups => backups(q, c, &mut out),
        Tab::History => history(q, c, &mut out),
    }
    out
}

fn batches(q: &Quarantine, rules: Rules, c: &Ctx, out: &mut Vec<Item<Msg>>) {
    // Always there, so that a change in them is read as one.
    let said = [q.error.clone(), words::restored(q, c)].into_iter().flatten().collect::<Vec<_>>();
    out.push(Item::live(said.join(" ")));
    if q.batches.loading() {
        out.push(Item::live(c.t("quarantine.loading")));
        return;
    }
    if let Some(why) = q.batches.error() {
        out.push(Item::live(words::load_error(why, c)));
        return;
    }
    let (held, unknown) = words::summary(q, rules, c);
    out.push(Item::live(held + &unknown.unwrap_or_default()));
    out.extend(words::over_cap(q, rules, c).map(Item::text));
    out.push(Item::live(if q.asks_empty() { c.t("quarantine.confirmEmptyPrompt") } else { String::new() }));
    if q.asks_empty() {
        out.push(Item::button(c.t("quarantine.cancel"), (!q.emptying).then_some(Msg::Cancel)));
        out.push(Item::button(words::empty_word(q, c), q.can_empty().then_some(Msg::Confirm)));
    } else {
        out.push(Item::button(c.t("quarantine.emptyButton"), q.can_empty().then_some(Msg::AskEmpty)));
    }
    if q.batches.rows().is_empty() {
        out.push(Item::text(c.t("quarantine.empty.heading")));
        out.push(Item::text(words::empty_body(rules, c)));
    }
    let mut room = MAX_ROWS;
    for b in q.batches.rows() {
        if room == 0 {
            break;
        }
        let dir = &b.batch_dir;
        let (free, work) = (q.is_free(dir), q.busy.get(dir).copied());
        let mut items = vec![Item::text(words::batch_line(b, c))];
        if q.asks_delete(dir) {
            items.push(Item::live(c.t("quarantine.deleteConfirmPrompt")));
            items.push(Item::button(c.t("quarantine.cancel"), free.then_some(Msg::Cancel)));
            items.push(Item::button(words::delete_word(work, c), free.then_some(Msg::Confirm)));
        } else {
            let restore = free.then(|| Msg::Restore(dir.clone()));
            items.push(Item::button(words::restore_word(work, c), restore).about(b.program_name.clone()));
            if !c.folded {
                let ask = free.then(|| Msg::AskDelete(dir.clone()));
                items.push(Item::button(c.t("quarantine.deletePermanently"), ask).about(b.program_name.clone()));
            }
        }
        let all = q.expanded.contains(dir);
        let shown = if all { b.files.len() } else { b.files.len().min(FILES_COLLAPSED) };
        items.extend(b.files[..shown.min(room)].iter().map(|f| {
            let size = c.size(f.size_bytes);
            Item::text(format!("{}, {size}", f.original_path))
        }));
        if b.files.len() > FILES_COLLAPSED {
            items.push(Item::button(words::files_word(b, all, c), Some(Msg::Expand(dir.clone()))).open(all));
        }
        room -= shown.max(1).min(room);
        out.push(Item::group(b.program_name.clone(), items));
    }
}

fn backups(q: &Quarantine, c: &Ctx, out: &mut Vec<Item<Msg>>) {
    let mut said: Vec<String> = q.backup_error.clone().into_iter().collect();
    if let Some(o) = &q.outcome {
        said.push(words::outcome(o, c));
        said.extend(words::not_restored(o, c));
        said.extend(o.result.failed.iter().map(words::failure));
    }
    out.push(Item::live(said.join(" ")));
    if q.backups.loading() {
        out.push(Item::live(c.t("quarantine.loading")));
        return;
    }
    if let Some(why) = q.backups.error() {
        out.push(Item::live(words::backups_error(why, c)));
        return;
    }
    out.push(Item::text(c.t("uninstallerV3.backups.intro")));
    if q.backups.rows().is_empty() {
        out.push(Item::text(c.t("uninstallerV3.backups.emptyHeading")));
        out.push(Item::text(c.t("uninstallerV3.backups.emptyBody")));
    }
    let is_this = |held: &Option<(String, Work)>, id: &str| held.as_ref().filter(|(i, _)| i == id).map(|(_, w)| *w);
    for b in q.backups.rows().iter().take(MAX_ROWS) {
        let mut items = vec![Item::text(format!("{}, {}", words::backup_kind(b, c), words::backup_line(b, c)))];
        if !words::is_registry(b) {
            items.extend(b.items.iter().take(FILES_COLLAPSED).map(|i| Item::text(i.clone())));
        }
        if let Some(what) = is_this(&q.backup_asking, &b.id) {
            let yes = match what {
                Work::Restoring => "uninstallerV3.backups.restoreNow",
                Work::Deleting => "uninstallerV3.backups.deleteNow",
            };
            items.push(Item::live(words::backup_question(b, what, c)));
            items.push(Item::button(c.t(yes), Some(Msg::ConfirmBackup)));
            items.push(Item::button(c.t("quarantine.cancel"), Some(Msg::CancelBackup)));
        } else {
            let busy = is_this(&q.backup_busy, &b.id);
            let ask = |what: Work| q.backup_busy.is_none().then(|| Msg::AskBackup(b.id.clone(), what));
            let name = &b.program_name;
            items.push(Item::button(words::restore_word(busy, c), ask(Work::Restoring)).about(name.clone()));
            items.push(Item::button(delete_word(busy, c), ask(Work::Deleting)).about(name.clone()));
        }
        out.push(Item::group(b.program_name.clone(), items));
    }
}

fn history(q: &Quarantine, c: &Ctx, out: &mut Vec<Item<Msg>>) {
    if q.history.loading() {
        out.push(Item::live(c.t("quarantine.loading")));
        return;
    }
    if let Some(why) = q.history.error() {
        out.push(Item::live(words::history_error(why, c)));
        return;
    }
    let rows = q.history.rows();
    if rows.is_empty() {
        out.push(Item::text(c.t("uninstallerV3.history.emptyHeading")));
        out.push(Item::text(c.t("uninstallerV3.history.emptyBody")));
        return;
    }
    out.push(Item::text(words::history_count(q, c)));
    if q.asking_clear {
        let free = |msg: Msg| (!q.clearing).then_some(msg);
        out.push(Item::live(c.t("uninstallerV3.history.clearConfirm")));
        out.push(Item::button(c.t("quarantine.cancel"), free(Msg::CancelClear)));
        out.push(Item::button(c.t("uninstallerV3.history.clearNow"), free(Msg::Clear)));
    } else {
        out.push(Item::button(c.t("uninstallerV3.history.clear"), Some(Msg::AskClear)));
    }
    let list = rows.iter().take(MAX_ROWS).map(|e| {
        let id = entry_id(e);
        let on = q.selected.as_deref() == Some(id);
        let about = [words::entry_outcome(e, c), Some(words::entry_line(e))].into_iter().flatten();
        Item::radio(words::entry_name(e), on, Some(Msg::Select(id.to_owned())))
            .about(about.collect::<Vec<_>>().join(", "))
    });
    out.push(Item::group(c.t("uninstallerV3.history.tab"), list.collect()));
    let about = match q.selected_entry() {
        Some(e) => words::details(e, c).into_iter().map(|d| Item::text(format!("{}: {}", d.name, d.value))).collect(),
        None => vec![Item::text(c.t("uninstallerV3.history.selectPrompt"))],
    };
    out.push(Item::group(c.t("uninstallerV3.history.details"), about));
}
