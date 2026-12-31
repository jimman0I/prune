//! What the page and the screen reader both say.
use prune_core::i18n::FluentValue;
use prune_core::shortcuts::{Broken, Place};

use super::state::BrokenLinks;
use crate::disk_map::Ctx;

pub fn place(link: &Broken, c: &Ctx) -> String {
    c.t(match link.place {
        Place::Desktop => "brokenShortcuts.desktop",
        Place::StartMenu => "brokenShortcuts.startMenu",
        Place::Taskbar => "brokenShortcuts.taskbar",
    })
}

/// What stands where the list would, while there is no list; else how many.
pub fn news(s: &BrokenLinks, c: &Ctx) -> String {
    if let Some(why) = &s.error {
        return c.ta("brokenShortcuts.error", &[("error", FluentValue::from(why.clone()))]);
    }
    if s.found.is_none() {
        return c.t("brokenShortcuts.loading");
    }
    match s.shown().len() {
        0 => c.t("brokenShortcuts.none"),
        n => c.ta("brokenShortcuts.found", &[("count", FluentValue::from(n))]),
    }
}

pub fn ignored(s: &BrokenLinks, c: &Ctx) -> Option<String> {
    let n = s.ignored_found().len();
    (n > 0).then(|| c.ta("brokenShortcuts.showIgnored", &[("count", FluentValue::from(n))]))
}

/// The word that removes, with how many are ticked.
pub fn remove_ticked(s: &BrokenLinks, c: &Ctx) -> String {
    format!("{} ({})", c.t("startup.remove.button"), s.chosen())
}
