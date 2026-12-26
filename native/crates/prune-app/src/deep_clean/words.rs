//! Deep Clean's words: its rules in the language on screen, and what a clean
//! came to (3.x `cleanerText.js`, `cleanResultText.js`, `lockedFiles.js`).
use prune_core::clean::actions::wipe::Pattern;
use prune_core::clean::rules::Rule;
use prune_core::i18n::{Catalog, FluentValue, count, fluent_id};
use prune_core::programs::view::format_bytes;
use prune_core::settings::SizeUnits;

use super::state::{CleanResult, DeepClean, Row};

/// The catalog's text for `key`, or `own` where it has none (the person's own
/// and imported rules are in no catalog).
fn or_own(catalog: &Catalog, key: &str, own: &str) -> String {
    if catalog.has_id(&fluent_id(key)) { catalog.t(key, &[]) } else { own.to_owned() }
}

/// The one rule made of the paths added in Settings.
fn is_custom(rule: &Rule) -> bool {
    rule.user_defined && !rule.imported
}

pub fn rule_name(catalog: &Catalog, rule: &Rule) -> String {
    if is_custom(rule) {
        return catalog.t("deepCleanV3.custom.ruleName", &[]);
    }
    or_own(catalog, &format!("cleaner.rules.{}.name", rule.id), &rule.name)
}

pub fn rule_description(catalog: &Catalog, rule: &Rule) -> String {
    if is_custom(rule) {
        return catalog.t("deepCleanV3.custom.ruleDescription", &[]);
    }
    or_own(catalog, &format!("cleaner.rules.{}.description", rule.id), &rule.description)
}

pub fn category_name(catalog: &Catalog, category: &str) -> String {
    if category == "Custom" {
        return catalog.t("deepCleanV3.custom.category", &[]);
    }
    or_own(catalog, &format!("cleaner.categories.{category}"), category)
}

/// The filter looks at the words on screen and at the English ones, so a name
/// someone read in a guide still finds its rule. `needle` is lower case.
pub fn rule_matches(catalog: &Catalog, rule: &Rule, needle: &str) -> bool {
    [rule_name(catalog, rule), rule.name.clone(), rule_description(catalog, rule), rule.description.clone()]
        .join(" ")
        .to_lowercase()
        .contains(needle)
}

pub fn category_matches(catalog: &Catalog, category: &str, needle: &str) -> bool {
    format!("{} {category}", category_name(catalog, category)).to_lowercase().contains(needle)
}

/// What a clean came to, one sentence per fact. Freed and moved are never one
/// number: what was moved is still on the drive.
pub fn result_sentences(catalog: &Catalog, result: &CleanResult, units: SizeUnits) -> Vec<String> {
    let size = |bytes: u64| format_bytes(Some(bytes), units);
    let formatted = |key: &str, bytes: u64| catalog.t(key, &[("formatted", FluentValue::from(size(bytes)))]);
    let mut out = Vec::new();
    let wiped = result.results.iter().find_map(|r| r.wiped.as_ref());
    // A wipe frees nothing, so "Freed 0 B" beside it would only mislead.
    if result.freed_bytes > 0 || (result.moved_bytes == 0 && wiped.is_none()) {
        out.push(formatted("deepClean.resultFreed", result.freed_bytes));
    }
    if let Some(w) = wiped {
        let written = FluentValue::from(size(w.bytes_written));
        out.push(if w.pattern == Pattern::Random {
            let key = if w.reason.is_some() {
                "deepCleanV3.wipe.resultRandomStopped"
            } else {
                "deepCleanV3.wipe.resultRandom"
            };
            catalog.t(key, &[("a", written), ("b", count(w.passes as usize))])
        } else {
            let key = if w.reason.is_some() { "deepClean.resultWipeStopped" } else { "deepClean.resultWiped" };
            catalog.t(key, &[("size", written)])
        });
    }
    if result.moved_bytes > 0 {
        let key = if result.moved_to_recycle_bin() { "deepClean.resultRecycled" } else { "deepClean.resultMoved" };
        out.push(formatted(key, result.moved_bytes));
    }
    // Still on the drive, so neither freed nor skipped.
    let scheduled: u64 = result.results.iter().filter_map(|r| r.scheduled_for_restart).sum();
    if scheduled > 0 {
        out.push(catalog.t("deepCleanV3.locked.scheduled", &[("a", count(scheduled as usize))]));
    }
    out
}

/// The sentences as one text, each ended.
pub fn result_text(catalog: &Catalog, result: &CleanResult, units: SizeUnits) -> String {
    let ended = |s: String| if s.ends_with(['.', '!', '?']) { s } else { format!("{s}.") };
    result_sentences(catalog, result, units).into_iter().map(ended).collect::<Vec<_>>().join(" ")
}

/// The files a clean left because a program had them open (or Windows refused).
/// A guard's "too recent" or "excluded" is a choice, not a locked file.
pub fn locked_files(result: &CleanResult) -> Vec<&str> {
    const LOCKED: [&str; 7] = ["lock", "access", "denied", "in use", "eperm", "ebusy", "permission"];
    let held = result.results.iter().flat_map(|r| &r.skipped);
    held.filter(|h| {
        let reason = h.reason.to_lowercase();
        // One with no reason is counted: saying too much is better than hiding a failure.
        !h.path.is_empty() && (reason.is_empty() || LOCKED.iter().any(|w| reason.contains(w)))
    })
    .map(|h| h.path.as_str())
    .collect()
}

/// How far the running clean is and how long it has left, and the rule it is on.
pub fn cleaning(s: &DeepClean, catalog: &Catalog) -> (String, Option<String>) {
    let percent = FluentValue::from(s.cleaned_percent());
    let far = match s.time_left_ms() {
        Some(ms) => {
            let time = FluentValue::from(crate::disk_map::words::duration(catalog, ms));
            catalog.t("deepClean.progress.left", &[("percent", percent), ("time", time)])
        }
        None => catalog.t("deepClean.progress.done", &[("percent", percent)]),
    };
    // What is under way says so itself; between rules, the next one not done.
    let under_way = s.clean.progress.as_ref().map(|(id, _)| id.as_str());
    let done: std::collections::HashSet<&str> = s.clean.log.iter().map(|r| r.id.as_str()).collect();
    let waiting = |row: &&Row| {
        s.receipt.as_ref().is_some_and(|taken| taken.contains(&row.rule.id)) && !done.contains(row.rule.id.as_str())
    };
    let row = match under_way {
        Some(id) => s.rows().find(|r| r.rule.id == id),
        None => s.rows().find(waiting),
    };
    let on =
        row.map(|r| format!("{} \u{b7} {}", category_name(catalog, &r.rule.category), rule_name(catalog, &r.rule)));
    (far, on)
}
