//! The report in words: what the screen shows is what a shared copy says.
use prune_core::programs::view::format_bytes;
use prune_core::storage_report::{Page, Section, hide_name};
use prune_core::storage_watch::date;

use super::Sheet;
use crate::disk_map::Ctx;

pub(crate) fn page(s: &Sheet, c: &Ctx) -> Option<Page> {
    let report = s.report.as_ref()?;
    let size = |bytes: u64| format_bytes(Some(bytes), c.units);
    let path = |p: &str| if s.hide { hide_name(p, s.home.as_deref()) } else { p.to_owned() };
    let section = |title: String, rows: Vec<String>, none: &str| Section {
        title,
        rows: if rows.is_empty() { vec![c.t(none)] } else { rows },
    };

    let drives = report.drives.iter().map(|(drive, held)| {
        let args =
            [("drive", drive.clone().into()), ("free", size(held.free).into()), ("total", size(held.total).into())];
        c.ta("storageReport.drive", &args)
    });
    let biggest = report.biggest.iter().map(|(p, bytes)| format!("{} \u{2014} {}", path(p), size(*bytes)));
    let grew = report
        .grew
        .iter()
        .map(|(p, before, after)| format!("{}: {} \u{2192} {}", path(p), size(*before), size(*after)));
    let (grew_title, grew_none) = match report.since {
        Some(day) => (c.ta("storageReport.grew", &[("date", date(day).into())]), "storageReport.nothingGrew"),
        None => (c.t("storageReport.grewTitle"), "storageReport.noHistory"),
    };
    let safe = (report.safe_places > 0).then(|| {
        let args = [("size", size(report.safe_bytes).into()), ("count", report.safe_places.to_string().into())];
        c.ta("storageReport.clearable", &args)
    });

    Some(Page {
        title: c.ta("storageReport.title", &[("date", date(report.day).into())]),
        sections: vec![
            section(c.t("storageReport.drives"), drives.collect(), "storageReport.nothing"),
            section(
                c.ta("storageReport.biggest", &[("folder", path(&report.root).into())]),
                biggest.collect(),
                "storageReport.nothing",
            ),
            section(grew_title, grew.collect(), grew_none),
            section(c.t("storageReport.clear"), safe.into_iter().collect(), "storageReport.nothingToClear"),
        ],
    })
}
