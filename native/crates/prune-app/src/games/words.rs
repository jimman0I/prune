//! What the page and the screen reader both say.
use prune_core::games::{Game, Order};
use prune_core::i18n::FluentValue;
use prune_core::programs::view::{format_bytes, format_local_date};

use super::state::Games;
use crate::disk_map::Ctx;

pub const ORDERS: [(Order, &str); 3] =
    [(Order::Size, "games.sortSize"), (Order::LongestAgo, "games.sortLeft"), (Order::MostPlayed, "games.sortPlayed")];

/// What stands where the list would, while there is no list; else how many,
/// and how much they take.
pub fn news(s: &Games, c: &Ctx) -> String {
    if let Some(why) = &s.error {
        return c.ta("games.error", &[("error", FluentValue::from(why.clone()))]);
    }
    if s.found.is_none() {
        return c.t("games.loading");
    }
    if s.shelf.is_empty() {
        return c.t("games.none");
    }
    let total: u64 = s.shelf.iter().filter_map(|g| g.size).sum();
    let count = c.ta("games.count", &[("count", FluentValue::from(s.shelf.len()))]);
    format!("{count} \u{b7} {}", format_bytes(Some(total), c.units))
}

/// Size, time played and when last: only what is known.
pub fn facts(game: &Game, c: &Ctx) -> String {
    let mut out = Vec::new();
    if let Some(size) = game.size {
        out.push(format_bytes(Some(size), c.units));
    }
    if let Some(minutes) = game.minutes {
        let hours = minutes as f64 / 60.0;
        let hours = if hours < 10.0 { format!("{hours:.1}") } else { format!("{hours:.0}") };
        out.push(c.ta("games.hours", &[("hours", FluentValue::from(hours))]));
    }
    if let Some(date) = game.last_played.and_then(|at| format_local_date(at * 1000)) {
        out.push(c.ta("games.lastPlayed", &[("date", FluentValue::from(date))]));
    }
    out.join(" \u{b7} ")
}

/// For a game the program list has no entry for.
pub fn elsewhere(game: &Game, c: &Ctx) -> String {
    c.ta("games.removeIn", &[("launcher", FluentValue::from(game.launcher.name()))])
}
