//! What the Quarantine screen says, for the page and for a screen reader alike.
use prune_core::i18n::{FluentValue, count};
use prune_core::programs::view::format_short_date_time;
use prune_core::removal::backups::{Backup, RestoreFailure};
use prune_core::removal::limits::quarantine_totals;
use prune_core::removal::model::Destination;
use prune_core::removal::quarantine::Manifest;
use prune_core::settings::Settings;
use serde_json::Value;

use super::state::{Outcome, Quarantine, Tab, Work};
use crate::deep_clean::state::{Mode, saved_mode};
use crate::disk_map::Ctx;

const DASH: &str = "\u{2014}";

/// The settings this screen speaks of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rules {
    pub max_bytes: Option<u64>,
    /// What Deep Clean removes comes here.
    pub cleans_land: bool,
    /// And so do an uninstall's leftovers.
    pub uninstalls_land: bool,
}

impl Rules {
    pub fn from_settings(settings: &Settings) -> Rules {
        let options = prune_core::uninstall::options::from_settings(settings);
        Rules {
            max_bytes: options.max_bytes,
            cleans_land: saved_mode(settings) == Mode::Quarantine,
            uninstalls_land: options.destination == Destination::Quarantine,
        }
    }
}

pub fn tab(tab: Tab, c: &Ctx) -> String {
    c.t(match tab {
        Tab::Quarantine => "nav.quarantine",
        Tab::Backups => "uninstallerV3.backups.tab",
        Tab::History => "uninstallerV3.history.tab",
    })
}

pub fn date(ms: Option<u64>) -> String {
    ms.filter(|ms| *ms > 0).and_then(format_short_date_time).unwrap_or_else(|| DASH.into())
}

/* ----------------------------------------------------------- quarantine */

/// How much is held, and how many batches of it nobody measured.
pub fn summary(q: &Quarantine, rules: Rules, c: &Ctx) -> (String, Option<String>) {
    let totals = quarantine_totals(q.batches.rows());
    let mut args = vec![
        ("count", count(totals.batch_count)),
        ("total", FluentValue::from(c.size(totals.total_bytes))),
        ("atLeast", FluentValue::from(if totals.exact { "false" } else { "true" })),
    ];
    let held = match rules.max_bytes {
        Some(max) => {
            args.push(("max", FluentValue::from(c.size(max))));
            c.ta("quarantine.summary.withLimit", &args)
        }
        None => c.ta("quarantine.summary.phrase", &args),
    };
    let unknown = totals.unknown_size_count;
    let rest = (unknown > 0).then(|| c.ta("quarantine.summary.unmeasuredSuffix", &[("count", count(unknown))]));
    (held, rest)
}

pub fn over_cap(q: &Quarantine, rules: Rules, c: &Ctx) -> Option<String> {
    let max = rules.max_bytes?;
    let over = quarantine_totals(q.batches.rows()).total_bytes > max;
    over.then(|| c.ta("quarantine.overCapWarning", &[("max", FluentValue::from(c.size(max)))]))
}

/// What still comes here, by the settings as they are: a promise that everything
/// can be brought back is only made while it is kept.
pub fn empty_body(rules: Rules, c: &Ctx) -> String {
    c.t(match (rules.cleans_land, rules.uninstalls_land) {
        (true, true) => "quarantine.empty.bodyBoth",
        (true, false) => "quarantine.empty.bodyDeepCleanOnly",
        (false, true) => "quarantine.empty.bodyUninstallOnly",
        (false, false) => "quarantine.empty.bodyNeither",
    })
}

pub fn load_error(why: &str, c: &Ctx) -> String {
    c.ta("quarantine.loadError", &[("error", FluentValue::from(why.to_owned()))])
}

pub fn restored(q: &Quarantine, c: &Ctx) -> Option<String> {
    let name = q.restored.clone()?;
    Some(c.ta("quarantine.restored", &[("name", FluentValue::from(name))]))
}

