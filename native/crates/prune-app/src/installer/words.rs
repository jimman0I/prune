//! What the page and the screen reader both say.
use prune_core::i18n::FluentValue;

use super::state::{Installer, Row, Status};
use crate::disk_map::Ctx;

fn counted(c: &Ctx, key: &str, count: usize) -> String {
    c.ta(key, &[("count", FluentValue::from(count))])
}

/// Where the list stands.
pub fn news(s: &Installer, c: &Ctx) -> String {
    if s.winget == Some(false) {
        return c.t("installer.noWinget");
    }
    if s.searching {
        return c.t("installer.searching");
    }
    match (s.answered, s.rows.len()) {
        (false, _) => String::new(),
        (true, 0) => c.t("installer.none"),
        (true, n) => counted(c, "installer.found", n),
    }
}

pub fn install(s: &Installer, c: &Ctx) -> String {
    counted(c, "installer.install", s.chosen())
}

pub fn ask(s: &Installer, c: &Ctx) -> String {
    counted(c, "installer.ask", s.chosen())
}

/// Publisher and version, as far as they are known.
pub fn facts(row: &Row, c: &Ctx) -> String {
    let Some(details) = &row.details else { return c.t("installer.checking") };
    let publisher = details.publisher.clone().unwrap_or_else(|| c.t("installer.noPublisher"));
    match row.version() {
        "" => publisher,
        version => format!("{publisher} \u{b7} {version}"),
    }
}

/// What happened to it, where something did.
pub fn status(row: &Row, c: &Ctx) -> Option<String> {
    Some(match &row.status {
        Status::Idle => return None,
        Status::Waiting => c.t("installer.waiting"),
        Status::Installing => c.t("installer.installing"),
        Status::Installed => c.t("installer.installed"),
        Status::Already => c.t("installer.already"),
        Status::Failed(why) => c.ta("installer.failed", &[("error", FluentValue::from(why.clone()))]),
    })
}
