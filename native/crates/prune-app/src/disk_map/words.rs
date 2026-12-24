//! The Disk Map's words and figures.
use prune_core::disk::compare::Change;
use prune_core::disk::view::{Row, What};
use prune_core::i18n::{Catalog, FluentValue, grouped, grouped_count};
use prune_core::programs::view::{format_bytes, format_local_date, format_short_date_time};
use prune_core::settings::SizeUnits;

/// A row's name, or what stands for it where it has none.
pub fn row_name(row: &Row, catalog: &Catalog) -> String {
    let smaller = |n: u64| catalog.t("diskMap.aggregateCell", &[("count", grouped_count(n))]);
    match row.what {
        What::Folder | What::File => row.name.clone(),
        What::SmallerFiles(n) => smaller(n),
        What::SmallerItems(n) => smaller(n as u64),
        What::NotScanned => catalog.t("diskMap.unscannedLabel", &[]),
        What::FreeSpace => catalog.t("dashboard.space.legendFree", &[]),
    }
}

/// A scan's length: `12 s`, `3 min 5 s`.
pub fn duration(catalog: &Catalog, ms: u64) -> String {
    let secs = ms.div_ceil(1000).max(1);
    if secs < 60 {
        return catalog.t("diskMap.scanProgress.durationSeconds", &[("n", FluentValue::from(secs))]);
    }
    let args = [("m", FluentValue::from(secs / 60)), ("s", FluentValue::from(secs % 60))];
    catalog.t("diskMap.scanProgress.durationMinutes", &args)
}

/// Time so far: `0:07`, `12:30`.
pub fn clock(ms: u64) -> String {
    let secs = ms / 1000;
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// `+1.2 GB`, `−300 MB`.
pub fn signed(bytes: i64, units: SizeUnits) -> String {
    let sign = match bytes {
        0 => "",
        1.. => "+",
        _ => "\u{2212}",
    };
    format!("{sign}{}", format_bytes(Some(bytes.unsigned_abs()), units))
}

pub fn changed(change: &Change, units: SizeUnits) -> String {
    signed(change.delta(), units)
}

/// Unknown is a dash, never a nought.
pub fn figure(n: Option<u64>) -> String {
    n.map_or_else(|| "\u{2014}".to_owned(), grouped)
}

pub fn day(ms: Option<i64>) -> String {
    ms.and_then(|ms| u64::try_from(ms).ok()).and_then(format_local_date).unwrap_or_else(|| "\u{2014}".to_owned())
}

pub fn moment(ms: Option<i64>) -> String {
    ms.and_then(|ms| u64::try_from(ms).ok()).and_then(format_short_date_time).unwrap_or_else(|| "\u{2014}".to_owned())
}
