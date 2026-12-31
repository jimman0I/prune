//! What the Startup screen and its Add dialog say to a screen reader: the words
//! the page draws, from the same functions, and the same messages.
use prune_core::i18n::FluentValue;
use prune_core::startup::careful::careful;
use prune_core::startup::model::Item as Entry;

use super::add::{self, Add, KINDS, SCOPES};
use super::careful::reason;
use super::menu::Menu;
use super::page::{
    Shown, folded_note, group_enabled, group_label, load_error, no_matches, removals, shown_groups, status_key,
    total_words,
};
use super::picks::mark_words;
use super::state::{Msg, Startup};
use crate::access::{Item, MAX_ROWS};
use crate::disk_map::Ctx;
use crate::uninstall::view::Ctx as DialogCtx;

/// What the page would tell without being asked.
fn news(s: &Startup, c: &Ctx) -> String {
    if let Some(error) = &s.error {
        return load_error(error, c);
    }
    match &s.items {
        None => c.t("startup.loading"),
        Some(items) if items.is_empty() => format!("{} {}", c.t("startup.empty.heading"), c.t("startup.empty.body")),
        Some(_) if s.shown().is_empty() => no_matches(s, c),
        Some(_) => {
            let (all, broken) = total_words(s, c);
            all.into_iter().chain(broken).collect::<Vec<_>>().join(", ")
        }
    }
}

fn entry(s: &Startup, item: &Entry, c: &Ctx, shown: Shown) -> [Item<Msg>; 2] {
    let name = |key: &str| c.ta(key, &[("name", FluentValue::from(item.name.clone()))]);
    let shows = |id: &str| shown.into_iter().flatten().any(|column| column == id);
    let facts = [
        shows("status").then(|| c.t(status_key(item))),
        s.errors.get(&item.id).cloned(),
        careful(item).map(|why| reason(c.catalog, why)),
        item.note.map(str::to_owned),
        item.description.clone().filter(|_| shows("description")),
        item.publisher.clone().filter(|_| shows("publisher")),
        shows("command").then(|| item.command.clone()),
    ];
    let about = facts.into_iter().flatten().filter(|f| !f.is_empty()).collect::<Vec<_>>().join(", ");
    let free = item.note.is_none() && !s.pending.contains_key(&item.id);
    let press = free.then(|| Msg::Toggle(item.id.clone()));
    let switch = Item::check(name("startup.switchAriaLabel"), item.enabled.into(), press).about(about);
    [
        switch.recommended(mark_words(item, c.catalog)),
        Item::button(name("startup.menu.more"), Some(Msg::Menu(item.id.clone()))),
    ]
}

pub fn page(s: &Startup, c: &Ctx, shown: Shown, order: &[String]) -> Vec<Item<Msg>> {
    // Always there, so that a change in them is read as one.
    let mut out = vec![
        Item::text(c.t("startup.subtitle")),
        Item::live(news(s, c)),
        Item::live(s.problem.clone().unwrap_or_default()),
    ];
    if s.error.is_some() || s.list().is_empty() {
        return out;
    }
    out.push(Item::field(c.t("startup.search.placeholder"), s.query.clone(), Some(Msg::Search(String::new()))));
    out.extend(removals(s, c).into_iter().map(|(word, press)| Item::button(word, press)));
    if !c.folded {
        out.push(Item::button(c.t("startup.add.button"), Some(Msg::Add)));
        out.push(Item::button(c.t("startup.export.button"), Some(Msg::ExportMenu)));
    }
    let (groups, away) = shown_groups(s, c, order);
    out.extend(folded_note(away, c).map(Item::text));
    let mut room = MAX_ROWS / 2;
    for group in groups {
        let mut words = vec![group_label(&group, c), group_enabled(&group, c)];
        if group.machine {
            words.push(c.t("startup.groupAdminNote"));
        }
        let rows = group.items.iter().take(room).flat_map(|&i| entry(s, &s.list()[i], c, shown)).collect();
        room -= group.items.len().min(room);
        out.push(Item::group(words.join(", "), rows));
    }
    out.push(Item::text(c.t("startup.footerNote")));
    out.push(Item::text(c.t("startup.footerNoteSystem")));
    out
}

/// The open menu, over everything else on the page.
pub fn menu(menu: &Menu, c: &Ctx) -> Vec<Item<Msg>> {
    menu.items.iter().map(|choice| Item::button(c.t(choice.key()), Some(Msg::Choose(*choice)))).collect()
}

pub fn dialog(d: &Add, c: &DialogCtx) -> Vec<Item<add::Msg>> {
    use add::Msg;
    let t = |key: &str| c.catalog.t(key, &[]);
    let free = !d.busy;
    let scopes = SCOPES.map(|(m, key)| Item::radio(t(key), d.machine == m, free.then_some(Msg::Machine(m))));
    let kinds = KINDS.map(|(k, key)| Item::radio(t(key), d.kind == k, free.then_some(Msg::Kind(k))));
    let mut out = vec![
        Item::field(t("startup.add.name"), d.name.clone(), Some(Msg::Name(String::new()))),
        Item::field(t("startup.add.command"), d.command.clone(), Some(Msg::Command(String::new())))
            .about(t("startup.add.commandHint")),
        Item::button(t("startup.add.browse"), (free && !d.picking).then_some(Msg::Browse)),
        Item::group(t("startup.add.scope"), scopes.into()),
        Item::group(t("startup.add.kind"), kinds.into()),
        Item::live(d.error.clone().unwrap_or_default()),
    ];
    if d.machine {
        out.push(Item::text(t("startup.add.machineNote")));
    }
    let word = t(if d.busy { "startup.add.adding" } else { "startup.add.confirm" });
    out.push(Item::button(word, d.ready().then_some(Msg::Submit)));
    out.push(Item::button(t("startup.add.cancel"), free.then_some(Msg::Close)));
    out
}
