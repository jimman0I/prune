//! What the screen says to a screen reader: the words the page draws, and the
//! same messages.
use super::page::{DAYS, news, now_ms, state};
use super::{Msg, Scheduled};
use crate::access::Item;
use crate::disk_map::Ctx;

pub fn page(s: &Scheduled, c: &Ctx) -> Vec<Item<Msg>> {
    let mut out = vec![
        Item::text(c.t("scheduledClean.subtitle")),
        Item::text(c.t("scheduledClean.what")),
        // Always there, so that a change in it is read as one.
        Item::live(state(s, c)),
    ];
    if s.other() {
        out.push(Item::text(c.t("scheduledClean.other")));
    }
    let turn = if s.on() { "scheduledClean.turnOff" } else { "scheduledClean.turnOn" };
    out.push(Item::button(c.t(turn), Some(Msg::Turn(!s.on()))));
    if s.on() {
        out.push(Item::text(c.t("settings.automation.day")));
        for (i, day) in DAYS.iter().enumerate() {
            let word = c.t(&format!("settings.automation.weekdays.{day}"));
            out.push(Item::radio(word, usize::from(s.weekday()) == i, Some(Msg::Day(i as u8))));
        }
    }
    out.extend(news(s, c, now_ms()).into_iter().map(Item::text));
    out
}
