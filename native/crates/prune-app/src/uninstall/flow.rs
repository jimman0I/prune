//! The uninstall dialogs' pure rules (3.x `searchTerm.js`,
//! `leftoverScanMode.js`, `leftoverTiers.js`, `mergeLeftovers.js`,
//! `undoQuarantine.js`, `historyRecord.js`, `removalCounts.js`, and
//! `UninstallModal`'s and `RemovalResult`'s helpers). Nothing here draws.
//! Selection keys are 3.x's `"<group>:<index>"` strings.
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Duration;

use prune_core::leftovers::model::{Anchors, Confidence, Group, ScanResult};
use prune_core::programs::model::Program;
use prune_core::removal::leftovers::RemovalOutcome;
use prune_core::removal::model::{RegistryTarget, TaskRef};
use serde_json::{Map, Value, json};

/// How long the real uninstaller may run before the dialog stops insisting
/// on being watched: vendor uninstallers sometimes wait on a prompt nobody
/// sees, and a dialog that can neither close nor progress would trap the
/// person in it.
pub const STALL: Duration = Duration::from_secs(30);

pub const REMOVABLE_GROUPS: [&str; 3] = ["files", "registryKeys", "scheduledTasks"];

// --------------------------------------------------------- search term

/// `\s*\([^)]*\)\s*$` removed: a trailing `(x64)`, `(64-bit)`, `(user)`.
fn strip_paren(term: &str) -> Option<&str> {
    let t = term.trim_end();
    let inner = t.strip_suffix(')')?;
    let open = inner.rfind('(')?;
    (!inner[open + 1..].contains(')')).then(|| inner[..open].trim_end())
}

/// `\s+(?:version\s+)?v?\d+(?:\.\d+)+[a-z]?\s*$` (case-insensitive) removed:
/// `1.2`, `v3.4.5`, `version 1.2`, `1.2b`.
fn strip_version(term: &str) -> Option<&str> {
    let t = term.trim_end();
    let chars: Vec<(usize, char)> = t.char_indices().collect();
    let mut i = chars.len();
    // [a-z]? after the last digit.
    if i >= 2 && chars[i - 1].1.is_ascii_alphabetic() && chars[i - 2].1.is_ascii_digit() {
        i -= 1;
    }
    let number_end = i;
    while i > 0 && (chars[i - 1].1.is_ascii_digit() || chars[i - 1].1 == '.') {
        i -= 1;
    }
    let at = |k: usize| chars.get(k).map_or(t.len(), |c| c.0);
    let number = &t[at(i)..at(number_end)];
    let parts: Vec<&str> = number.split('.').collect();
    if parts.len() < 2 || parts.iter().any(|p| p.is_empty()) {
        return None;
    }
    // v?
    if i > 0 && matches!(chars[i - 1].1, 'v' | 'V') && i > 1 && chars[i - 2].1.is_whitespace() {
        i -= 1;
    }
    // \s+ (at least one).
    let ws_end = i;
    while i > 0 && chars[i - 1].1.is_whitespace() {
        i -= 1;
    }
    if i == ws_end {
        return None;
    }
    // (?:version\s+)? needs its own \s+ in front.
    let before = &t[..at(i)];
    if before.len() >= 7 && before[before.len() - 7..].eq_ignore_ascii_case("version") {
        let rest = &before[..before.len() - 7];
        let trimmed = rest.trim_end();
        if trimmed.len() < rest.len() {
            return Some(trimmed);
        }
    }
    Some(before)
}

/// The words to search for, from a display name: trailing version numbers
/// and qualifiers go ("7-Zip 25.01 (x64)" → "7-Zip"); never an empty term.
pub fn derive_search_term(display_name: &str) -> String {
    let original = display_name.trim();
    if original.is_empty() {
        return String::new();
    }
    let mut term = original.to_owned();
    loop {
        let mut next = term.as_str();
        if let Some(t) = strip_paren(next) {
            next = t;
        }
        if let Some(t) = strip_version(next) {
            next = t;
        }
        let next = next.trim().to_owned();
        if next == term {
            break;
        }
        term = next;
    }
    if term.is_empty() { original.to_owned() } else { term }
}

// ------------------------------------------------------------- anchors

