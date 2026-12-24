//! The `winreg` action: remove registry keys, or single values inside a key (3.x
//! `cleanerActions/winreg.js`).
//!
//! Not a raw delete: every target goes through Quarantine, which exports the key
//! to a `.reg` file in the batch **before** deleting it (for a value it exports
//! the whole containing key, then deletes just that value), and restoring the
//! batch re-imports it. It is the path an uninstall's own leftover registry
//! removal already uses, called from a second place.
//!
//! All of a rule's registry targets go through **one** batch, not one per key: a
//! rule with eleven keys is one Quarantine entry, like a delete action's files.
//! Targets that are not there are dropped up front, and if none are, no batch is
//! made at all.
//!
//! There are no `guards` here: the excluded folders and file types and the recent
//! window are filesystem ideas a registry key has no equivalent of (no
//! extension, no modified time), and nothing is "deleted outright" or sent to the
//! Recycle Bin: this action is always quarantined. A key the Quarantine refuses
//! (a protected whole key) lands in `skipped`, not an error: the same "nothing to
//! clean" posture an absent cache folder gets.
use std::collections::HashSet;

use super::ActionResult;
use crate::clean::guards::Held;
use crate::removal::model::RegistryTarget;
use crate::removal::quarantine::{QuarantineOptions, Store};
use crate::removal::regexe::key_has_value;

/// A key (already expanded), or one value inside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegTarget {
    pub key: String,
    pub value: Option<String>,
}

/// Whether the key, or the one value, is there.
pub fn scan_present(key: &str, value: Option<&str>) -> bool {
    key_has_value(key, value)
}

/// Drops targets that would be redundant or would break each other: exact
/// duplicates (case-insensitive key and value, as the registry is), and anything
/// at or below a whole-key target in the same list, whatever the order. A
/// whole-key parent's `.reg` export already contains its descendants, and once
/// the parent is deleted a child's own export fails, which would be misreported
/// as "protected or could not be removed" and undercount the removals. A value
/// target in a key that is *not* itself a whole-key target is unaffected.
///
/// 3.x drops what is *below* a whole-key target but not a value in that very
/// key, which fails the same way; this drops it too.
fn drop_overlapping(targets: Vec<RegTarget>) -> Vec<RegTarget> {
    let whole: Vec<String> = targets.iter().filter(|t| t.value.is_none()).map(|t| t.key.to_lowercase()).collect();
    let mut seen = HashSet::new();
    let mut kept = Vec::new();
    for target in targets {
        let key = target.key.to_lowercase();
        let value = target.value.as_ref().map(|v| v.to_lowercase());
        let id = format!("{key}|{}|{}", value.clone().unwrap_or_default(), if value.is_some() { 'v' } else { 'k' });
        if !seen.insert(id) {
            continue;
        }
        let below_a_whole_key = whole.iter().any(|parent| key.starts_with(&format!("{parent}\\")));
        let in_a_whole_key = target.value.is_some() && whole.contains(&key);
        if below_a_whole_key || in_a_whole_key {
            continue;
        }
        kept.push(target);
    }
    kept
}

fn describe(target: &RegistryTarget) -> String {
    match target {
        RegistryTarget::Key(path) => path.clone(),
        RegistryTarget::Value { path, value_name } => format!("{path} [{value_name}]"),
    }
}

/// Removes every registry target of one rule through one Quarantine batch.
/// `registry_keys_removed` counts keys and values alike, read off how many
/// targets Quarantine actually recorded as removed (a dropped overlapping target
/// is not counted).
pub fn execute_all(targets: &[RegTarget], rule_name: &str, store: &Store) -> ActionResult {
    let found: Vec<RegTarget> = targets.iter().filter(|t| scan_present(&t.key, t.value.as_deref())).cloned().collect();
    let present = drop_overlapping(found);
    if present.is_empty() {
        return ActionResult::default();
    }
    let keys: Vec<RegistryTarget> = present
        .into_iter()
        .map(|t| match t.value {
            Some(value_name) => RegistryTarget::Value { path: t.key, value_name },
            None => RegistryTarget::Key(t.key),
        })
        .collect();
    let manifest =
        store.quarantine_and_delete(&format!("Deep Clean: {rule_name}"), &[], &keys, &QuarantineOptions::default());
    ActionResult {
        registry_keys_removed: manifest.registry_keys.len() as u64,
        quarantine_batch: Some(manifest.batch_dir.clone()),
        skipped: manifest
            .failed_registry_keys
            .iter()
            .map(|t| Held { path: describe(t), reason: "protected or could not be removed".to_owned() })
            .collect(),
        ..ActionResult::default()
    }
}
