//! What the screen says to a screen reader: the words the page draws, and the
//! same messages.
use accesskit::Toggled;
use prune_core::storage_watch::date;

use super::{LIMITS, Msg, Watch, words};
use crate::access::Item;
use crate::disk_map::Ctx;

pub fn page(s: &Watch, c: &Ctx) -> Vec<Item<Msg>> {
    let tick = |on: bool| if on { Toggled::True } else { Toggled::False };
    let switch = |key: &str, on: bool, msg: Msg| Item::check(c.t(key), tick(on), Some(msg));
    let mut out = vec![
        Item::text(c.t("storageWatch.subtitle")),
        switch("storageWatch.daily", s.config.daily, Msg::Daily(!s.config.daily)),
        Item::text(c.t("storageWatch.dailyHint")),
        switch("storageWatch.alerts", s.config.alerts, Msg::Alerts(!s.config.alerts)),
        // Always there, so that a change in it is read as one.
        Item::live(words::news(s, c)),
        Item::button(c.t("storageWatch.checkNow"), (!s.busy).then_some(Msg::CheckNow)),
    ];
    let drives = words::drives(s, c);
    if !drives.is_empty() {
        out.push(Item::text(c.t("storageWatch.drives")));
        for (title, said) in drives {
            out.push(Item::text(title));
            out.extend(said.into_iter().map(Item::text));
        }
    }
    out.push(Item::text(c.t("storageWatch.folders")));
    if s.config.folders.is_empty() {
        out.push(Item::text(c.t("storageWatch.none")));
    }
    for one in &s.config.folders {
        out.push(Item::text(one.path.clone()));
        out.extend(words::folder(s, &one.path, c).into_iter().map(Item::text));
        for limit in LIMITS {
            let said = format!("{} {}: {}", c.t("storageWatch.limit"), words::size(limit, c), one.path);
            out.push(Item::radio(said, one.limit == limit, Some(Msg::Limit(one.path.clone(), limit))));
        }
        let stop = format!("{}: {}", c.t("storageWatch.remove"), one.path);
        out.push(Item::button(stop, Some(Msg::Remove(one.path.clone()))));
    }
    out.push(Item::button(c.t("storageWatch.add"), Some(Msg::Add)));
    if let Some((from, to)) = s.picked() {
        out.push(Item::text(c.t("storageWatch.compare")));
        for day in s.days() {
            let said = format!("{} {}", c.t("storageWatch.from"), date(day));
            out.push(Item::radio(said, day == from, Some(Msg::From(day))));
        }
        for day in s.days() {
            let said = format!("{} {}", c.t("storageWatch.to"), date(day));
            out.push(Item::radio(said, day == to, Some(Msg::To(day))));
        }
        for (title, inside) in words::compared(s, c) {
            out.push(Item::text(title));
            out.extend(inside.into_iter().map(Item::text));
        }
    }
    if !s.history.samples.is_empty() {
        if s.asking {
            out.push(Item::text(c.t("storageWatch.clearAsk")));
            out.push(Item::button(c.t("quarantine.cancel"), Some(Msg::Cancel)));
            out.push(Item::button(c.t("uninstallerV3.history.clearNow"), Some(Msg::Clear)));
        } else {
            out.push(Item::button(c.t("storageWatch.clear"), Some(Msg::AskClear)));
        }
    }
    out
}
