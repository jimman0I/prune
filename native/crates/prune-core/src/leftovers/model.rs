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
