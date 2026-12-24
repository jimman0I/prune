//! `settings.json`, shared with the 3.x Electron app.
//!
//! The file is the same one 3.x reads and writes, so a 4.0 install and a 3.x
//! install can share a profile. Only the keys 4.0 acts on are typed; every
//! other key (3.x has dozens, and a future version may add more) is carried in
//! [`Settings::rest`] and written back untouched. Reading never fails: a
//! missing, unreadable or corrupt file gives defaults, and a bad value in one
//! key is repaired on its own, exactly as `backend/src/services/settings.js`
//! does. [`load`] never writes; only [`save`] does.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};

/// The 40 language codes 3.x ships (`frontend/src/i18n/languages.js`).
pub const LANGUAGES: [&str; 40] = [
    "en", "af", "ar", "ca", "cs", "cy", "da", "de", "el", "es", "et", "fi", "fr", "he", "hu", "id", "is", "it", "ja",
    "ko", "lt", "ms", "nb", "nl", "pl", "ps", "pt-BR", "pt", "ro", "ru", "sk", "sq", "sr", "sv", "th", "tr", "uk",
    "vi", "zh-CN", "zh-TW",
];

/// The theme choice, as stored in `theme`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

/// How sizes are written, as stored in `sizeUnits`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SizeUnits {
    /// 1024-based, labelled KB/MB/GB, as File Explorer prints.
    #[default]
    Windows,
    /// 1024-based, labelled KiB/MiB/GiB.
    Binary,
    /// 1000-based, labelled KB/MB/GB.
    Decimal,
}

/// The settings 4.0 acts on, plus everything else in the file.
///
/// `language` (to one of the 40 codes, else "en") and `minimizeToTray`
/// (strict `true`) are normalized here where 3.x passes them through.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    pub theme: ThemeChoice,
    pub theme_synced: bool,
    pub language: String,
    pub size_units: SizeUnits,
    pub minimize_to_tray: bool,
    /// Every key this version does not own, preserved verbatim and in order.
    pub rest: Map<String, Value>,
    /// Top-level key order of the file as read, so a save keeps it.
    order: Vec<String>,
}

/// 3.x's full default settings (`DEFAULT_SETTINGS`), in `defaults_3x.json`.
/// `lastSeenVersion` is null, 3.x's own default (an empty string would be
/// normalized to null anyway), so a rollback to 3.x announces what's new
/// rather than this profile claiming to have seen a version it never ran. A fresh or corrupt file starts from these so a rollback to 3.x
/// finds every key written, not 3.x's migration fallbacks.
const DEFAULTS_JSON: &str = include_str!("defaults_3x.json");

impl Default for Settings {
    fn default() -> Self {
        let mut map: Map<String, Value> = serde_json::from_str(DEFAULTS_JSON).unwrap_or_default();
        map.remove("futureKey");
        Self::from_map(map)
    }
}

impl Serialize for Settings {
    fn serialize<S: serde::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        let owned = [
            ("theme", serde_json::to_value(self.theme).unwrap_or_default()),
            ("themeSynced", Value::Bool(self.theme_synced)),
            ("language", Value::String(self.language.clone())),
            ("sizeUnits", serde_json::to_value(self.size_units).unwrap_or_default()),
            ("minimizeToTray", Value::Bool(self.minimize_to_tray)),
        ];
        let mut out = Map::new();
        for key in &self.order {
            if let Some((_, v)) = owned.iter().find(|(k, _)| k == key) {
                out.insert(key.clone(), v.clone());
            } else if let Some(v) = self.rest.get(key) {
                out.insert(key.clone(), v.clone());
            }
        }
        for (k, v) in owned {
            if !out.contains_key(k) {
                out.insert(k.to_owned(), v);
            }
        }
        for (k, v) in &self.rest {
            if !out.contains_key(k) {
                out.insert(k.clone(), v.clone());
            }
        }
        out.serialize(ser)
    }
}

const OWNED_KEYS: [&str; 5] = ["theme", "themeSynced", "language", "sizeUnits", "minimizeToTray"];

fn choice<T: for<'de> Deserialize<'de> + Default>(v: Option<&Value>) -> T {
    v.and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default()
}

