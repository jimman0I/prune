//! What the page and the screen reader both say.
use prune_core::i18n::FluentValue;
use prune_core::programs::view::{format_bytes, format_local_date};
use prune_core::restore_points::{Point, Storage};

use super::state::{Problem, Restore};
use crate::disk_map::Ctx;

/// What happened or is happening; else how many there are. Empty before the
/// list was asked for.
pub fn news(s: &Restore, c: &Ctx) -> String {
    let count = |key: &str, n: usize| c.ta(key, &[("count", FluentValue::from(n))]);
    if s.busy {
        return c.t("restore.reading");
    }
    match &s.problem {
        Some(Problem::Declined) => return c.t("restore.declined"),
        Some(Problem::Failed(why)) => return c.ta("restore.failed", &[("error", FluentValue::from(why.clone()))]),
        None => {}
    }
    if let Some((gone, kept)) = s.deleted {
        let mut out = count("restore.deleted", gone);
        if kept > 0 {
            out = format!("{out} \u{b7} {}", count("restore.kept", kept));
        }
        return out;
    }
    match &s.found {
        None => String::new(),
        Some(a) if a.points.is_empty() => c.t("restore.none"),
        Some(a) => count("restore.count", a.points.len()),
    }
}

pub fn space(one: &Storage, c: &Ctx) -> String {
    let bytes = |n| FluentValue::from(format_bytes(Some(n), c.units));
    let drive = ("drive", FluentValue::from(if one.drive.is_empty() { "\u{2014}".into() } else { one.drive.clone() }));
    match one.max {
        Some(max) => c.ta("restore.space", &[drive, ("used", bytes(one.used)), ("max", bytes(max))]),
        None => c.ta("restore.spaceNoLimit", &[drive, ("used", bytes(one.used))]),
    }
}

pub fn made(point: &Point) -> String {
    let at = point.created.and_then(|s| u64::try_from(s).ok());
    at.and_then(|s| format_local_date(s * 1000)).unwrap_or_default()
}

pub fn delete(s: &Restore, c: &Ctx) -> String {
    c.ta("restore.delete", &[("count", FluentValue::from(s.ticked.len()))])
}

pub fn ask(s: &Restore, c: &Ctx) -> String {
    c.ta("restore.ask", &[("count", FluentValue::from(s.ticked.len()))])
}
