//! "Custom locations": files, folders and patterns the person adds in Settings
//! (3.x `lib/customLocations.js`). They appear in Deep Clean as one rule of
//! their own, never ticked by default.
//!
//! Nobody curated these paths, so there are two lines of defence, and this is the
//! first: what may be saved at all. The second is at scan and clean, where the
//! rule's `user_defined` delete keeps every file out of the protected places.
use std::collections::HashSet;

use serde_json::Value;

use super::expand::expand_path;
use super::path_guard::PathGuard;
use super::rules::{Action, Rule};

pub const CUSTOM_RULE_ID: &str = "custom_locations";
pub const MAX_CUSTOM_LOCATIONS: usize = 100;
const MAX_LENGTH: usize = 500;

/// Why a location cannot be added. The screen says it from [`LocationRefusal::code`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LocationRefusal {
    Empty,
    Long,
    Climb,
    Relative,
    Protected,
    Wildcard,
}

impl LocationRefusal {
    pub fn code(self) -> &'static str {
        match self {
            LocationRefusal::Empty => "empty",
            LocationRefusal::Long => "long",
            LocationRefusal::Climb => "climb",
            LocationRefusal::Relative => "relative",
            LocationRefusal::Protected => "protected",
            LocationRefusal::Wildcard => "wildcard",
        }
    }
}

/// One spelling for a path: trimmed, backslashes, no trailing separator.
pub fn tidy(raw: &str) -> String {
    let path = raw.trim().replace('/', r"\");
    let trimmed = path.trim_end_matches('\\');
    // A string of nothing but separators keeps its first.
    if trimmed.is_empty() && !path.is_empty() { r"\".to_owned() } else { trimmed.to_owned() }
}

fn has_drive(path: &str) -> bool {
    let b = path.as_bytes();
    b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':'
}

/// Whether a `*` sits so near the top that it matches a drive's worth.
pub fn wildcard_too_high(expanded: &str) -> bool {
    expanded.split('\\').filter(|s| !s.is_empty()).position(|s| s.contains('*')).is_some_and(|i| i < 3)
}

/// The tidied path, or why it cannot be added.
pub fn validate(raw: &str) -> Result<String, LocationRefusal> {
    validate_with(raw, &expand_path, &PathGuard::from_env())
}

pub fn validate_with(raw: &str, expand: &dyn Fn(&str) -> String, guard: &PathGuard) -> Result<String, LocationRefusal> {
    if raw.trim().is_empty() {
        return Err(LocationRefusal::Empty);
    }
    let path = tidy(raw);
    if path.encode_utf16().count() > MAX_LENGTH {
        return Err(LocationRefusal::Long);
    }
    if path.contains("..") {
        return Err(LocationRefusal::Climb);
    }
    // A drive, a share, a %VARIABLE% or ~: never something relative to wherever
    // this process happens to be.
    if !(has_drive(&path) || path.starts_with('%') || path.starts_with('~') || path.starts_with(r"\\")) {
        return Err(LocationRefusal::Relative);
    }
    let expanded = expand(&path);
    let share = expanded.starts_with(r"\\") && !expanded[2..].is_empty() && !expanded[2..].starts_with('\\');
    if !(has_drive(&expanded) || share) {
        return Err(LocationRefusal::Relative);
    }
    if guard.reason(&expanded).is_some() {
        return Err(LocationRefusal::Protected);
    }
    if wildcard_too_high(&expanded) {
        return Err(LocationRefusal::Wildcard);
    }
    Ok(path)
}

/// The saved list: valid entries only, in order, without duplicates, capped.
/// Anything that is not a list is empty.
pub fn normalize(value: Option<&Value>) -> Vec<String> {
    normalize_with(value, &expand_path, &PathGuard::from_env())
}

pub fn normalize_with(value: Option<&Value>, expand: &dyn Fn(&str) -> String, guard: &PathGuard) -> Vec<String> {
    let Some(Value::Array(list)) = value else { return Vec::new() };
    let mut seen = HashSet::new();
    list.iter()
        .filter_map(Value::as_str)
        .filter_map(|raw| validate_with(raw, expand, guard).ok())
        .filter(|path| seen.insert(path.to_lowercase()))
        .take(MAX_CUSTOM_LOCATIONS)
        .collect()
}

/// The rule that stands for the list, or `None` when it is empty.
pub fn rule(locations: &[String]) -> Option<Rule> {
    if locations.is_empty() {
        return None;
    }
    Some(Rule {
        id: CUSTOM_RULE_ID.into(),
        category: "Custom".into(),
        name: "Custom locations".into(),
        description: "Files and folders you added yourself in Settings.".into(),
        is_safe: false,
        recommended: false,
        risky: false,
        confirm_every_time: false,
        requires_program: None,
        actions: vec![Action::Delete {
            paths: locations.to_vec(),
            exclude_names: Vec::new(),
            files_only: false,
            user_defined: true,
        }],
        user_defined: true,
        imported: false,
    })
}