/// What the program itself says about where it lives.
pub fn anchors_for(program: &Program) -> Anchors {
    let keep = |v: &Option<String>| v.clone().filter(|s| !s.trim().is_empty());
    Anchors {
        install_location: keep(&program.install_location),
        registry_key: keep(&program.registry_key),
        display_icon: keep(&program.display_icon),
        uninstall_string: keep(&program.uninstall_string),
    }
}

// --------------------------------------------------------------- tiers

/// An item with no tier counts as likely.
pub fn tier_of(confidence: Option<Confidence>) -> Confidence {
    confidence.unwrap_or(Confidence::Likely)
}

fn confidences(scan: &ScanResult, group: &str) -> (bool, Vec<Option<Confidence>>) {
    match group {
        "files" => (scan.files.ok, scan.files.items.iter().map(|i| i.confidence).collect()),
        "registryKeys" => (scan.registry_keys.ok, scan.registry_keys.items.iter().map(|i| i.confidence).collect()),
        "scheduledTasks" => {
            (scan.scheduled_tasks.ok, scan.scheduled_tasks.items.iter().map(|i| i.confidence).collect())
        }
        _ => (false, Vec::new()),
    }
}

pub fn has_tiers(scan: &ScanResult) -> bool {
    REMOVABLE_GROUPS.iter().any(|g| confidences(scan, g).1.iter().any(Option::is_some))
}

/// Ticked to begin with: certain and likely items, never possible ones;
/// nothing in a group that failed.
pub fn preselect_keys_in(scan: &ScanResult, groups: &[&str]) -> BTreeSet<String> {
    let mut keys = BTreeSet::new();
    for group in groups {
        let (ok, tiers) = confidences(scan, group);
        if !ok {
            continue;
        }
        for (i, c) in tiers.into_iter().enumerate() {
            if tier_of(c) != Confidence::Possible {
                keys.insert(format!("{group}:{i}"));
            }
        }
    }
    keys
}

pub fn preselect_keys(scan: &ScanResult) -> BTreeSet<String> {
    preselect_keys_in(scan, &REMOVABLE_GROUPS)
}

/// What the scan held back, all groups together.
pub fn protected_count(scan: &ScanResult) -> usize {
    [scan.files.protected, scan.registry_keys.protected, scan.scheduled_tasks.protected].into_iter().flatten().sum()
}

// --------------------------------------------------------------- merge

fn rank(c: Option<Confidence>) -> usize {
    match c {
        Some(Confidence::Certain) => 0,
        Some(Confidence::Likely) => 1,
        Some(Confidence::Possible) => 2,
        None => usize::MAX,
    }
}

/// One group across several scans. An item found twice is listed once, with
/// the surer tier and the first program's label. Identified by everything
/// that names it: 3.x keyed on the path alone, which folded every value of
/// one key, and every task of one folder, into a single row.
fn merge_group<T: Clone>(
    name: &str,
    sources: &[(&str, &Group<T>)],
    identity: impl Fn(&T) -> String,
    confidence: impl Fn(&T) -> Option<Confidence>,
    set_confidence: impl Fn(&mut T, Option<Confidence>),
    owners: &mut BTreeMap<String, String>,
) -> Group<T> {
    let mut out = Group::empty();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let mut withheld = 0;
    for (program, group) in sources {
        if !group.ok {
            out.ok = false;
        }
        withheld += group.protected.unwrap_or(0);
        out.truncated |= group.truncated;
        for item in &group.items {
            let key = identity(item).to_lowercase();
            if let Some(&at) = seen.get(&key).filter(|_| !key.is_empty()) {
                if rank(confidence(item)) < rank(confidence(&out.items[at])) {
                    set_confidence(&mut out.items[at], confidence(item));
                }
                continue;
            }
            if !key.is_empty() {
                seen.insert(key, out.items.len());
            }
            owners.insert(format!("{name}:{}", out.items.len()), (*program).to_owned());
            out.items.push(item.clone());
        }
    }
    out.protected = (withheld > 0).then_some(withheld);
    out
}

