//! What the screen says to a screen reader: the words the page draws, and the
//! same messages.
use accesskit::Toggled;
use prune_core::organizer::By;

use super::state::{Msg, Organizer};
use super::{assist_view, check_view, words};
use crate::access::{Item, MAX_ROWS};
use crate::disk_map::Ctx;

pub fn page(s: &Organizer, c: &Ctx) -> Vec<Item<Msg>> {
    let free = !s.busy;
    let way = |key: &str, by: By| Item::radio(c.t(key), s.by == by, free.then_some(Msg::Group(by)));
    let mut out = vec![Item::text(c.t("organizer.checkAbout"))];
    out.extend(check_view::access(s, c));
    if c.folded {
        return out;
    }
    let mut one_folder = vec![
        Item::text(c.t("organizer.oneFolder")),
        Item::text(c.t("organizer.subtitle")),
        Item::text(words::root(s)),
        Item::button(c.t("organizer.choose"), free.then_some(Msg::Browse)),
        way("organizer.byType", By::Type),
        way("organizer.byMonth", By::Month),
        Item::button(c.t("organizer.undo"), (free && s.can_undo).then_some(Msg::Undo)),
        // Always there, so that a change in it is read as one.
        Item::live(words::news(s, c)),
    ];
    out.append(&mut one_folder);
    if !s.rows.is_empty() {
        if !s.can_undo {
            out.push(Item::text(c.t("organizer.tryCopy")));
        }
        if s.asking {
            out.push(Item::text(words::ask(s, c)));
            out.push(Item::button(c.t("quarantine.cancel"), Some(Msg::Cancel)));
            out.push(Item::button(words::apply(s, c), Some(Msg::Apply)));
        } else {
            let unticked = s.chosen() < s.rows.len();
            let take = (free && s.advice_differs()).then_some(Msg::Recommended);
            out.push(Item::button(c.t("guide.recommended"), take));
            out.push(Item::button(c.t("installer.tickAll"), (free && unticked).then_some(Msg::TickAll)));
            out.push(Item::button(words::apply(s, c), (free && s.chosen() > 0).then_some(Msg::Ask)));
        }
    }
    for one in s.rows.iter().take(MAX_ROWS / 3) {
        let toggled = if one.ticked { Toggled::True } else { Toggled::False };
        let mut said = words::row(one);
        if one.suggested {
            said = format!("{said}. {}", c.t("organizer.modelSuggested"));
        }
        out.push(Item::check(said, toggled, free.then(|| Msg::Tick(one.name.clone()))));
        let change = format!("{}: {}", c.t("organizer.change"), one.name);
        out.push(Item::button(change, free.then(|| Msg::Change(one.name.clone()))));
        if s.changing.as_ref() == Some(&one.name) {
            for folder in s.choices(one) {
                let on = folder == one.folder;
                let choose = free.then(|| Msg::To(one.name.clone(), folder.clone()));
                out.push(Item::radio(folder, on, choose));
            }
        }
    }
    if s.root.is_some() && s.problem.is_none() {
        out.extend(assist_view::access(s, c));
    }
    if !s.learned.is_empty() {
        out.push(Item::text(c.t("organizer.learned")));
        for (key, folder) in &s.learned {
            let said = format!("{}: {}", c.t("organizer.forget"), words::learned(key, folder, c));
            out.push(Item::button(said, free.then(|| Msg::Forget(key.clone()))));
        }
    }
    out
}
