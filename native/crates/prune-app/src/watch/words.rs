//! What the screen says, for the page and the screen reader alike.
use prune_core::programs::view::format_bytes;
use prune_core::storage_watch::{compare, date, forecast, grown};

use super::Watch;
use crate::disk_map::Ctx;

/// How many changes inside a folder are listed.
const PARTS: usize = 5;

pub(super) fn size(bytes: u64, c: &Ctx) -> String {
    format_bytes(Some(bytes), c.units)
}

fn change(bytes: i64, c: &Ctx) -> String {
    let sign = if bytes < 0 { "\u{2212}" } else { "+" };
    format!("{sign}{}", size(bytes.unsigned_abs(), c))
}

/// Where things stand: measuring, when it was last looked, or why not.
pub(super) fn news(s: &Watch, c: &Ctx) -> String {
    if s.busy {
        c.t("storageWatch.checking")
    } else if let Some(why) = &s.failed {
        c.ta("storageWatch.failed", &[("error", why.clone().into())])
    } else if let Some(latest) = s.history.latest() {
        c.ta("storageWatch.checked", &[("date", date(latest.day).into())])
    } else {
        c.t("storageWatch.never")
    }
}

/// Each drive: what is free, then the estimate or why there is none.
pub(super) fn drives(s: &Watch, c: &Ctx) -> Vec<(String, Vec<String>)> {
    let Some(latest) = s.history.latest() else { return Vec::new() };
    latest
        .drives
        .iter()
        .map(|(drive, held)| {
            let title =
                c.ta("storageWatch.free", &[("drive", drive.clone().into()), ("size", size(held.free, c).into())]);
            let said = match forecast(&s.history, drive) {
                None => vec![c.t("storageWatch.needDays")],
                Some(f) => {
                    let mut out = vec![match f.full_in {
                        Some(days) => c.ta("storageWatch.fullIn", &[("days", days.to_string().into())]),
                        None => c.t("storageWatch.notFull"),
                    }];
                    // Past the day it is full there is nothing more to say.
                    out.extend(f.free_in.iter().filter(|(_, free)| *free > 0).map(|(days, free)| {
                        let args = [("days", days.to_string().into()), ("size", size(*free, c).into())];
                        c.ta("storageWatch.ahead", &args)
                    }));
                    out
                }
            };
            (title, said)
        })
        .collect()
}

/// A watched folder: its size when last looked, and its growth past the limit.
pub(super) fn folder(s: &Watch, path: &str, c: &Ctx) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(held) = s.history.latest().and_then(|l| l.folders.get(path)) {
        out.push(size(held.size, c));
    }
    if let Some(one) = grown(&s.history, &s.config.limits()).iter().find(|g| g.folder == path) {
        let args = [("size", size(one.bytes, c).into()), ("date", date(one.since).into())];
        out.push(c.ta("storageWatch.grew", &args));
    }
    out
}

/// The folders of the two days compared, each with what changed inside it.
pub(super) fn compared(s: &Watch, c: &Ctx) -> Vec<(String, Vec<String>)> {
    let Some((from, to)) = s.picked() else { return Vec::new() };
    compare(&s.history, from, to)
        .into_iter()
        .map(|one| {
            let title = format!(
                "{}: {} \u{2192} {} ({})",
                one.folder,
                size(one.before, c),
                size(one.after, c),
                change(one.after as i64 - one.before as i64, c)
            );
            let parts = one.parts.iter().take(PARTS).map(|(name, d)| format!("{name}  {}", change(*d, c))).collect();
            (title, parts)
        })
        .collect()
}
