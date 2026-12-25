//! What a leftover scan returns, in 3.x's shapes (`leftoverScan.js`).
use serde::{Deserialize, Serialize};

/// How far the scan looks (`leftoverModes.js`). Moderate is the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ScanMode {
    Safe,
    #[default]
    Moderate,
    Advanced,
}

/// How sure the scan is that an item is the program's.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Confidence {
    Certain,
    Likely,
    Possible,
}

/// A file or folder the scan offers.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileItem {
    pub path: String,
    pub size_bytes: u64,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub confidence: Option<Confidence>,
    /// Found under a user-data root by the Advanced walk: never more than
    /// possible. Read by the scan, never serialised.
    #[serde(skip)]
    pub user_data: bool,
}

/// What a program itself recorded about where it lives (`leftoverAnchors.js`);
/// untrusted, so only full paths that pass the protections are used.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Anchors {
    pub install_location: Option<String>,
    pub registry_key: Option<String>,
    pub display_icon: Option<String>,
    pub uninstall_string: Option<String>,
}

/// A registry key, or one value inside a shared key.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RegistryItem {
    pub path: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub value_name: Option<String>,
    /// A readable form of a value name stored encoded (UserAssist's ROT13).
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub value_label: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not", default)]
    pub is_uninstall_entry: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub confidence: Option<Confidence>,
    /// The program's own folder is named in it. Read by the scan's tiering,
    /// never serialised (3.x deletes it before answering).
    #[serde(skip)]
    pub anchored: bool,
    /// The label or command that matched, for the tiering. Not serialised.
    #[serde(skip)]
    pub text: Option<String>,
    /// A file of Windows answers for it, so it is Windows' own whatever it is
    /// called. Held back by the scan. Not serialised.
    #[serde(skip)]
    pub of_windows: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskItem {
    pub name: String,
    pub path: String,
    pub actions: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub confidence: Option<Confidence>,
    /// Runs from the program's own folder (3.x `how: 'anchor'`). Not serialised.
    #[serde(skip)]
    pub anchored: bool,
}

/// A service the program registered: listed, never removed.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceItem {
    pub name: String,
    pub display_name: String,
    pub path_name: String,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub confidence: Option<Confidence>,
    /// Runs from the program's own folder. Not serialised.
    #[serde(skip)]
    pub anchored: bool,
}

/// The scan's answer, as 3.x's `/leftovers/scan` returns it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    pub files: Group<FileItem>,
    pub registry_keys: Group<RegistryItem>,
    pub scheduled_tasks: Group<TaskItem>,
    pub mode: ScanMode,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub services: Option<Group<ServiceItem>>,
}

/// Every group empty and run: a scan that found nothing.
impl Default for ScanResult {
    fn default() -> Self {
        ScanResult {
            files: Group::empty(),
            registry_keys: Group::empty(),
            scheduled_tasks: Group::empty(),
            mode: ScanMode::default(),
            services: None,
        }
    }
}

/// One group of the result. `ok: false` is a check that could not run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Group<T> {
    pub ok: bool,
    pub items: Vec<T>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub protected: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub excluded: Option<usize>,
    #[serde(skip_serializing_if = "std::ops::Not::not", default)]
    pub truncated: bool,
}

impl<T> Group<T> {
    /// `{ ok: true, items: [] }`.
    pub fn empty() -> Self {
        Self { ok: true, items: Vec::new(), protected: None, excluded: None, truncated: false }
    }

    /// `{ ok: false, items: [] }`: the check failed.
    pub fn failed() -> Self {
        Self { ok: false, ..Self::empty() }
    }

    pub fn of(items: Vec<T>) -> Self {
        Self { items, ..Self::empty() }
    }
}
