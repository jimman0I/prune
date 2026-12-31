//! What the screen says to a screen reader: the words the page draws, and the
//! same messages.
use super::page::target;
use super::state::{BrokenLinks, Msg};
use super::words;
use crate::access::{Item, MAX_ROWS};
use crate::disk_map::Ctx;
use accesskit::Toggled;
use prune_core::shortcuts::Broken;

fn entry(s: &BrokenLinks, link: &Broken, ignored: bool, c: &Ctx) -> Item<Msg> {
    let free = !s.busy.contains(&link.path);
    let button = |key: &str, msg: fn(String) -> Msg| Item::button(c.t(key), free.then(|| msg(link.path.clone())));
    let buttons = if ignored {
        vec![button("brokenShortcuts.stopIgnoring", Msg::Unignore)]
    } else {
        let ticked = if s.ticked.contains(&link.path) { Toggled::True } else { Toggled::False };
        let press = free.then(|| Msg::Tick(link.path.clone()));
        let mut said = link.name.clone();
        if link.sure {
            said = format!("{said}, {}", c.t("guide.recommended"));
        }
        vec![
            Item::check(said, ticked, press),
            button("brokenShortcuts.change", Msg::Change),
            button("brokenShortcuts.ignore", Msg::Ignore),
            button("startup.remove.button", Msg::Remove),
        ]
    };
    Item::group(format!("{}, {}, {}", link.name, words::place(link, c), target(link, c)), buttons)
}

pub fn page(s: &BrokenLinks, c: &Ctx) -> Vec<Item<Msg>> {
    let mut out = vec![Item::text(c.t("brokenShortcuts.subtitle"))];
    // Always there, so that a change in them is read as one.
    out.push(Item::live(words::news(s, c)));
    out.push(Item::live(s.problem.clone().unwrap_or_default()));
    out.push(Item::button(c.t("brokenShortcuts.refresh"), Some(Msg::Refresh)));
    let idle = s.busy.is_empty();
    if s.shown().iter().any(|b| b.sure) {
        let take = (idle && s.advice_differs()).then_some(Msg::Recommended);
        out.push(Item::button(c.t("guide.recommended"), take));
    }
    if s.chosen() > 0 {
        out.push(Item::button(words::remove_ticked(s, c), idle.then_some(Msg::RemoveTicked)));
    } else if s.shown().len() > 1 {
        let all = idle.then_some(Msg::RemoveAll);
        out.push(Item::button(c.t("brokenShortcuts.removeAll"), all));
    }
    let mut room = MAX_ROWS / 2;
    out.extend(s.shown().into_iter().take(room).map(|l| entry(s, l, false, c)));
    room -= s.shown().len().min(room);
    if let Some(word) = words::ignored(s, c) {
        out.push(Item::button(word, Some(Msg::ShowIgnored)));
        if s.show_ignored {
            out.extend(s.ignored_found().into_iter().take(room).map(|l| entry(s, l, true, c)));
        }
    }
    out
}
