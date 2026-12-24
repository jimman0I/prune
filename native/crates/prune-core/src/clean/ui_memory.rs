//! What the Deep Clean screen remembers between launches (3.x
//! `deepCleanScanCache.js`, `deepCleanExpansion.js`, `deepCleanAfterClean.js`):
//! the last complete scan, and which categories were folded.
//!
//! - It stores **measurements, not rules**: names, descriptions and paths come
//!   from the live rule list, and the per-rule file lists are never kept.
//! - A scan is not used the moment it could be wrong: beside the sizes goes a
//!   fingerprint of what changes a scan's answer (the exclusions, the rules, the
//!   app version).
//! - It can never break the screen it speeds up. Anything unreadable, foreign or
//!   far too large reads as "nothing remembered".
use std::collections::{BTreeMap, BTreeSet};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::engine::{RuleResult, RuleScan};
use super::rules::{Action, Rule};
use crate::settings::Settings;

const VERSION: u64 = 1;
/// A real scan is a few kilobytes. Reaching this means something is wrong.
pub const MAX_BYTES: usize = 200_000;
const MAX_RULES: usize = 2000;
const MAX_FOLDED: usize = 200;
const MAX_REASON: usize = 64;

/// What is known about one rule's size.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Measured {
    /// `None` is "not a number we have", which is not zero.
    pub size_bytes: Option<u64>,
    pub file_count: Option<u64>,
    #[serde(default)]
    pub held_count: u64,
    pub present: bool,
    pub accessible: bool,
    /// The scan listed the rule's files. The list itself is never kept, so a
    /// remembered row says "scan again to see them".
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub files_listed: bool,
    /// Cleaned since, in a way whose remainder only a new scan can tell.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub rescan_needed: bool,
    /// Why the search stopped short: the size is a floor, not a total.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub incomplete: Option<String>,
}

impl From<&RuleScan> for Measured {
    fn from(scan: &RuleScan) -> Measured {
        Measured {
            size_bytes: scan.size_bytes,
            file_count: scan.file_count,
            held_count: scan.held_count,
            present: scan.present,
            accessible: scan.accessible,
            files_listed: scan.files_listed,
            rescan_needed: false,
            incomplete: scan.incomplete.clone(),
        }
    }
}

impl Measured {
    /// The row when only a new scan can say what is there now.
    pub fn unmeasured(&self) -> Measured {
        Measured {
            size_bytes: None,
            file_count: None,
            accessible: true,
            files_listed: false,
            rescan_needed: true,
            incomplete: None,
            ..self.clone()
        }
    }

    /// The row after a clean reported on it, without walking the disk again.
    ///
    /// A rule that only deletes files and skipped nothing is empty now; with
    /// files left behind it keeps its old size minus what came off. Anything
    /// else that changed (a database edited in place, a search that stopped
    /// short) has no honest remainder, so it says "measure again", not a guess.
    pub fn settled(&self, rule: &Rule, result: &RuleResult) -> Measured {
        if result.error.is_some() || (self.size_bytes.is_none() && self.accessible) {
            return self.clone();
        }
        let removed = result.freed_bytes + result.moved_bytes;
        let left_behind = !result.skipped.is_empty() || result.scheduled_for_restart.unwrap_or(0) > 0;
        let measure_again = self.unmeasured();
        if !self.accessible {
            // It took nothing and skipped everything: still protected.
            return if removed == 0 && left_behind { self.clone() } else { measure_again };
        }
        let only_deletes = !rule.actions.is_empty()
            && rule
                .actions
                .iter()
                .all(|a| matches!(a, Action::Delete { .. } | Action::Deepscan { .. } | Action::RecycleBinEmpty));
        if only_deletes && self.incomplete.is_none() {
            let left = if left_behind { self.size_bytes.unwrap_or(0).saturating_sub(removed) } else { 0 };
            return Measured {
                size_bytes: Some(left),
                file_count: (left == 0).then_some(0),
                files_listed: false,
                rescan_needed: false,
                ..self.clone()
            };
        }
        if removed > 0 || left_behind || result.registry_keys_removed.unwrap_or(0) > 0 {
            measure_again
        } else {
            self.clone()
        }
    }
}

/// The last complete scan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Scan {
    /// When it finished, in milliseconds since 1970.
    pub saved_at: u64,
    pub fingerprint: String,
    pub rules: BTreeMap<String, Measured>,
}

impl Scan {
    fn is_ours(&self) -> bool {
        self.saved_at > 0
            && !self.fingerprint.is_empty()
            && (1..=MAX_RULES).contains(&self.rules.len())
            && self.rules.values().all(|m| m.incomplete.as_ref().is_none_or(|r| r.chars().count() <= MAX_REASON))
    }
}

fn hash(text: &str) -> String {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

/// Everything that changes what a scan would find, as one short string.
pub fn fingerprint(rules: &[Rule], settings: &Settings, app_version: &str) -> String {
    let mut definitions: Vec<&Rule> = rules.iter().collect();
    definitions.sort_by(|a, b| a.id.cmp(&b.id));
    let sorted = |key: &str| {
        let mut list: Vec<String> =
            settings.rest.get(key).and_then(Value::as_array).into_iter().flatten().map(Value::to_string).collect();
        list.sort();
        list
    };
    let hours = settings.rest.get("skipRecentHours").and_then(Value::as_f64).unwrap_or(0.0);
    let chosen = json!([
        sorted("excludeFolders"),
        sorted("excludeExtensions"),
        hours,
        // Not a measurement, but it changes which rules are shown and ticked.
        settings.rest.get("hideUnavailableRules") == Some(&Value::Bool(true)),
        sorted("customLocations"),
        sorted("cookieKeepList"),
    ]);
    let rules = serde_json::to_string(&definitions).unwrap_or_default();
    format!("{VERSION}.{}.{}.{}", hash(app_version), hash(&rules), hash(&chosen.to_string()))
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Memory {
    pub scan: Option<Scan>,
    /// The folded categories, rather than the open ones, so a category a later
    /// version adds arrives open.
    pub folded: BTreeSet<String>,
}

impl Memory {
    pub fn load(path: &Path) -> Memory {
        if std::fs::metadata(path).map_or(true, |m| m.len() > MAX_BYTES as u64) {
            return Memory::default();
        }
        let Some(raw) = std::fs::read_to_string(path).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else {
            return Memory::default();
        };
        if raw["version"] != VERSION {
            return Memory::default();
        }
        // Read apart, so damage to one never costs the other.
        Memory {
            scan: Scan::deserialize(&raw["scan"]).ok().filter(Scan::is_ours),
            folded: raw["folded"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .filter(|name| !name.is_empty())
                .take(MAX_FOLDED)
                .map(str::to_owned)
                .collect(),
        }
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let folded: Vec<&String> = self.folded.iter().take(MAX_FOLDED).collect();
        let text = |scan: Option<&Scan>| json!({ "version": VERSION, "scan": scan, "folded": folded }).to_string();
        let mut out = text(self.scan.as_ref());
        if out.len() > MAX_BYTES {
            // An older scan left in the file would pass for the current one.
            out = text(None);
        }
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        let done = std::fs::write(&tmp, out).and_then(|()| std::fs::rename(&tmp, path));
        if done.is_err() {
            let _ = std::fs::remove_file(&tmp);
        }
        done
    }

    /// The remembered scan, when it still applies.
    pub fn fresh_scan(&self, fingerprint: &str) -> Option<&Scan> {
        self.scan.as_ref().filter(|s| s.fingerprint == fingerprint)
    }
}
