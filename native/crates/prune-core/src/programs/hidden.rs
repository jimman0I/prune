//! Programs the person hid from the Applications list, by a key that
//! survives the next read of the registry (`frontend/src/lib/hiddenPrograms.js`,
//! `normalizeHiddenPrograms` in `settings.js`). Stored in the `hiddenPrograms`
//! setting. Hiding itself is 2c; reading the list is part of showing one.
//!
//! The row's `id` is not that key. A registry program's id is the subkey's bare
//! name, which is not unique across the hives (the second "7-Zip" is
//! "7-Zip#2", and which one gets the suffix depends on read order); a Store
//! app's id carries its version, so every update would quietly unhide it.

use std::collections::HashSet;

use serde_json::Value;

use super::model::{Program, Source};

const KEY_MAX: usize = 1024;
const LIST_MAX: usize = 5000;

/// The stored list as the screen can rely on it: distinct, trimmed, non-blank
/// strings. Anything else in a hand-edited file reads as nothing hidden, which
/// shows MORE rather than less.
pub fn normalize_hidden_programs(value: Option<&Value>) -> Vec<String> {
    let Some(Value::Array(list)) = value else { return Vec::new() };
    let mut seen = HashSet::new();
    let mut keys = Vec::new();
    for entry in list {
        if keys.len() >= LIST_MAX {
            break;
        }
        let Some(key) = entry.as_str().map(str::trim).filter(|k| !k.is_empty() && k.encode_utf16().count() <= KEY_MAX)
        else {
            continue;
        };
        if seen.insert(key.to_owned()) {
            keys.push(key.to_owned());
        }
    }
    keys
}

/// In order of what is genuinely stable: a registry entry's full key path
/// (unique by construction), a Store app's package name without its version,
/// anything else's own id with the dedupe suffix taken off. Lowercased:
/// registry paths and package names are case-insensitive.
pub fn program_hide_key(program: &Program) -> Option<String> {
    if let Some(key) = program.registry_key.as_deref().map(str::trim).filter(|k| !k.is_empty()) {
        return Some(format!("reg:{}", key.to_lowercase()));
    }
    if program.source == Source::Store
        && let Some(name) = program.package_name.as_deref().map(str::trim).filter(|n| !n.is_empty())
    {
        return Some(format!("store:{}", name.to_lowercase()));
    }
    if program.id.is_empty() {
        return None;
    }
    let base = match program.id.rsplit_once('#') {
        Some((head, tail)) if !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()) => head,
        _ => &program.id,
    };
    Some(format!("id:{}", base.to_lowercase()))
}

/// The stored list with this program added (`hide`) or taken out, in
/// `withProgramHidden`'s order: the rest stay as they were, a newly hidden
/// program goes last. A program with no usable key leaves the list alone.
pub fn with_program_hidden(list: &[String], program: &Program, hide: bool) -> Vec<String> {
    let Some(key) = program_hide_key(program) else { return list.to_vec() };
    let mut rest: Vec<String> = list.iter().filter(|e| **e != key).cloned().collect();
    if hide {
        rest.push(key);
    }
    rest
}

pub fn is_program_hidden(program: &Program, hidden: &HashSet<String>) -> bool {
    program_hide_key(program).is_some_and(|k| hidden.contains(&k))
}