pub fn batch_line(batch: &Manifest, c: &Ctx) -> String {
    let size = batch.total_size_bytes.map_or_else(|| DASH.into(), |bytes| c.size(bytes));
    format!("{} \u{b7} {size}", date(batch.created_at))
}

pub fn empty_word(q: &Quarantine, c: &Ctx) -> String {
    if q.emptying {
        c.t("quarantine.emptying")
    } else {
        c.ta("quarantine.deleteAll", &[("n", count(q.batches.rows().len()))])
    }
}

pub fn restore_word(work: Option<Work>, c: &Ctx) -> String {
    c.t(if work == Some(Work::Restoring) { "quarantine.restoring" } else { "quarantine.restore" })
}

pub fn delete_word(work: Option<Work>, c: &Ctx) -> String {
    c.t(if work == Some(Work::Deleting) { "quarantine.deleting" } else { "quarantine.deleteBatch" })
}

pub fn files_word(batch: &Manifest, all: bool, c: &Ctx) -> String {
    if all {
        c.t("quarantine.showFewerFiles")
    } else {
        c.ta("quarantine.showAllFiles", &[("n", count(batch.files.len()))])
    }
}

/* -------------------------------------------------------------- backups */

pub fn is_registry(backup: &Backup) -> bool {
    backup.kind == "registry"
}

pub fn backup_kind(backup: &Backup, c: &Ctx) -> String {
    c.t(if is_registry(backup) { "uninstallerV3.backups.kindRegistry" } else { "uninstallerV3.backups.kindTask" })
}

pub fn backup_line(backup: &Backup, c: &Ctx) -> String {
    let items = c.ta("uninstallerV3.backups.items", &[("n", count(backup.item_count))]);
    format!("{} \u{b7} {} \u{b7} {items}", date(Some(backup.created_at)), c.size(backup.size_bytes))
}

pub fn backups_error(why: &str, c: &Ctx) -> String {
    c.ta("uninstallerV3.backups.loadError", &[("m", FluentValue::from(why.to_owned()))])
}

pub fn backup_question(backup: &Backup, what: Work, c: &Ctx) -> String {
    c.t(match what {
        Work::Deleting => "uninstallerV3.backups.confirmDelete",
        Work::Restoring if is_registry(backup) => "uninstallerV3.backups.confirmRestoreRegistry",
        Work::Restoring => "uninstallerV3.backups.confirmRestoreTask",
    })
}

pub fn outcome(o: &Outcome, c: &Ctx) -> String {
    let args = [("n", FluentValue::from(o.name.clone())), ("c", count(o.result.restored))];
    c.ta("uninstallerV3.backups.restored", &args)
}

pub fn not_restored(o: &Outcome, c: &Ctx) -> Option<String> {
    let n = o.result.failed.len();
    (n > 0).then(|| c.ta("uninstallerV3.backups.failedHeading", &[("n", count(n))]))
}

pub fn failure(f: &RestoreFailure) -> String {
    format!("{} \u{2014} {}", f.what, f.reason)
}

/* -------------------------------------------------------------- history */

fn field<'a>(entry: &'a Value, name: &str) -> Option<&'a str> {
    entry.get(name).and_then(Value::as_str).filter(|s| !s.is_empty())
}

pub fn entry_name(entry: &Value) -> &str {
    field(entry, "programName").unwrap_or(DASH)
}

/// A number however it was written: 3.x's are JavaScript's.
fn number(entry: &Value, name: &str) -> Option<u64> {
    let n = entry.get(name)?.as_f64()?;
    (n >= 0.0).then_some(n as u64)
}

fn known(value: &str, words: &[&str], under: &str, c: &Ctx) -> String {
    // One from a newer Prune is shown as it is written.
    if words.contains(&value) { c.t(&format!("{under}.{value}")) } else { value.to_owned() }
}

