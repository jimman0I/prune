//! What the Duplicates screen and its question say to a screen reader: the words
//! the page draws, from the same functions, and the same messages.
use super::confirm::{self, Confirm};
use super::page::{
    can_find, group_waste, group_words, move_word, pick_error, reading_words, scanned_words, selected_words,
    shows_groups, summary_words, tick_buttons, when,
};
use super::state::{Duplicates, Msg};
use crate::access::{Item, MAX_ROWS};
use crate::disk_map::Ctx;
use crate::uninstall::view::Ctx as DialogCtx;

/// What the page would tell without being asked.
fn news(s: &Duplicates, c: &Ctx) -> String {
    if s.searching() {
        return reading_words(s, c);
    }
    if s.stopped {
        return c.t("duplicates.stoppedNote");
    }
    if let Some(error) = &s.error {
        return error.clone();
    }
    match &s.found {
        None => String::new(),
        Some(f) if f.groups.is_empty() => format!("{} {}", c.t("duplicates.empty.heading"), scanned_words(s, c)),
        Some(_) => summary_words(s, c),
    }
}

pub fn page(s: &Duplicates, recent: &[String], c: &Ctx) -> Vec<Item<Msg>> {
    let mut out = vec![
        Item::text(c.t("duplicates.subtitle")),
        Item::field(c.t("duplicates.folderInputAriaLabel"), s.folder.clone(), Some(Msg::Folder(String::new()))),
        Item::button(c.t("uninstallerV3.forced.browse"), (!s.picking).then_some(Msg::Browse)),
    ];
    out.push(if s.searching() {
        Item::button(c.t("duplicates.stop"), Some(Msg::Stop))
    } else {
        Item::button(c.t("duplicates.findButton"), can_find(s).then_some(Msg::Find))
    });
    out.push(Item::text(c.t("duplicates.compareNote")));
    // Always there, so that a change in them is read as one.
    out.push(Item::live(pick_error(s, c).unwrap_or_default()));
    out.push(Item::live(news(s, c)));
    if s.offers_recent() && !recent.is_empty() {
        let folders = recent.iter().map(|f| Item::button(f.clone(), Some(Msg::FindIn(f.clone())))).collect();
        out.push(Item::group(c.t("duplicates.recent.heading"), folders));
    }
    if !shows_groups(s) {
        return out;
    }
    if s.found.as_ref().is_some_and(|f| f.truncated) {
        out.push(Item::text(c.t("duplicates.truncatedWarning")));
    }
    out.extend(tick_buttons(s, c).map(|(word, press)| Item::button(word, press)));
    let mut room = MAX_ROWS;
    for g in s.groups() {
        if room == 0 {
            break;
        }
        let mut items = Vec::new();
        if s.emptied(g) {
            items.push(Item::text(c.t("duplicates.group.allTickedWarning")));
        }
        for file in g.files.iter().take(room) {
            let press = (!s.moving).then(|| Msg::Toggle(file.path.clone()));
            let item = Item::check(file.path.clone(), s.selected.contains(&file.path).into(), press).about(when(file));
            items.push(item.recommended(s.recommended.contains(&file.path).then(|| c.t("guide.recommended"))));
        }
        room -= g.files.len().min(room);
        out.push(Item::group(format!("{} \u{b7} {}", group_words(g, c), group_waste(g, c)), items));
    }
    out.push(Item::live(selected_words(s, c)));
    out.push(Item::button(move_word(s, c), s.can_move().then_some(Msg::Ask)));
    out
}

pub fn dialog(d: &Confirm, c: &DialogCtx) -> Vec<Item<confirm::Msg>> {
    use confirm::Msg;
    vec![
        Item::live(d.heading(c.catalog)),
        Item::text(d.body(c)),
        Item::button(c.catalog.t("duplicates.modal.cancel", &[]), Some(Msg::Close)),
        Item::button(c.catalog.t("duplicates.modal.confirmButton", &[]), Some(Msg::Confirm)),
    ]
}
