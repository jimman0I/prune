//! What the screen says to a screen reader: the words the page draws, and the
//! same messages.
use prune_core::games::Game;

use super::state::{Games, Msg, minutes_typed};
use super::words;
use crate::access::{Item, MAX_ROWS};
use crate::disk_map::Ctx;

pub fn page(s: &Games, c: &Ctx) -> Vec<Item<Msg>> {
    if let Some(game) = s.open_game() {
        return one(s, game, c);
    }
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
        let open = format!("{}: {}", c.t("games.details"), game.name);
        let open = Item::button(open, Some(Msg::Open(game.launcher, game.id.clone())));
        Item::group(about, vec![open, removal(game, c)])
    }));
    out
}

/// How a game is removed: the program list's uninstall, or where else.
fn removal(game: &Game, c: &Ctx) -> Item<Msg> {
    match &game.program {
        Some(program) => {
            let word = format!("{}: {}", c.t("applications.uninstall"), game.name);
            Item::button(word, Some(Msg::Uninstall(program.clone())))
        }
        None => Item::text(words::elsewhere(game, c)),
    }
}

fn one(s: &Games, game: &Game, c: &Ctx) -> Vec<Item<Msg>> {
    let mut out = vec![Item::button(c.t("features.back"), Some(Msg::Back))];
    out.push(Item::live(format!("{}, {}", game.name, game.launcher.name())));
    out.extend(words::details(s, game, c).into_iter().map(|(name, value)| Item::text(format!("{name}: {value}"))));
    out.extend(words::no_time(game, c).map(Item::text));
    if let Some(riot) = game.riot {
        out.push(Item::text(format!("{}: {}", c.t("games.hoursBefore"), c.t("games.hoursExplain"))));
        let written = Some(Msg::TypeHours(String::new()));
        out.push(Item::field(c.t("games.hoursField"), s.typed.clone(), written));
        let save = minutes_typed(&s.typed).map(|_| Msg::SaveHours(riot));
        out.push(Item::button(c.t("games.hoursSave"), save));
        out.extend(words::hours_lines(s, riot, c).into_iter().map(Item::text));
    }
    if let Some(folder) = &game.folder {
        out.push(Item::text(format!("{}: {folder}", c.t("games.folder"))));
    }
    out.push(removal(game, c));
    out
}
