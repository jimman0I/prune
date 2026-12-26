//! Storage watch: what chosen folders and the drives held on each day it was
//! looked, what grew past a limit the person set, and an estimate of when a
//! drive will be full. Read-only. The history stays on this PC, beside the
//! other app data, and holds paths.
use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::clean::schedule::{Civil, LocalZone, Zone};

/// Where the person's choices are kept in the settings.
pub const SETTING: &str = "storageWatch";
/// About a year of days, and a month over.
pub const KEEP_DAYS: usize = 400;
/// The largest entries kept of each folder, to say what grew inside it.
const PARTS: usize = 200;
/// A look back over at most this many days when saying what grew.
const WEEK: i64 = 7;
/// How long nobody has touched the PC before it counts as idle.
const IDLE_SECONDS: u64 = 5 * 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriveSize {
    pub total: u64,
    pub free: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FolderSize {
    pub size: u64,
    /// Each entry right inside it, by name.
    pub parts: BTreeMap<String, u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sample {
    /// Days since 1970, by the clock on the wall.
    pub day: i64,
    pub drives: BTreeMap<String, DriveSize>,
    pub folders: BTreeMap<String, FolderSize>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct History {
    pub samples: Vec<Sample>,
    /// The day each folder was last told of.
    #[serde(default)]
    pub told: BTreeMap<String, i64>,
}

impl History {
    /// A file that is missing or damaged is no history.
    pub fn load(path: &Path) -> History {
        let text = std::fs::read_to_string(path).unwrap_or_default();
        serde_json::from_str(&text).unwrap_or_default()
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let part = path.with_extension("tmp");
        std::fs::write(&part, serde_json::to_vec(self)?)?;
        std::fs::rename(part, path)
    }

    /// Keeps one sample a day, the newest, in the order of the days.
    pub fn add(&mut self, sample: Sample) {
        self.samples.retain(|s| s.day != sample.day);
        let at = self.samples.partition_point(|s| s.day < sample.day);
        self.samples.insert(at, sample);
        let over = self.samples.len().saturating_sub(KEEP_DAYS);
        self.samples.drain(..over);
    }

    pub fn latest(&self) -> Option<&Sample> {
        self.samples.last()
    }

    /// What is worth a notification now, noted so that a folder is told of once
    /// a week and not every day it stays large.
    pub fn news(&mut self, config: &Config) -> Vec<Grown> {
        let Some(today) = self.latest().map(|s| s.day).filter(|_| config.alerts) else { return Vec::new() };
        let mut found = grown(self, &config.limits());
        found.retain(|g| self.told.get(&g.folder).is_none_or(|told| today - told >= WEEK));
        for one in &found {
            self.told.insert(one.folder.clone(), today);
        }
        found
    }

    fn on(&self, day: i64) -> Option<&Sample> {
        self.samples.iter().find(|s| s.day == day)
    }
}

/// Attributes of a file that is not here: opening it would fetch it.
#[cfg(windows)]
pub(crate) fn elsewhere(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes() & (0x1000 | 0x0040_0000) != 0
}

#[cfg(not(windows))]
pub(crate) fn elsewhere(_: &std::fs::Metadata) -> bool {
    false
}

#[cfg(windows)]
pub(crate) fn is_link(meta: &std::fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;
    meta.file_attributes() & 0x400 != 0 && meta.is_dir() || meta.file_type().is_symlink()
}

#[cfg(not(windows))]
pub(crate) fn is_link(meta: &std::fs::Metadata) -> bool {
    meta.file_type().is_symlink()
}

fn size_under(path: &Path) -> u64 {
    let mut total = 0;
    let mut waiting = vec![path.to_path_buf()];
    while let Some(dir) = waiting.pop() {
        // What cannot be read is not counted.
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else { continue };
            if is_link(&meta) {
                continue;
            }
            if meta.is_dir() {
                waiting.push(entry.path());
            } else if !elsewhere(&meta) {
                total += meta.len();
            }
        }
    }
    total
}

/// What a folder holds, on one thread, never through a link.
pub fn measure(folder: &Path) -> FolderSize {
    let mut size = 0;
    let mut parts = Vec::new();
    for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        let Ok(meta) = entry.metadata() else { continue };
        if is_link(&meta) || (!meta.is_dir() && elsewhere(&meta)) {
            continue;
        }
        let holds = if meta.is_dir() { size_under(&entry.path()) } else { meta.len() };
        size += holds;
        parts.push((entry.file_name().to_string_lossy().into_owned(), holds));
    }
    parts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    parts.truncate(PARTS);
    FolderSize { size, parts: parts.into_iter().collect() }
}

/// What is there now. A folder that cannot be found is left out, so that an
/// unplugged drive does not read as everything gone.
pub fn take(folders: &[String], day: i64) -> Sample {
    let drives = crate::clean::local_drives::list_fixed_drives()
        .into_iter()
        .map(|d| (d.drive, DriveSize { total: d.total_bytes, free: d.free_bytes }))
        .collect();
    let folders =
        folders.iter().filter(|f| Path::new(f).is_dir()).map(|f| (f.clone(), measure(Path::new(f)))).collect();
    Sample { day, drives, folders }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grown {
    pub folder: String,
    pub bytes: u64,
    /// The day it is counted from.
    pub since: i64,
}

/// The folders that grew by their limit or more within the last week.
pub fn grown(history: &History, limits: &[(String, u64)]) -> Vec<Grown> {
    let Some(latest) = history.latest() else { return Vec::new() };
    let one = |(folder, limit): &(String, u64)| {
        let now = latest.folders.get(folder)?.size;
        let (since, then) = history
            .samples
            .iter()
            .filter(|s| s.day >= latest.day - WEEK && s.day < latest.day)
            .find_map(|s| Some((s.day, s.folders.get(folder)?.size)))?;
        let bytes = now.checked_sub(then)?;
        (bytes >= *limit && bytes > 0).then(|| Grown { folder: folder.clone(), bytes, since })
    };
    limits.iter().filter_map(one).collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Forecast {
    /// `(days ahead, free then)`.
    pub free_in: [(u32, u64); 3],
    /// Days until nothing is free, when that is within a year.
    pub full_in: Option<u32>,
}

/// An estimate from a straight line through the days there are; none until there
/// are four.
pub fn forecast(history: &History, drive: &str) -> Option<Forecast> {
    let points: Vec<(f64, f64, DriveSize)> =
        history.samples.iter().filter_map(|s| s.drives.get(drive).map(|d| (s.day as f64, d.free as f64, *d))).collect();
    if points.len() < 4 {
        return None;
    }
    let n = points.len() as f64;
    let day = points.iter().map(|p| p.0).sum::<f64>() / n;
    let free = points.iter().map(|p| p.1).sum::<f64>() / n;
    let spread: f64 = points.iter().map(|p| (p.0 - day).powi(2)).sum();
    let slope = points.iter().map(|p| (p.0 - day) * (p.1 - free)).sum::<f64>() / spread;
    let now = points.last()?.2;
    let then = |days: u32| (now.free as f64 + slope * f64::from(days)).round().clamp(0.0, now.total as f64) as u64;
    let full_in = (slope < 0.0).then(|| (now.free as f64 / -slope).ceil()).filter(|d| *d <= 365.0).map(|d| d as u32);
    Some(Forecast { free_in: [7, 30, 90].map(|days| (days, then(days))), full_in })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    pub folder: String,
    pub before: u64,
    pub after: u64,
    /// What changed inside it, the biggest change first.
    pub parts: Vec<(String, i64)>,
}

/// The folders measured on both days.
pub fn compare(history: &History, from: i64, to: i64) -> Vec<Change> {
    let (Some(early), Some(late)) = (history.on(from), history.on(to)) else { return Vec::new() };
    let one = |(folder, after): (&String, &FolderSize)| {
        let before = early.folders.get(folder)?;
        let mut names: Vec<&String> = before.parts.keys().chain(after.parts.keys()).collect();
        names.sort();
        names.dedup();
        let size = |f: &FolderSize, name: &String| f.parts.get(name).copied().unwrap_or(0) as i64;
        let mut parts: Vec<(String, i64)> = names
            .into_iter()
            .map(|name| (name.clone(), size(after, name) - size(before, name)))
            .filter(|(_, change)| *change != 0)
            .collect();
        parts.sort_by(|a, b| b.1.unsigned_abs().cmp(&a.1.unsigned_abs()).then_with(|| a.0.cmp(&b.0)));
        Some(Change { folder: folder.clone(), before: before.size, after: after.size, parts })
    };
    late.folders.iter().filter_map(one).collect()
}

/// Whether a look nobody asked for may run.
pub fn quiet(idle_seconds: u64, plugged_in: bool) -> bool {
    idle_seconds >= IDLE_SECONDS && plugged_in
}

#[cfg(windows)]
pub fn quiet_now() -> bool {
    use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows::Win32::System::SystemInformation::GetTickCount;
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO};
    let mut input = LASTINPUTINFO { cbSize: std::mem::size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
    let mut power = SYSTEM_POWER_STATUS::default();
    // SAFETY: each call writes only the struct it is given, sized as declared.
    let (seen, idle, powered) = unsafe {
        let seen = GetLastInputInfo(&mut input).as_bool();
        let idle = GetTickCount().wrapping_sub(input.dwTime) / 1000;
        (seen, idle, GetSystemPowerStatus(&mut power).is_ok())
    };
    seen && powered && quiet(u64::from(idle), power.ACLineStatus == 1)
}

#[cfg(not(windows))]
pub fn quiet_now() -> bool {
    false
}

/// Today's day number.
pub fn today() -> i64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    LocalZone.civil(since.map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX))).days()
}

