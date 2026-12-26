//! The screen: what it clears, on or off, and the day.
use iced::widget::{Row as Across, column, container, space, text};
use iced::{Element, Length, font};
use prune_core::clean::schedule::{LocalZone, next_run, schedule_of};
use prune_core::programs::view::format_short_date_time;

use super::{Msg, Scheduled};
use crate::applications::view::{chip, page_padding};
use crate::applications::widgets::ghost;
use crate::deep_clean::parts;
use crate::disk_map::Ctx;
use crate::reading::reading;
use crate::screen::geist;
use crate::uninstall::view::{label, primary};

pub const PAGE_ID: &str = "scheduled-page";

pub(super) const DAYS: [&str; 7] = ["sunday", "monday", "tuesday", "wednesday", "thursday", "friday", "saturday"];

fn date(ms: i64) -> String {
    u64::try_from(ms).ok().and_then(format_short_date_time).unwrap_or_else(|| "\u{2014}".into())
}

pub(super) fn state(s: &Scheduled, c: &Ctx) -> String {
    if s.on() { c.t("settings.automation.scheduled") } else { c.t("settings.automation.off") }
}

/// The next run and the last one, each when there is one.
pub(super) fn news(s: &Scheduled, c: &Ctx, now_ms: i64) -> Vec<String> {
    let mut out = Vec::new();
    if s.on()
        && let Some(when) = schedule_of(Some(&s.schedule()))
    {
        let next = date(next_run(&when, now_ms, &LocalZone));
        out.push(format!("{} {next}", c.t("settings.automation.nextRun")));
    }
    if let Some(last) = s.last() {
        let at = last["at"].as_i64().map_or_else(|| "\u{2014}".into(), date);
        let how = last[if last["ok"] == false { "error" } else { "summary" }].as_str().unwrap_or_default();
        out.push(format!("{} {at} \u{2014} {how}", c.t("settings.automation.lastRun")));
    }
    out
}

pub(super) fn now_ms() -> i64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))
}

pub fn view<'a>(s: &'a Scheduled, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let title = text(c.t("nav.scheduledClean"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let line = |key: &str, ink| reading(label(c.t(key), 13.0, ink), 780.0);
    let mut out = column![title, space().height(8), line("scheduledClean.subtitle", p.text_secondary)];
    out = out.push(space().height(10)).push(line("scheduledClean.what", p.text_secondary));
    out = out.push(space().height(20)).push(label(state(s, &c), 14.0, p.text_primary));
    if s.other() {
        out = out.push(space().height(8)).push(line("scheduledClean.other", p.warning));
    }
    out = out.push(space().height(12));
    out = if s.on() {
        out.push(ghost(c.t("scheduledClean.turnOff"), 12.5, false, Some(Msg::Turn(false)), p))
    } else {
        out.push(primary(c.t("scheduledClean.turnOn"), Some(Msg::Turn(true)), p))
    };
    if s.on() {
        out = out.push(space().height(20)).push(label(c.t("settings.automation.day"), 12.5, p.text_secondary));
        let mut days = Across::new().spacing(8);
        for (i, day) in DAYS.iter().enumerate() {
            let word = c.t(&format!("settings.automation.weekdays.{day}"));
            days = days.push(chip(word, usize::from(s.weekday()) == i, Msg::Day(i as u8), p));
        }
        out = out.push(space().height(8)).push(days.wrap().vertical_spacing(8));
    }
    for said in news(s, &c, now_ms()) {
        out = out.push(space().height(10)).push(label(said, 12.5, p.text_muted));
    }
    let page = container(out).padding(page_padding()).width(Length::Fill);
    parts::scroll(page, p).id(PAGE_ID).height(Length::Fill).into()
}