/// Every program's findings as one reviewable set, and which program each
/// row came from (by selection key).
pub fn merge_leftovers(results: &[(String, ScanResult)]) -> (ScanResult, BTreeMap<String, String>) {
    let mut owners = BTreeMap::new();
    let files: Vec<_> = results.iter().map(|(p, s)| (p.as_str(), &s.files)).collect();
    let keys: Vec<_> = results.iter().map(|(p, s)| (p.as_str(), &s.registry_keys)).collect();
    let tasks: Vec<_> = results.iter().map(|(p, s)| (p.as_str(), &s.scheduled_tasks)).collect();
    let merged = ScanResult {
        files: merge_group("files", &files, |i| i.path.clone(), |i| i.confidence, |i, c| i.confidence = c, &mut owners),
        registry_keys: merge_group(
            "registryKeys",
            &keys,
            |i| format!("{}||{}", i.path, i.value_name.as_deref().unwrap_or("")),
            |i| i.confidence,
            |i, c| i.confidence = c,
            &mut owners,
        ),
        scheduled_tasks: merge_group(
            "scheduledTasks",
            &tasks,
            |i| format!("{}{}", i.path, i.name),
            |i| i.confidence,
            |i, c| i.confidence = c,
            &mut owners,
        ),
        mode: results.first().map(|(_, s)| s.mode).unwrap_or_default(),
        services: None,
    };
    (merged, owners)
}

// ---------------------------------------------------- selection -> removal

/// The ticked rows as what the remover takes. A whole key travels as a bare
/// path; a value keeps its value name, since flattening a startup entry to
/// its key would ask the remover to delete every program's. A row with no
/// path, or a task with no name, is dropped.
pub fn selection_to_removal(
    scan: &ScanResult,
    selected: &BTreeSet<String>,
) -> (Vec<String>, Vec<RegistryTarget>, Vec<TaskRef>) {
    let picked = |group: &str, i: usize| selected.contains(&format!("{group}:{i}"));
    let files = scan
        .files
        .items
        .iter()
        .enumerate()
        .filter(|(i, f)| picked("files", *i) && !f.path.is_empty())
        .map(|(_, f)| f.path.clone())
        .collect();
    let keys = scan
        .registry_keys
        .items
        .iter()
        .enumerate()
        .filter(|(i, k)| picked("registryKeys", *i) && !k.path.is_empty())
        .map(|(_, k)| match k.value_name.as_deref().filter(|v| !v.is_empty()) {
            Some(value) => RegistryTarget::Value { path: k.path.clone(), value_name: value.to_owned() },
            None => RegistryTarget::Key(k.path.clone()),
        })
        .collect();
    let tasks = scan
        .scheduled_tasks
        .items
        .iter()
        .enumerate()
        .filter(|(i, t)| picked("scheduledTasks", *i) && !t.name.is_empty())
        .map(|(_, t)| TaskRef { name: t.name.clone(), path: t.path.clone() })
        .collect();
    (files, keys, tasks)
}

// ------------------------------------------------------- what was removed

/// What a removal took, for the summary and the history.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SummaryCounts {
    pub folder_count: u64,
    pub file_count: u64,
    pub registry_key_count: u64,
    pub registry_value_count: u64,
    pub task_count: u64,
    pub bytes: u64,
}

fn list_len(v: &Value) -> u64 {
    v.as_array().map_or(0, |a| a.len() as u64)
}

/// 3.x `removalCountsOf`: the manifest's own counts, or for one written
/// before it carried them, one file per entry and its keys and values told
/// apart by whether they name a value.
pub fn counts_of_manifest(manifest: &Value) -> SummaryCounts {
    let files = list_len(&manifest["files"]);
    let registry = manifest["registryKeys"].as_array().cloned().unwrap_or_default();
    let values =
        registry.iter().filter(|e| e.get("valueName").and_then(Value::as_str).is_some_and(|v| !v.is_empty())).count()
            as u64;
    let number = |field: &str, fallback: u64| manifest[field].as_u64().unwrap_or(fallback);
    SummaryCounts {
        folder_count: number("folderCount", 0),
        file_count: number("fileCount", files),
        registry_key_count: number("registryKeyCount", registry.len() as u64 - values),
        registry_value_count: number("registryValueCount", values),
        task_count: list_len(&manifest["scheduledTasks"]["removed"]),
        bytes: number("totalSizeBytes", 0),
    }
}

pub fn removal_counts_of(outcome: &RemovalOutcome) -> SummaryCounts {
    counts_of_manifest(&serde_json::to_value(outcome).unwrap_or(Value::Null))
}

/// Everything a removal took, as one number of items.
pub fn item_total(counts: &SummaryCounts) -> u64 {
    counts.file_count + counts.registry_key_count + counts.registry_value_count + counts.task_count
}