impl Settings {
    /// Sets a key this version does not own, keeping the file's key order
    /// (a new key goes last). How 2b saves the scan mode the uninstall
    /// dialog remembers, as 3.x's `saveSettings.mutate` does.
    pub fn set_rest(&mut self, key: &str, value: Value) {
        if OWNED_KEYS.contains(&key) {
            return;
        }
        self.rest.insert(key.to_owned(), value);
    }

    /// Normalizes a parsed file like 3.x's `getSettings`, remembering key order.
    /// Exceptions: `language` (to one of the 40 codes, else "en") and
    /// `minimizeToTray` (strict `true`) are normalized here where 3.x passes
    /// them through.
    fn from_map(mut map: Map<String, Value>) -> Self {
        let order: Vec<String> = map.keys().cloned().collect();
        let language = match map.get("language") {
            Some(Value::String(s)) if LANGUAGES.contains(&s.as_str()) => s.clone(),
            _ => "en".to_owned(),
        };
        let theme = choice(map.get("theme"));
        let size_units = choice(map.get("sizeUnits"));
        let theme_synced = map.get("themeSynced") == Some(&Value::Bool(true));
        // 3.x passes this through unvalidated and reads it with a
        // truthiness test; only a real `true` counts here.
        let minimize_to_tray = map.get("minimizeToTray") == Some(&Value::Bool(true));
        for k in OWNED_KEYS {
            map.shift_remove(k);
        }
        Self { theme, theme_synced, language, size_units, minimize_to_tray, rest: map, order }
    }
}

impl<'de> Deserialize<'de> for Settings {
    /// Lenient on purpose: a bad value in one key is replaced by that key's
    /// default, and a file that is not a JSON object at all gives defaults.
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match Value::deserialize(d)? {
            Value::Object(m) => Ok(Self::from_map(m)),
            _ => Ok(Self::default()),
        }
    }
}

/// Where the file lives: `UNREVO_SETTINGS_PATH` if set, else
/// `%APPDATA%\Prune\settings.json` (3.x's packaged location).
pub fn settings_path() -> PathBuf {
    if let Some(p) = std::env::var_os("UNREVO_SETTINGS_PATH").filter(|p| !p.is_empty()) {
        return PathBuf::from(p);
    }
    let base = std::env::var_os("APPDATA").filter(|p| !p.is_empty()).map_or_else(|| PathBuf::from("."), PathBuf::from);
    base.join("Prune").join("settings.json")
}

/// Reads the file. A missing or corrupt file gives defaults; nothing is
/// written, so a corrupt file is left for the person to look at.
pub fn load(path: &Path) -> Settings {
    match fs::read(path).ok().and_then(|b| serde_json::from_slice(&b).ok()) {
        Some(Value::Object(map)) => Settings::from_map(up_to_date(map)),
        _ => Settings::default(),
    }
}

/// [`load`] for the window. A file that is not there yet is a first start: Prune
/// opens in Windows' own language, and in low power mode on a small PC.
pub fn load_or_begin(path: &Path) -> Settings {
    if path.exists() { load(path) } else { begin(&display_language(), small_pc()) }
}

/// What a first start opens with on a PC in the language `locale`.
pub fn begin(locale: &str, small_pc: bool) -> Settings {
    let mut s = Settings { language: match_language(locale).unwrap_or("en").to_owned(), ..Settings::default() };
    s.set_rest("lowPowerMode", Value::Bool(small_pc));
    // Nothing is new to someone who has just met Prune.
    s.set_rest("lastSeenVersion", Value::String(env!("CARGO_PKG_VERSION").into()));
    s
}

/// A file of an earlier version, with the settings added since (3.x's
/// `getSettings`).
fn up_to_date(mut map: Map<String, Value>) -> Map<String, Value> {
    // It said `false` when that was the default and not a choice.
    if map.get("hideUnavailableDefaultApplied") != Some(&Value::Bool(true)) {
        map.insert("hideUnavailableRules".into(), Value::Bool(true));
        map.insert("hideUnavailableDefaultApplied".into(), Value::Bool(true));
    }
    // Leftovers came ticked before there was a setting: that stays as it was.
    map.entry("preselectLeftovers").or_insert(Value::Bool(true));
    for (key, value) in Settings::default().rest {
        map.entry(key).or_insert(value);
    }
    map
}

