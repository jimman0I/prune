//! Drives that are running out (3.x `services/lowDisk.js`, `lowDiskWatch.js`,
//! `lib/lowDiskChoices.js`): which are low, what is said about them, and when it
//! was last said. A drive is told of once a day, by the clock on the wall.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::clean::local_drives::{FixedDrive, list_fixed_drives};
use crate::programs::view::format_gigabytes;
use crate::settings::SizeUnits;

const GB: u64 = 1 << 30;
/// Smaller than this is a recovery or tools volume, not a place to keep things.
pub const MONITORED: u64 = 8 * GB;
/// With this much left a drive is not low, whatever its size.
pub const ROOMY: u64 = 100 * GB;
/// The shares the warning can be set to; 0 is off.
pub const CHOICES: [u8; 4] = [0, 5, 10, 15];
const DEFAULT: u8 = 10;

/// The share in the settings. Anything but one of the choices is the default,
/// never off: switching a warning off is something a person does.
pub fn percent(setting: Option<&Value>) -> u8 {
    let chosen = setting.and_then(Value::as_f64);
    CHOICES.into_iter().find(|c| chosen == Some(f64::from(*c))).unwrap_or(DEFAULT)
}

pub fn is_low(total: u64, free: u64, percent: u8) -> bool {
    percent > 0 && total >= MONITORED && free < ROOMY && (free as f64) < total as f64 * f64::from(percent) / 100.0
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LowDrive {
    /// `C:`.
    pub drive: String,
    pub free_bytes: u64,
    pub total_bytes: u64,
    pub percent_free: u8,
}

pub fn low_of(drives: &[FixedDrive], percent: u8) -> Vec<LowDrive> {
    let low = drives.iter().filter(|d| is_low(d.total_bytes, d.free_bytes, percent));
    low.map(|d| LowDrive {
        drive: d.drive.clone(),
        free_bytes: d.free_bytes,
        total_bytes: d.total_bytes,
        percent_free: (d.free_bytes as f64 / d.total_bytes as f64 * 100.0).round() as u8,
    })
    .collect()
}

/// The drives that are low now. No disk is looked at while the warning is off.
pub fn find(percent: u8) -> Vec<LowDrive> {
    if percent == 0 { Vec::new() } else { low_of(&list_fixed_drives(), percent) }
}

/// The notification: `(title, body)`.
pub fn message(low: &LowDrive, units: SizeUnits) -> (String, String) {
    let size = |bytes| format_gigabytes(bytes, units);
    let (free, total) = (size(low.free_bytes), size(low.total_bytes));
    (
        format!("Low disk space on {}", low.drive),
        format!("{free} free of {total} ({}%). Open Prune to free some up.", low.percent_free),
    )
}

/// The day each drive was last told of: `{ "C:": "2026-10-03" }`.
pub type Told = BTreeMap<String, String>;

/// Beside the settings, where 3.x keeps it.
pub fn told_file() -> PathBuf {
    crate::settings::settings_path().with_file_name("lowDiskNotified.json")
}

/// A file that is missing or damaged has told nothing yet.
pub fn load(path: &Path) -> Told {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    let Ok(Value::Object(all)) = serde_json::from_str(&text) else { return Told::new() };
    let is_drive = |d: &str| matches!(d.as_bytes(), [b'A'..=b'Z', b':']);
    let is_day = |d: &str| {
        d.len() == 10
            && d.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() })
    };
    all.into_iter()
        .filter_map(|(drive, day)| Some((drive, day.as_str()?.to_owned())))
        .filter(|(drive, day)| is_drive(drive) && is_day(day))
        .collect()
}

pub fn save(path: &Path, told: &Told) -> std::io::Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
    let done = std::fs::write(&tmp, serde_json::to_string(told)?).and_then(|()| std::fs::rename(&tmp, path));
    if done.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    done
}

/// Tells of each low drive not told of `today`, once `tell` says it was shown.
/// `told` is this run's own memory, for when the file cannot be written.
pub fn look(low: &[LowDrive], today: &str, path: &Path, told: &mut Told, mut tell: impl FnMut(&LowDrive) -> bool) {
    if low.is_empty() {
        return;
    }
    let mut all = load(path);
    all.extend(told.clone());
    let mut changed = false;
    for drive in low {
        if all.get(&drive.drive).is_some_and(|day| day == today) || !tell(drive) {
            continue;
        }
        for memory in [&mut all, &mut *told] {
            memory.insert(drive.drive.clone(), today.to_owned());
        }
        changed = true;
    }
    if changed {
        let _ = save(path, &all);
    }
}