/// The history fields for a removal (3.x `removalFields`).
pub fn removal_fields_value(manifest: &Value, scan: &Value) -> Value {
    let tasks = list_len(&manifest["scheduledTasks"]["removed"]);
    let found_in = |group: &str| list_len(&scan[group]["items"]);
    let found = found_in("files") + found_in("registryKeys") + found_in("scheduledTasks");
    let c = counts_of_manifest(manifest);
    let failed = list_len(&manifest["failedFiles"])
        + list_len(&manifest["failedRegistryKeys"])
        + list_len(&manifest["scheduledTasks"]["failed"]);
    let mut fields: Map<String, Value> = json!({
        "leftoversFound": found,
        "leftoversRemoved": list_len(&manifest["files"]) + list_len(&manifest["registryKeys"]) + tasks,
        "bytesFreed": manifest["totalSizeBytes"].as_u64().unwrap_or(0),
        "tasksRemoved": tasks,
        "failedCount": failed,
        "outcome": if failed > 0 { "partial" } else { "removed" },
        "filesFound": found_in("files"),
        "registryKeysFound": found_in("registryKeys"),
        "tasksFound": found_in("scheduledTasks"),
        "folderCount": c.folder_count,
        "fileCount": c.file_count,
        "registryKeyCount": c.registry_key_count,
        "registryValueCount": c.registry_value_count,
    })
    .as_object()
    .cloned()
    .unwrap_or_default();
    if let Some(d) = manifest["destination"].as_str() {
        fields.insert("destination".into(), d.into());
    }
    if let Some(b) = manifest["batchDir"].as_str() {
        fields.insert("quarantineBatch".into(), b.into());
    }
    if let Some(created) = manifest["restorePoint"]["created"].as_bool() {
        let mut point = Map::new();
        point.insert("created".into(), created.into());
        if let Some(reason) = manifest["restorePoint"]["reason"].as_str() {
            point.insert("reason".into(), reason.into());
        }
        fields.insert("restorePoint".into(), Value::Object(point));
    }
    Value::Object(fields)
}

pub fn removal_fields(outcome: &RemovalOutcome, scan: &ScanResult) -> Value {
    removal_fields_value(
        &serde_json::to_value(outcome).unwrap_or(Value::Null),
        &serde_json::to_value(scan).unwrap_or(Value::Null),
    )
}

// ---------------------------------------------------------------- undo

/// The Quarantine batch to bring back: only a removal that went to
/// Quarantine and moved something has one.
pub fn batch_dir_of_manifest(manifest: &Value) -> Option<PathBuf> {
    let dir = manifest["batchDir"].as_str().filter(|d| !d.is_empty())?;
    let held = list_len(&manifest["files"]) + list_len(&manifest["registryKeys"]);
    (manifest["destination"] == "quarantine" && held > 0).then(|| PathBuf::from(dir))
}

pub fn batch_dir_of(outcome: &RemovalOutcome) -> Option<PathBuf> {
    batch_dir_of_manifest(&serde_json::to_value(outcome).unwrap_or(Value::Null))
}

/// A batch that is already gone (3.x: `ENOENT`, "no such file", "no
/// quarantine batch"; and Windows' own wording for a missing path).
pub fn is_gone_error(message: &str) -> bool {
    let m = message.to_lowercase();
    ["enoent", "no such file", "no quarantine batch", "cannot find the path", "cannot find the file"]
        .iter()
        .any(|w| m.contains(w))
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Restored {
    pub restored: Vec<String>,
    pub gone: Vec<String>,
    pub failed: Vec<(String, String)>,
}

/// Each batch in order; one that fails does not stop the rest.
pub fn restore_batches(dirs: &[String], restore: &dyn Fn(&str) -> Result<(), String>) -> Restored {
    let mut out = Restored::default();
    for dir in dirs {
        match restore(dir) {
            Ok(()) => out.restored.push(dir.clone()),
            Err(e) if is_gone_error(&e) => out.gone.push(dir.clone()),
            Err(e) => out.failed.push((dir.clone(), e)),
        }
    }
    out
}

// -------------------------------------------------------------- summary

/// "1.4 GB" → ("1.4", "GB"): the figure drawn large, the unit beside it.
pub fn split_size(text: &str) -> (String, String) {
    match text.rfind(' ') {
        Some(at) => (text[..at].to_owned(), text[at + 1..].to_owned()),
        None => (text.to_owned(), String::new()),
    }
}