/// The one of the 40 languages a locale like `el-GR` or `zh-Hans-CN` means.
pub fn match_language(locale: &str) -> Option<&'static str> {
    let parts: Vec<&str> = locale.split('-').filter(|p| !p.is_empty()).collect();
    let named = |code: &str| LANGUAGES.into_iter().find(|l| l.eq_ignore_ascii_case(code));
    if let Some(exact) = (1..=parts.len()).rev().find_map(|n| named(&parts[..n].join("-"))) {
        return Some(exact);
    }
    // Only Chinese has no code without a region, which may stand further on.
    let primary = parts.first()?;
    let same = |l: &&str| l.split('-').next().is_some_and(|p| p.eq_ignore_ascii_case(primary));
    let candidates: Vec<&'static str> = LANGUAGES.into_iter().filter(same).collect();
    let region = parts[1..].iter().find(|p| p.len() == 2 && p.bytes().all(|b| b.is_ascii_alphabetic()));
    let there = region.and_then(|r| candidates.iter().find(|l| l[l.len() - 2..].eq_ignore_ascii_case(r)));
    there.or(candidates.first()).copied()
}

/// 3.x's `isLowSpecHardware`: under 8 GiB of memory, or under 4 cores.
pub fn is_small_pc(memory: u64, cores: usize) -> bool {
    memory < 8 * 1024 * 1024 * 1024 || cores < 4
}

fn small_pc() -> bool {
    let cores = std::thread::available_parallelism().map_or(4, usize::from);
    is_small_pc(total_memory().unwrap_or(u64::MAX), cores)
}

#[cfg(windows)]
fn total_memory() -> Option<u64> {
    use windows::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: `status` is one MEMORYSTATUSEX that says how long it is.
    unsafe { GlobalMemoryStatusEx(&raw mut status) }.ok()?;
    Some(status.ullTotalPhys)
}

#[cfg(not(windows))]
fn total_memory() -> Option<u64> {
    None
}

/// The language Windows shows itself in.
#[cfg(windows)]
fn display_language() -> String {
    use windows::Win32::Globalization::{GetUserDefaultUILanguage, LCIDToLocaleName};
    let mut name = [0u16; 85];
    // SAFETY: the buffer's length goes with it (LOCALE_NAME_MAX_LENGTH).
    let len = unsafe { LCIDToLocaleName(u32::from(GetUserDefaultUILanguage()), Some(&mut name), 0) };
    String::from_utf16_lossy(&name[..usize::try_from(len - 1).unwrap_or(0)])
}

#[cfg(not(windows))]
fn display_language() -> String {
    String::new()
}

/// Writes the file the way 3.x does: two-space JSON, no trailing newline, to
/// a temp file beside the real one and then renamed over it, so a reader or a
/// crash mid-write sees the old file or the new one, never half of one.
pub fn save(path: &Path, s: &Settings) -> io::Result<()> {
    write(path, s, &WRITING.lock().unwrap_or_else(|e| e.into_inner()))
}

/// One writer at a time: the window and the schedule's own runner save the same
/// file from different threads.
static WRITING: Mutex<()> = Mutex::new(());

/// Reads the file, changes it and writes it back, with no other save in between.
pub fn update(path: &Path, change: impl FnOnce(&mut Settings)) -> io::Result<()> {
    let one = WRITING.lock().unwrap_or_else(|e| e.into_inner());
    let mut s = load(path);
    change(&mut s);
    write(path, &s, &one)
}

fn write(path: &Path, s: &Settings, _one: &MutexGuard<'_, ()>) -> io::Result<()> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        fs::create_dir_all(dir)?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(format!(".{}.tmp", std::process::id()));
    let tmp = PathBuf::from(tmp);
    let json = serde_json::to_string_pretty(s).map_err(io::Error::other)?;
    fs::write(&tmp, json)?;
    fs::rename(&tmp, path).inspect_err(|_| {
        let _ = fs::remove_file(&tmp);
    })
}

/// The theme to paint. 3.x only trusts `theme` once the UI has written its
/// real choice (`themeSynced`); before that it is System.
pub fn effective_theme(s: &Settings) -> ThemeChoice {
    if s.theme_synced { s.theme } else { ThemeChoice::System }
}
