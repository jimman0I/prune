//! The rules that are the person's rather than Prune's: Custom locations, and
//! every imported cleaner file (3.x `lib/userRules.js`).
//!
//! Imported cleaners are one JSON file each beside the settings, in 3.x's shape,
//! read again on every load so an import or a removal shows on the next scan.
//! **The folder is not trusted**, although Prune wrote it: whatever is on disk, a
//! loaded rule has only `delete` actions, every one kept out of the protected
//! places, is never ticked, and has an `imp_` id that cannot shadow a built-in.
use std::collections::HashSet;
use std::io;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::cleaner_import::Imported;
use super::custom_locations;
use super::rules::{Action, Rule};
use crate::settings;

/// Far more than an import of the largest cleaner file writes.
const MAX_STORED_BYTES: u64 = 8 * 1024 * 1024;

pub fn imported_dir() -> PathBuf {
    settings::settings_path().parent().map(Path::to_path_buf).unwrap_or_default().join("imported-cleaners")
}

/// A plain id: it can never name a path.
fn is_plain_id(id: &str) -> bool {
    (1..=40).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

/// Writes, or replaces, one imported cleaner. `source` is the file's name.
pub fn save_imported_in(dir: &Path, cleaner: &Imported, source: &str, now_ms: u64) -> io::Result<()> {
    if !is_plain_id(&cleaner.id) {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "A cleaner needs a plain id to be stored."));
    }
    std::fs::create_dir_all(dir)?;
    let mut rules = serde_json::to_value(&cleaner.rules).map_err(io::Error::other)?;
    for rule in rules.as_array_mut().into_iter().flatten() {
        rule["importedFrom"] = json!(cleaner.id);
    }
    let stored = json!({
        "id": cleaner.id, "label": cleaner.label, "description": cleaner.description,
        "importedAt": now_ms, "source": source.chars().take(200).collect::<String>(),
        "rules": rules, "report": cleaner.report,
    });
    let file = dir.join(format!("{}.json", cleaner.id));
    let tmp = dir.join(format!("{}.json.{}.tmp", cleaner.id, std::process::id()));
    std::fs::write(&tmp, serde_json::to_string_pretty(&stored).map_err(io::Error::other)?)?;
    std::fs::rename(&tmp, &file)
}

/// Deletes one imported cleaner. `false` when there was none, or the id is not
/// a plain one.
pub fn remove_imported_in(dir: &Path, id: &str) -> io::Result<bool> {
    if !is_plain_id(id) {
        return Ok(false);
    }
    match std::fs::remove_file(dir.join(format!("{id}.json"))) {
        Ok(()) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

/// Every stored cleaner that can be read, by file name. A broken file is skipped.
fn read_stored(dir: &Path) -> Vec<Value> {
    let Ok(listing) = std::fs::read_dir(dir) else { return Vec::new() };
    let mut files: Vec<PathBuf> = listing
        .flatten()
        .filter(|e| e.file_name().to_string_lossy().ends_with(".json"))
        .filter(|e| e.metadata().is_ok_and(|m| m.is_file() && m.len() <= MAX_STORED_BYTES))
        .map(|e| e.path())
        .collect();
    files.sort();
    files
        .iter()
        .filter_map(|f| serde_json::from_str::<Value>(&std::fs::read_to_string(f).ok()?).ok())
        .filter(|v| v["id"].as_str().is_some_and(is_plain_id) && v["rules"].is_array())
        .collect()
}

/// One imported cleaner, for the Settings list.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportedEntry {
    pub id: String,
    pub label: String,
    pub source: String,
    pub imported_at: u64,
    pub rule_count: usize,
    pub report: Option<super::cleaner_import::Report>,
}

pub fn list_imported_in(dir: &Path) -> Vec<ImportedEntry> {
    read_stored(dir)
        .into_iter()
        .map(|data| {
            let id = data["id"].as_str().unwrap_or_default().to_owned();
            ImportedEntry {
                label: data["label"].as_str().map_or_else(|| id.clone(), str::to_owned),
                source: data["source"].as_str().unwrap_or_default().to_owned(),
                imported_at: data["importedAt"].as_u64().unwrap_or(0),
                rule_count: data["rules"].as_array().map_or(0, Vec::len),
                report: serde_json::from_value(data["report"].clone()).ok(),
                id,
            }
        })
        .collect()
}

/// A stored rule made safe, or `None` when nothing usable is left.
fn sanitize(rule: &Value) -> Option<Rule> {
    let id = rule["id"].as_str().filter(|id| id.starts_with("imp_"))?;
    let actions: Vec<Action> = rule["actions"]
        .as_array()?
        .iter()
        .filter(|a| a["type"] == "delete")
        .filter_map(|a| {
            let paths: Vec<String> = a["paths"]
                .as_array()?
                .iter()
                .filter_map(Value::as_str)
                .filter(|p| !p.trim().is_empty())
                .map(str::to_owned)
                .collect();
            (!paths.is_empty()).then(|| Action::Delete {
                paths,
                exclude_names: Vec::new(),
                files_only: a["filesOnly"] == true,
                user_defined: true,
            })
        })
        .collect();
    if actions.is_empty() {
        return None;
    }
    let text = |key: &str, or: &str| rule[key].as_str().unwrap_or(or).to_owned();
    Some(Rule {
        id: id.to_owned(),
        category: text("category", "Imported"),
        name: text("name", id),
        description: text("description", ""),
        is_safe: false,
        recommended: false,
        risky: rule["risky"] == true,
        confirm_every_time: false,
        requires_program: None,
        actions,
        user_defined: false,
        imported: true,
    })
}

/// The Custom locations rule first, then every imported rule. `locations` is the
/// saved `customLocations` value.
pub fn user_rules(locations: Option<&Value>, dir: &Path) -> Vec<Rule> {
    let mut rules: Vec<Rule> = custom_locations::rule(&custom_locations::normalize(locations)).into_iter().collect();
    let mut taken: HashSet<String> = rules.iter().map(|r| r.id.clone()).collect();
    for data in read_stored(dir) {
        for rule in data["rules"].as_array().into_iter().flatten().filter_map(sanitize) {
            if taken.insert(rule.id.clone()) {
                rules.push(rule);
            }
        }
    }
    rules
}

/// [`user_rules`] from this machine's settings and folder.
pub fn load_user_rules() -> Vec<Rule> {
    let saved = settings::load(&settings::settings_path());
    user_rules(saved.rest.get("customLocations"), &imported_dir())
}
