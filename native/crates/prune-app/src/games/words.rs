//! What the page and the screen reader both say.
use std::time::{SystemTime, UNIX_EPOCH};

use prune_core::games::{self, Game, Order};
use prune_core::i18n::{FluentValue, grouped};
use prune_core::programs::view::{format_bytes, format_local_date};
use prune_core::riot_hours::Riot;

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
    let (much, when) = lines(game, c);
    let all = [much, when];
    all.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" \u{b7} ")
}

/// [`facts`] as a poster has it: how much on one line, when on the next.
pub fn lines(game: &Game, c: &Ctx) -> (String, String) {
    let mut out = Vec::new();
    if let Some(size) = game.size {
        out.push(format_bytes(Some(size), c.units));
    }
    if let Some(minutes) = game.minutes {
        let hours = minutes as f64 / 60.0;
        let hours = if hours < 10.0 { format!("{hours:.1}") } else { grouped(hours.round() as u64) };
        out.push(c.ta("games.hours", &[("hours", FluentValue::from(hours))]));
    }
    let when = game.last_played.and_then(|at| format_local_date(at * 1000));
    let when = when.map(|date| c.ta("games.lastPlayed", &[("date", FluentValue::from(date))]));
    (out.join(" \u{b7} "), when.unwrap_or_default())
}

/// For a game the program list has no entry for.
pub fn elsewhere(game: &Game, c: &Ctx) -> String {
    c.ta("games.removeIn", &[("launcher", FluentValue::from(game.launcher.name()))])
}

/// As many games as the bar names; the rest are one.
const NAMED: usize = 5;

pub fn total_minutes(s: &Games) -> u64 {
    s.shelf.iter().filter_map(|g| g.minutes).sum()
}

/// Hours and minutes, for a total.
pub fn duration(minutes: u64, c: &Ctx) -> String {
    let hours = grouped(minutes / 60);
    let args = [("hours", FluentValue::from(hours)), ("minutes", FluentValue::from(minutes % 60))];
    c.ta("games.duration", &args)
}

/// Each named game's minutes and percentage of the total, then the others'.
pub fn split(s: &Games, c: &Ctx) -> Vec<(String, u64, u64)> {
    let total = total_minutes(s).max(1);
    let (top, others) = games::shares(&s.shelf, NAMED);
    let mut out: Vec<(String, u64)> = top.into_iter().map(|(name, minutes)| (name.to_owned(), minutes)).collect();
    if others > 0 {
        out.push((c.t("games.otherGames"), others));
    }
    out.into_iter().map(|(name, minutes)| (name, minutes, (minutes * 100 + total / 2) / total)).collect()
}

/// How many have sat for half a year, and how much they take.
pub fn left(s: &Games, c: &Ctx) -> String {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let left = games::left_alone(&s.shelf, now);
    if left.is_empty() {
        return "0".to_owned();
    }
    let size: u64 = left.iter().filter_map(|g| g.size).sum();
    format!("{} \u{b7} {}", left.len(), format_bytes(Some(size), c.units))
}

pub fn size(s: &Games, c: &Ctx) -> String {
    format_bytes(Some(s.shelf.iter().filter_map(|g| g.size).sum()), c.units)
}

/// "Last two weeks" is only true while the launcher's last count is that fresh.
const RECENT_SECS: u64 = 14 * 86_400;

/// A game's own figures, each with its name; only what is known.
pub fn details(s: &Games, game: &Game, c: &Ctx) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if let Some(minutes) = game.minutes {
        out.push((c.t("games.totalTime"), duration(minutes, c)));
        let all = total_minutes(s).max(1);
        out.push((c.t("games.share"), format!("{}%", (minutes * 100 + all / 2) / all)));
    }
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let fresh = game.last_played.is_some_and(|at| at + RECENT_SECS > now);
    if let Some(recent) = game.recent.filter(|_| fresh) {
        out.push((c.t("games.recent"), duration(recent, c)));
    }
    if let Some(date) = game.last_played.and_then(|at| format_local_date(at * 1000)) {
        out.push((c.t("games.lastLabel"), date));
    }
    if let Some(size) = game.size {
        out.push((c.t("games.sortSize"), format_bytes(Some(size), c.units)));
    }
    out
}

/// What the total of a Riot game is made of.
pub fn hours_lines(s: &Games, riot: Riot, c: &Ctx) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(typed) = s.hours.typed(riot) {
        let date = format_local_date(typed.at * 1000).unwrap_or_default();
        let args = [("hours", FluentValue::from(grouped(typed.minutes / 60))), ("date", FluentValue::from(date))];
        out.push(c.ta("games.hoursTyped", &args));
    }
    let (games, seconds) = s.hours.counted(riot);
    if games > 0 {
        let time = duration(seconds / 60, c);
        let args = [("count", FluentValue::from(games)), ("time", FluentValue::from(time))];
        out.push(c.ta("games.hoursCounted", &args));
    }
    out
}

/// Said in place of the time, for a launcher that keeps none.
pub fn no_time(game: &Game, c: &Ctx) -> Option<String> {
    let args = [("launcher", FluentValue::from(game.launcher.name()))];
    (game.minutes.is_none() && game.riot.is_none()).then(|| c.ta("games.noTime", &args))
}
