//! The settings an uninstall and a removal read, each the way 3.x reads it.
//!
//! All of them live in `Settings::rest` (Phase 1 owns only the theme,
//! language, size units and tray switch). The rules are 3.x's:
//! `services/settings.js` and its `cleanGuardsFrom`, `normalizeScanMode`,
//! `leftoverDestinationFrom`, `retentionDaysFrom`, `maxBytesFrom` and
//! `normalizePasses`.
use serde_json::Value;

use crate::leftovers::model::ScanMode;
use crate::removal::model::Destination;
use crate::settings::Settings;

/// 1024-based, as `quarantineSizeCap.GIB` (the cap and the screen agree).
const GIB: f64 = 1024.0 * 1024.0 * 1024.0;

#[derive(Debug, Clone, PartialEq)]
pub struct UninstallOptions {
    pub scan_mode: ScanMode,
    pub destination: Destination,
    pub preselect: bool,
    pub scan_after: bool,
    pub restore_point_before_uninstall: bool,
    pub registry_backup_before_uninstall: bool,
    pub answer_wizards: bool,
    /// `createRestorePoint`: before every leftover removal.
    pub restore_point_before_removal: bool,
    pub delete_locked_on_restart: bool,
    /// 0 when "Overwrite files before deleting" is off, else 1 or 3.
    pub overwrite_passes: u32,
    pub exclude_folders: Vec<String>,
    pub exclude_registry_keys: Vec<String>,
    /// Days; `Number()` of the setting, so a fraction is kept.
    pub retention_days: Option<f64>,
    pub max_bytes: Option<u64>,
}

impl Default for UninstallOptions {
    fn default() -> Self {
        from_settings(&Settings::default())
    }
}

/// JavaScript's `Number(value)` for what JSON can hold.
pub(crate) fn js_number(value: Option<&Value>) -> f64 {
    match value {
        None => f64::NAN,
        Some(Value::Null) => 0.0,
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() { 0.0 } else { t.parse::<f64>().unwrap_or(f64::NAN) }
        }
        Some(Value::Array(_) | Value::Object(_)) => f64::NAN,
    }
}

fn strings(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::Array(items)) => items.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect(),
        _ => Vec::new(),
    }
}

/// Positive and finite, else off: zero must never mean "purge everything".
fn positive(value: Option<&Value>) -> Option<f64> {
    let n = js_number(value);
    (n.is_finite() && n > 0.0).then_some(n)
}

pub fn from_settings(s: &Settings) -> UninstallOptions {
    let get = |k: &str| s.rest.get(k);
    let is_true = |k: &str| get(k) == Some(&Value::Bool(true));
    let not_false = |k: &str| get(k) != Some(&Value::Bool(false));
    let scan_mode = match get("leftoverScanMode").and_then(Value::as_str) {
        Some("safe") => ScanMode::Safe,
        Some("advanced") => ScanMode::Advanced,
        _ => ScanMode::Moderate,
    };
    let destination = match get("leftoverDestination").and_then(Value::as_str) {
        Some("recycle") => Destination::Recycle,
        Some("permanent") => Destination::Permanent,
        _ => Destination::Quarantine,
    };
    let overwrite_passes =
        if is_true("overwriteBeforeDelete") { if js_number(get("overwritePasses")) == 3.0 { 3 } else { 1 } } else { 0 };
    UninstallOptions {
        scan_mode,
        destination,
        preselect: is_true("preselectLeftovers"),
        scan_after: not_false("scanLeftoversAfterUninstall"),
        // On unless switched off: a restore point is what brings the program
        // itself back. A new key: 3.x writes its own,
        // `restorePointBeforeUninstall`, as false whether or not anyone chose it.
        restore_point_before_uninstall: not_false("restorePointEveryUninstall"),
        registry_backup_before_uninstall: is_true("registryBackupBeforeUninstall"),
        answer_wizards: is_true("answerUninstallWizards"),
        restore_point_before_removal: not_false("createRestorePoint"),
        delete_locked_on_restart: is_true("deleteLockedFilesOnRestart"),
        overwrite_passes,
        exclude_folders: strings(get("excludeFolders")),
        exclude_registry_keys: strings(get("excludeRegistryKeys")),
        retention_days: positive(get("quarantineRetentionDays")),
        max_bytes: positive(get("quarantineMaxSizeGb")).map(|gb| (gb * GIB) as u64),
    }
}
