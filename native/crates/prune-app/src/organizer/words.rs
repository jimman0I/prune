//! What the page and the screen reader both say.
use prune_core::i18n::FluentValue;
use prune_core::organizer::{MOST, Refusal};

use super::state::{Organizer, Problem, Row};
use crate::disk_map::Ctx;

fn count(c: &Ctx, key: &str, n: usize) -> String {
    c.ta(key, &[("count", FluentValue::from(n))])
}

/// What happened or is happening; else how many files there are to sort.
pub fn news(s: &Organizer, c: &Ctx) -> String {
    if s.busy {
        return c.t("organizer.working");
    }
    match &s.problem {
        Some(Problem::Refused(why)) => {
            return c.t(match why {
                Refusal::NotAFolder => "organizer.notAFolder",
                Refusal::System => "organizer.system",
                Refusal::Cloud => "organizer.cloud",
                Refusal::NotCloud => "organizer.cloudNot",
                Refusal::Untried => "organizer.cloudUnchecked",
                Refusal::Project => "organizer.project",
            });
        }
        Some(Problem::Failed(why)) => return c.ta("organizer.failed", &[("error", FluentValue::from(why.clone()))]),
        None => {}
    }
    if let Some((undo, done)) = &s.last {
        let key = if *undo { "organizer.restored" } else { "organizer.moved" };
        let mut out = count(c, key, done.moved);
        if !done.failed.is_empty() {
            out = format!("{out} \u{b7} {}", count(c, "organizer.stayed", done.failed.len()));
        }
        return out;
    }
    match s.rows.len() {
        0 => c.t("organizer.nothing"),
        MOST => count(c, "organizer.first", MOST),
        n => count(c, "organizer.count", n),
    }
}

pub fn root(s: &Organizer) -> String {
    s.root.as_ref().map(|r| r.display().to_string()).unwrap_or_default()
}

pub fn row(row: &Row) -> String {
    format!("{} \u{2192} {}", row.name, row.folder)
}

pub fn apply(s: &Organizer, c: &Ctx) -> String {
    count(c, "organizer.move", s.chosen())
}

pub fn ask(s: &Organizer, c: &Ctx) -> String {
    count(c, "organizer.ask", s.chosen())
}

/// "Screenshots", or ".pdf".
pub fn learned(key: &str, folder: &str, c: &Ctx) -> String {
    let what = match key {
        "screenshots" => c.t("organizer.folder.screenshots"),
        "invoices" => c.t("organizer.folder.invoices"),
        ext => format!(".{ext}"),
    };
    format!("{what} \u{2192} {folder}")
}
