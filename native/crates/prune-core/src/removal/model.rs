//! What a removal takes and reports, in 3.x's shapes (`leftoverRemoval.js`,
//! `quarantine.js`).
use serde::{Deserialize, Serialize};

/// Where an uninstall's leftover files go (`DESTINATIONS`). Anything
/// unrecognised is Quarantine, never the irreversible one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Destination {
    #[default]
    Quarantine,
    Recycle,
    Permanent,
}

/// A registry target as 3.x writes it: a bare key path for a whole key, or
/// `{ path, valueName }` for one value inside a key shared by every program
/// (Run, SharedDLLs). Every manifest on disk spells keys the first way.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum RegistryTarget {
    Key(String),
    #[serde(rename_all = "camelCase")]
    Value {
        path: String,
        value_name: String,
    },
}

impl RegistryTarget {
    pub fn path(&self) -> &str {
        match self {
            RegistryTarget::Key(p) | RegistryTarget::Value { path: p, .. } => p,
        }
    }
}

/// A scheduled task, as the removal takes it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskRef {
    pub name: String,
    pub path: String,
}

/// One removed path, as Quarantine's manifest records it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MovedFile {
    pub original_path: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub quarantined_path: String,
    /// `null` in a batch 3.x's Disk Map or Duplicates screen wrote (the size
    /// was never measured): read as 0, since `default` alone only covers a
    /// missing field and a `null` made the whole manifest unreadable.
    #[serde(default, deserialize_with = "null_as_zero")]
    pub size_bytes: u64,
    #[serde(default)]
    pub is_directory: bool,
    /// The files inside (one for a file). Absent in manifests written before
    /// counts existed, which count as one file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub file_count: Option<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FailedFile {
    pub path: String,
    pub reason: String,
}

/// The real counts a removal reports (`removalCounts`): files inside removed
/// folders, the folders, whole keys and single values, each apart.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Counts {
    pub folder_count: u64,
    pub file_count: u64,
    pub registry_key_count: u64,
    pub registry_value_count: u64,
}

/// What the review dialog sends: the leftovers the user ticked and where
/// they go (3.x's `POST /api/quarantine/remove` body). The destination
/// comes from here, never from settings: the dialog that told the user
/// where things would go is the one that says so.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RemovalRequest {
    pub program_name: String,
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub registry_keys: Vec<RegistryTarget>,
    /// Only `{ name, path }` pairs, at most 500; anything else is dropped.
    #[serde(default, deserialize_with = "task_pairs")]
    pub scheduled_tasks: Vec<TaskRef>,
    #[serde(default)]
    pub destination: Destination,
}

fn task_pairs<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<TaskRef>, D::Error> {
    let raw: Vec<serde_json::Value> = Vec::deserialize(d)?;
    Ok(raw
        .iter()
        .take(500)
        .filter_map(|v| {
            Some(TaskRef { name: v.get("name")?.as_str()?.to_owned(), path: v.get("path")?.as_str()?.to_owned() })
        })
        .collect())
}

fn null_as_zero<'de, D: serde::Deserializer<'de>>(d: D) -> Result<u64, D::Error> {
    Ok(<Option<u64> as serde::Deserialize>::deserialize(d)?.unwrap_or(0))
}
