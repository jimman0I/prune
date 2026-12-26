//! What the screen says to a screen reader: the words the page draws, and the
//! same messages.
use super::state::{Games, Msg};
use super::words;
use crate::access::{Item, MAX_ROWS};
use crate::disk_map::Ctx;

pub fn page(s: &Games, c: &Ctx) -> Vec<Item<Msg>> {
    let mut out = vec![Item::text(c.t("games.subtitle"))];
    // Always there, so that a change in it is read as one.
    out.push(Item::live(words::news(s, c)));
    out.push(Item::button(c.t("brokenShortcuts.refresh"), Some(Msg::Refresh)));
    if s.shelf.is_empty() {
        return out;
    }
    let total = words::total_minutes(s);
    if total > 0 {
        out.push(Item::text(format!("{}: {}", c.t("games.totalTime"), words::duration(total, c))));
        let split: Vec<String> = words::split(s, c).into_iter().map(|(name, _, of)| format!("{name} {of}%")).collect();
        out.push(Item::text(split.join(", ")));
    }
    out.push(Item::text(format!("{}: {}", c.t("games.statLeft"), words::left(s, c))));
    for (order, key) in words::ORDERS {
        out.push(Item::radio(c.t(key), s.order == order, Some(Msg::Sort(order))));
    }
    out.extend(s.shelf.iter().take(MAX_ROWS / 2).map(|game| {
        let mut about = format!("{}, {}", game.name, game.launcher.name());
        let known = words::facts(game, c);
        if !known.is_empty() {
            about = format!("{about}, {known}");
        }
        let action = match &game.program {
            Some(program) => {
                let word = format!("{}: {}", c.t("applications.uninstall"), game.name);
                Item::button(word, Some(Msg::Uninstall(program.clone())))
            }
            None => Item::text(words::elsewhere(game, c)),
        };
        Item::group(about, vec![action])
    }));
    out
}
