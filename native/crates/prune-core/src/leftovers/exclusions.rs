//! What the person said never to touch, applied to a leftover scan
//! (`leftoverExclusions.js`).
//!
//! Both lists are prefix matches on a separator-wrapped path, so `D:\Keep`
//! excludes `D:\Keep\x` and never `D:\Keeper`, and `HKCU\Software\Vendor`
//! excludes that key, everything under it and every value inside it, never
//! `HKCU\Software\VendorTwo`. An item that holds an excluded one (`D:\Keep`
//! when `D:\Keep\Saves` is excluded) is held back too: removing it would
//! remove the excluded one. Keys compare canonically. The counts travel
//! with the result so the review can say something was held back.
use super::model::ScanResult;
use crate::programs::chocolatey::canonical_key_path;

/// 3.x's `normalizePath` (`lib/cleanGuards.js`): lower case, forward
/// slashes, wrapped in one slash each side; empty for an empty path.
fn normalize_path(path: &str) -> String {
    let t = path.trim();
    if t.is_empty() {
        return String::new();
    }
    let slashed = t.replace('\\', "/").to_lowercase();
    format!("/{}/", slashed.trim_start_matches('/').trim_end_matches('/'))
}

/// A registry exclusion in the form it is compared in, or `None` for
/// anything that is not a key below a hive (a bare hive would exclude the
/// whole registry).
pub fn registry_exclusion_pattern(key: &str) -> Option<String> {
    let canonical = canonical_key_path(key);
    let (hive, rest) = canonical.split_once('\\')?;
    let known = ["HKLM", "HKCU", "HKCR", "HKU", "HKCC"].contains(&hive);
    (known && rest.chars().next().is_some_and(|c| c != '\\')).then(|| format!(r"{canonical}\"))
}

pub fn is_registry_path_excluded(path: &str, patterns: &[String]) -> bool {
    if patterns.is_empty() {
        return false;
    }
    let canonical = canonical_key_path(path);
    if canonical.is_empty() {
        return false;
    }
    let wrapped = format!(r"{canonical}\");
    patterns.iter().any(|p| wrapped.starts_with(p.as_str()))
}

/// The scan with everything excluded taken out of its file and registry
/// groups. Tasks and services have no exclusion list; a group that failed
/// passes through untouched; with no usable exclusion nothing changes.
pub fn without_excluded(
    mut result: ScanResult,
    exclude_folders: &[String],
    exclude_registry_keys: &[String],
) -> ScanResult {
    let folders: Vec<String> = exclude_folders.iter().map(|f| normalize_path(f)).filter(|p| !p.is_empty()).collect();
    let keys: Vec<String> = exclude_registry_keys.iter().filter_map(|k| registry_exclusion_pattern(k)).collect();

    if !folders.is_empty() && result.files.ok {
        let before = result.files.items.len();
        // Inside an excluded folder, or a folder that holds one: removing the
        // parent would take the protected folder with it.
        result.files.items.retain(|i| {
            let item = normalize_path(&i.path);
            !folders.iter().any(|p| item.starts_with(p.as_str()) || p.starts_with(item.as_str()))
        });
        result.files.excluded = Some(before - result.files.items.len());
    }
    if !keys.is_empty() && result.registry_keys.ok {
        let before = result.registry_keys.items.len();
        result.registry_keys.items.retain(|i| {
            let held = format!(r"{}\", canonical_key_path(&i.path));
            !is_registry_path_excluded(&i.path, &keys) && !keys.iter().any(|p| p.starts_with(held.as_str()))
        });
        result.registry_keys.excluded = Some(before - result.registry_keys.items.len());
    }
    result
}
