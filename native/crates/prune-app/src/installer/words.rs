//! What the page and the screen reader both say.
use prune_core::i18n::FluentValue;

use super::state::{Fold, Installer, Kind, Row, Status};
use crate::disk_map::Ctx;

fn counted(c: &Ctx, key: &str, count: usize) -> String {
    c.ta(key, &[("count", FluentValue::from(count))])
}

/// Where the list stands.
pub fn news(s: &Installer, c: &Ctx) -> String {
    if s.winget == Some(false) {
        return c.t("installer.noWinget");
    }
    let [searching, none, found] = match s.kind {
        Kind::Install => ["installer.searching", "installer.none", "installer.found"],
        Kind::Update => ["updates.checking", "updates.none", "updates.found"],
    };
    if s.searching {
        return c.t(searching);
    }
    match (s.answered, s.rows.len()) {
        (false, _) => String::new(),
        (true, 0) => c.t(none),
        (true, n) => counted(c, found, n),
    }
}

/// The button under a long group.
pub fn fold(fold: Fold, c: &Ctx) -> String {
    match fold.open {
        true => c.t("junkFiles.group.showFewer"),
        false => c.ta("junkFiles.group.showAll", &[("n", FluentValue::from(fold.total))]),
    }
}

/// The main button.
pub fn install(s: &Installer, c: &Ctx) -> String {
    let key = match s.kind {
        Kind::Install => "installer.install",
        Kind::Update => "updates.update",
    };
    counted(c, key, s.chosen())
}

pub fn ask(s: &Installer, c: &Ctx) -> String {
    let key = match s.kind {
        Kind::Install => "installer.ask",
        Kind::Update => "updates.ask",
    };
    counted(c, key, s.chosen())
}

/// Publisher and version, as far as they are known; or what is installed and
/// what would replace it.
pub fn facts(row: &Row, c: &Ctx) -> String {
    if let Some(from) = &row.from {
        return format!("{from} \u{2192} {}", row.version());
    }
    let Some(details) = &row.details else { return c.t("installer.checking") };
    let publisher = details.publisher.clone().unwrap_or_else(|| c.t("installer.noPublisher"));
    match row.version() {
        "" => publisher,
        version => format!("{publisher} \u{b7} {version}"),
    }
}

/// What happened to it, where something did.
pub fn status(row: &Row, c: &Ctx) -> Option<String> {
    let update = row.from.is_some();
    let said = |install: &str, newer: &str| c.t(if update { newer } else { install });
    Some(match &row.status {
        Status::Idle => return None,
        Status::Waiting => c.t("installer.waiting"),
        Status::Installing => said("installer.installing", "updates.updating"),
        Status::Installed => said("installer.installed", "updates.updated"),
        Status::Already => said("installer.already", "updates.current"),
        Status::Failed(why) => c.ta("installer.failed", &[("error", FluentValue::from(why.clone()))]),
    })
}