fn kind(entry: &Value, c: &Ctx) -> String {
    const KINDS: [&str; 7] = ["uninstall", "forced", "store", "batch", "chocolatey", "feature", "update"];
    known(field(entry, "kind").unwrap_or("uninstall"), &KINDS, "uninstallerV3.history.kind", c)
}

pub fn entry_outcome(entry: &Value, c: &Ctx) -> Option<String> {
    const OUTCOMES: [&str; 3] = ["uninstalled", "removed", "partial"];
    Some(known(field(entry, "outcome")?, &OUTCOMES, "uninstallerV3.history.outcome", c))
}

pub fn entry_line(entry: &Value) -> String {
    let when = date(number(entry, "timestamp"));
    match field(entry, "publisher") {
        Some(publisher) => format!("{when} \u{b7} {publisher}"),
        None => when,
    }
}

pub fn history_count(q: &Quarantine, c: &Ctx) -> String {
    c.ta("uninstallerV3.history.count", &[("n", count(q.history.rows().len()))])
}

pub fn history_error(why: &str, c: &Ctx) -> String {
    c.ta("uninstallerV3.history.loadError", &[("m", FluentValue::from(why.to_owned()))])
}

/// One line of an entry's details.
pub struct Detail {
    pub name: String,
    pub value: String,
    /// A folder's path.
    pub mono: bool,
}

pub fn details(entry: &Value, c: &Ctx) -> Vec<Detail> {
    const MODES: [&str; 3] = ["safe", "moderate", "advanced"];
    const PLACES: [&str; 3] = ["quarantine", "recycle", "permanent"];
    let text = |name: &str| field(entry, name).map(str::to_owned);
    let amount = |name: &str| number(entry, name).map(|n| n.to_string());
    let point = entry.get("restorePoint").filter(|p| p.is_object()).map(|p| {
        if p.get("created").and_then(Value::as_bool) == Some(true) {
            return c.t("uninstallerV3.history.restoreCreated");
        }
        let why = field(p, "reason").unwrap_or("none").to_owned();
        c.ta("uninstallerV3.history.restoreNotCreated", &[("r", FluentValue::from(why))])
    });
    let freed = number(entry, "bytesFreed").or_else(|| number(entry, "sizeBytes")).map(|n| c.size(n));
    // "Freed" only for what did not stay behind for an undo.
    let gone = field(entry, "destination") == Some("permanent");
    let size_name = if gone { "uninstallerV3.history.field.freed" } else { "applications.columns.size" };
    let place = field(entry, "destination").map(|d| known(d, &PLACES, "uninstallerV3.history.destination", c));
    let mode = field(entry, "scanMode").map(|m| known(m, &MODES, "uninstallerV3.scanMode", c));
    let rows = [
        ("applications.columns.application", text("programName"), false),
        ("applications.columns.company", text("publisher"), false),
        ("applications.columns.version", text("version"), false),
        ("uninstallerV3.history.field.date", Some(date(number(entry, "timestamp"))), false),
        ("uninstallerV3.history.field.kind", Some(kind(entry, c)), false),
        ("uninstallerV3.history.field.outcome", entry_outcome(entry, c), false),
        ("uninstallerV3.scanMode.label", mode, false),
        ("uninstallerV3.history.field.found", amount("leftoversFound"), false),
        ("uninstallerV3.history.field.removed", amount("leftoversRemoved"), false),
        (size_name, freed, false),
        ("uninstallerV3.history.field.destination", place, false),
        ("uninstallerV3.history.field.tasks", amount("tasksRemoved"), false),
        ("uninstallerV3.history.field.restorePoint", point, false),
        ("uninstallerV3.history.field.registryBackup", text("registryBackup"), true),
        ("uninstallerV3.history.field.quarantineBatch", text("quarantineBatch"), true),
    ];
    rows.map(|(key, value, mono)| Detail { name: c.t(key), value: value.unwrap_or_else(|| DASH.into()), mono }).into()
}