/// `2026-12-26`.
pub fn date(day: i64) -> String {
    let at = Civil::from_days(day, 0, 0);
    format!("{:04}-{:02}-{:02}", at.year, at.month, at.day)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Watched {
    pub path: String,
    /// Growth within a week that is worth telling.
    pub limit: u64,
}

/// What the person chose, as the settings keep it. Both switches start off.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    pub daily: bool,
    pub alerts: bool,
    pub folders: Vec<Watched>,
}

impl Config {
    pub fn read(saved: Option<&Value>) -> Config {
        let Some(saved) = saved else { return Config::default() };
        let folder = |v: &Value| Some(Watched { path: v["path"].as_str()?.to_owned(), limit: v["limit"].as_u64()? });
        Config {
            daily: saved["daily"] == true,
            alerts: saved["alerts"] == true,
            folders: saved["folders"].as_array().into_iter().flatten().filter_map(folder).collect(),
        }
    }

    pub fn value(&self) -> Value {
        let folders: Vec<Value> = self.folders.iter().map(|f| json!({ "path": f.path, "limit": f.limit })).collect();
        json!({ "daily": self.daily, "alerts": self.alerts, "folders": folders })
    }

    pub fn paths(&self) -> Vec<String> {
        self.folders.iter().map(|f| f.path.clone()).collect()
    }

    pub fn limits(&self) -> Vec<(String, u64)> {
        self.folders.iter().map(|f| (f.path.clone(), f.limit)).collect()
    }

    /// Whether today's look has yet to be taken.
    pub fn due(&self, history: &History, today: i64) -> bool {
        self.daily && history.latest().is_none_or(|s| s.day != today)
    }
}
