//! The person's own exclusions, asked by both scanners the same way (3.x
//! `lib/diskExclusions.js`).
//!
//! Only what is in Settings, not the cleaner's built-in list: that one stops a
//! cleaner taking files out of the component store, and is no reason for a disk
//! map to pretend the store is empty.
use crate::clean::guards::{matches_extension, normalize_path, to_exclude_pattern};
use crate::settings::Settings;

#[derive(Debug, Clone, Default)]
pub struct Exclusions {
    folders: Vec<String>,
    extensions: Vec<String>,
}

impl Exclusions {
    pub fn new(folders: &[String], extensions: &[String]) -> Exclusions {
        Exclusions {
            folders: folders.iter().filter_map(|f| to_exclude_pattern(f)).collect(),
            extensions: extensions.to_vec(),
        }
    }

    pub fn from_settings(settings: &Settings) -> Exclusions {
        let (folders, extensions) = lists(settings);
        Exclusions::new(&folders, &extensions)
    }

    /// Nothing excluded: a caller can skip building a path for every entry.
    pub fn is_empty(&self) -> bool {
        self.folders.is_empty() && self.extensions.is_empty()
    }

    pub fn matches(&self, path: &str) -> bool {
        if matches_extension(path, &self.extensions) {
            return true;
        }
        if self.folders.is_empty() {
            return false;
        }
        let haystack = normalize_path(path);
        !haystack.is_empty() && self.folders.iter().any(|p| haystack.contains(p))
    }
}

/// The two lists as the settings file has them.
pub fn lists(settings: &Settings) -> (Vec<String>, Vec<String>) {
    let list = |key: &str| {
        settings
            .rest
            .get(key)
            .and_then(serde_json::Value::as_array)
            .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect())
            .unwrap_or_default()
    };
    (list("excludeFolders"), list("excludeExtensions"))
}
