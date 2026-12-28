//! The two things that stop a cleaner taking a file it should not (3.x
//! `lib/cleanGuards.js` and `lib/exclusionInput.js`), and how the saved settings
//! become them (`cleanGuardsFrom` in `services/settings.js`).
//!
//! Both ship as defaults rather than as options nobody finds: the cleaner carries
//! an exclusion list of sixteen path fragments and an "ignore the last 24 hours"
//! switch that is on out of the box. A setting that quietly does nothing is worse
//! than no setting, because the person stops checking; so the guards are read in
//! one place, [`hold_reason`], that every action that takes a file goes through.
use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use super::glob::FoundFile;
use super::path_guard::PathGuard;
use crate::settings::Settings;

/// Paths no cleaner may take a file from, whatever a rule says.
///
/// Not caches: places where something that looks like junk is load-bearing. An
/// antivirus quarantine holds live malware samples, a restore folder holds the
/// machine's own rollback data, and the component store's catalogue is what
/// Windows validates its own files against. Lower-case substrings of a
/// forward-slash, separator-wrapped path: directory names, not patterns that
/// need a glob engine. The person's own list is added to this, never replaces it.
pub const DEFAULT_EXCLUDED: [&str; 17] = [
    "/system volume information/",
    "/$recycle.bin/",
    "/_restore/",
    "/config.msi/",
    "/windows/security/",
    "/windows/system32/catroot/",
    "/windows/system32/catroot2/",
    "/windows/system32/usmt/",
    "/windows/servicing/",
    "/windows/winsxs/",
    "/windows/twain_32/",
    "/uninstall information/",
    "/quarantine/",
    "/virusdefs/",
    "/sendto/",
    "/i386/",
    // Where File Explorer keeps the folders pinned to Quick access.
    "/f01b4d95cf55d32a.automaticdestinations-ms/",
];

/// One comparable spelling for a path: trimmed, lower-cased, forward-slashed,
/// and wrapped in separators so a pattern like `/i386/` matches a folder called
/// i386 and not a file called `loader-i386.dll`. Empty for nothing usable.
pub fn normalize_path(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let slashed = trimmed.replace('\\', "/").to_lowercase();
    format!("/{}/", slashed.trim_start_matches('/').trim_end_matches('/'))
}

/// What someone typed into Settings as a folder, as a matchable pattern: that
/// folder and everything under it, and nothing that merely starts with the same
/// letters ("C:\Games" must not exclude "C:\GamesBackup"; the surrounding
/// separators do exactly that). `None` for nothing usable, so a blank entry can
/// never match everything.
pub fn to_exclude_pattern(folder: &str) -> Option<String> {
    let n = normalize_path(folder);
    (!n.is_empty()).then_some(n)
}

/// Whether a file's own extension is in the list. The *last* extension only
/// ("backup.iso.tmp" is a .tmp file; matching `.iso` anywhere in the name would
/// protect the one file the person least meant to keep). A leading dot is a name,
/// not an extension: `.gitignore` is a file called that.
pub fn matches_extension(path: &str, extensions: &[String]) -> bool {
    if extensions.is_empty() {
        return false;
    }
    let name = path.rsplit(['\\', '/']).next().unwrap_or("");
    // 3.x: /[^.](\.[A-Za-z0-9_-]+)$/ on the file name.
    let Some(dot) = name.rfind('.') else { return false };
    let (stem, ext) = (&name[..dot], &name[dot..]);
    let ext_ok = ext.len() > 1 && ext[1..].chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    let stem_ok = stem.chars().last().is_some_and(|c| c != '.');
    if !ext_ok || !stem_ok {
        return false;
    }
    let found = ext.to_lowercase();
    extensions.iter().any(|e| e.to_lowercase() == found)
}

/// Whether this file sits inside somewhere nothing may be taken from. Substring,
/// not prefix: the defaults are directory names that can appear at any depth
/// (`/quarantine/` is a folder inside an antivirus's own install, wherever that
/// is), while a user's entry is absolute and so only ever matches at the front.
pub fn is_excluded(path: &str, user_folders: &[String], user_extensions: &[String]) -> bool {
    // Extensions first and cheaply: one string compare against the file's own
    // suffix, where the folder check normalises the whole path.
    if matches_extension(path, user_extensions) {
        return true;
    }
    let haystack = normalize_path(path);
    if haystack.is_empty() {
        return false;
    }
    DEFAULT_EXCLUDED.iter().any(|p| haystack.contains(p))
        || user_folders.iter().filter_map(|f| to_exclude_pattern(f)).any(|p| haystack.contains(&p))
}

/// Whether a file was touched too recently to be safe to take. The temp folder
/// is the one place where a file being written right now looks exactly like one
/// abandoned two years ago: an installer halfway through unpacking, a game
/// writing a shader cache. `hours` of 0 turns the guard off, which is what
/// someone who wants everything gone expects that number to mean. An unknown age
/// (a modified time of 0) is not held back.
pub fn is_too_recent(mtime_ms: u64, hours: f64, now_ms: u64) -> bool {
    if !hours.is_finite() || hours <= 0.0 || mtime_ms == 0 {
        return false;
    }
    (now_ms as f64 - mtime_ms as f64) < hours * 60.0 * 60.0 * 1000.0
}

/// A file the guards held back, and why. Reported rather than dropped: "Cleaned 4
/// files" when the person could see six is the small dishonesty that makes people
/// stop trusting a number, and the reason is the only way anyone discovers that
/// their own exclusion is what held a file back.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct Held {
    pub path: String,
    pub reason: String,
}

/// What the guards need to judge one file.
#[derive(Debug, Clone)]
pub struct HoldOptions<'a> {
    pub exclude_folders: &'a [String],
    pub exclude_extensions: &'a [String],
    pub skip_recent_hours: f64,
    /// For rules nobody curated (the person's own locations, imported cleaners):
    /// nothing in Windows, Program Files, a profile's own folders or Prune's
    /// Quarantine, whatever the pattern matched. The curated rules legitimately
    /// clean under Windows and so pass `None`.
    pub protect: Option<&'a PathGuard>,
    pub now_ms: u64,
}

fn now_ms() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

impl HoldOptions<'static> {
    /// No guards from the person: only the built-in protected folders.
    pub fn none() -> Self {
        HoldOptions {
            exclude_folders: &[],
            exclude_extensions: &[],
            skip_recent_hours: 0.0,
            protect: None,
            now_ms: now_ms(),
        }
    }
}

/// Why one file must be left alone, or `None` when it may be taken. In 3.x's
/// order and words: an exclusion (the reason tells a folder from a file type,
/// because they are fixed in different places), then the age, then a protected
/// place. A Preview judges files one at a time as it walks, so it can count and
/// list them without holding the whole set; Clean uses exactly this, so what
/// Preview lists is exactly what Clean takes.
pub fn hold_reason(path: &str, mtime_ms: u64, o: &HoldOptions) -> Option<String> {
    if is_excluded(path, o.exclude_folders, o.exclude_extensions) {
        return Some(
            if matches_extension(path, o.exclude_extensions) {
                "an excluded file type"
            } else {
                "in an excluded folder"
            }
            .to_owned(),
        );
    }
    if is_too_recent(mtime_ms, o.skip_recent_hours, o.now_ms) {
        return Some(format!("modified in the last {} hours", o.skip_recent_hours));
    }
    if let Some(guard) = o.protect
        && let Some(reason) = guard.reason(path)
    {
        return Some(format!("protected: {reason}"));
    }
    None
}

/// Splits a rule's candidate files into what may be taken and what may not.
pub fn partition(files: &[FoundFile], o: &HoldOptions) -> (Vec<FoundFile>, Vec<Held>) {
    let mut cleanable = Vec::new();
    let mut held = Vec::new();
    for file in files {
        match hold_reason(&file.path, file.mtime_ms, o) {
            Some(reason) => held.push(Held { path: file.path.clone(), reason }),
            None => cleanable.push(file.clone()),
        }
    }
    (cleanable, held)
}

/// How a clean takes a file away.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Removal {
    /// Moved aside where it can be put back. The default, and what anything unrecognised means.
    #[default]
    Quarantine,
    /// Deleted outright. Only ever from the exact word, never from a fallback.
    Delete,
}

/// `normalizeRemoval`: `delete` only when it is exactly that. A missing key, a
/// typo, a value from a future version is Quarantine, the reversible one; the
/// choice that cannot be undone never comes from a fallback.
pub fn normalize_removal(value: Option<&str>) -> Removal {
    if value == Some("delete") { Removal::Delete } else { Removal::Quarantine }
}

/// JavaScript's `Number(value)` for the values a settings file can hold.
fn js_number(value: Option<&Value>) -> f64 {
    match value {
        Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(s)) => {
            let t = s.trim();
            if t.is_empty() { 0.0 } else { t.parse::<f64>().unwrap_or(f64::NAN) }
        }
        Some(Value::Bool(b)) => f64::from(u8::from(*b)),
        Some(Value::Null) | None => {
            // Number(null) is 0; Number(undefined) is NaN. Both leave a guard off.
            0.0
        }
        Some(_) => f64::NAN,
    }
}

/// `normalizePasses`: 1 or 3. Anything else is 1, the cheap one: a setting that
/// silently becomes a multi-hour job is worse than one that quietly does less.
pub fn normalize_passes(value: Option<&Value>) -> u32 {
    if js_number(value) == 3.0 { 3 } else { 1 }
}

/// `normalizeWipeDrive`: `D:` for a bare drive letter, nothing for anything else
/// (a path, a typo): the wipe fills this drive.
pub fn normalize_wipe_drive(value: Option<&Value>) -> Option<String> {
    let text = value?.as_str()?.trim();
    let b = text.as_bytes();
    (b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':').then(|| text.to_uppercase())
}

fn string_list(value: Option<&Value>) -> Vec<String> {
    match value {
        Some(Value::Array(items)) => items.iter().filter_map(|v| v.as_str().map(str::to_owned)).collect(),
        _ => Vec::new(),
    }
}

/// Everything a clean consults: the guards, and how files are taken away.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct CleanGuards {
    pub exclude_folders: Vec<String>,
    pub exclude_extensions: Vec<String>,
    /// Sites whose cookies are kept.
    pub cookie_keep_list: Vec<String>,
    /// 0 turns the recency guard off.
    pub skip_recent_hours: f64,
    /// `false` means the Recycle Bin instead of Prune's Quarantine.
    pub auto_quarantine: bool,
    pub removal: Removal,
    /// 0 (just delete), 1 or 3 overwrite passes before a permanent delete.
    pub overwrite_passes: u32,
    pub wipe_drive: Option<String>,
    pub wipe_passes: u32,
    pub delete_locked_on_restart: bool,
    /// Lower-case names of the installed programs, for rules that need one. Not
    /// saved: fetched once per request by the caller.
    #[serde(skip)]
    pub installed_program_names: HashSet<String>,
}

impl Default for CleanGuards {
    /// What `cleanGuardsFrom({})` gives: nothing excluded, Quarantine, no overwrite.
    fn default() -> Self {
        CleanGuards {
            exclude_folders: Vec::new(),
            exclude_extensions: Vec::new(),
            cookie_keep_list: Vec::new(),
            skip_recent_hours: 0.0,
            auto_quarantine: true,
            removal: Removal::Quarantine,
            overwrite_passes: 0,
            wipe_drive: None,
            wipe_passes: 1,
            delete_locked_on_restart: false,
            installed_program_names: HashSet::new(),
        }
    }
}

impl CleanGuards {
    /// `cleanGuardsFrom`: a named translation rather than the whole settings
    /// object, so a typo in a key name cannot silently mean "no guard".
    ///
    /// `removal_override` is Deep Clean's confirm bar asking for *this run only*
    /// (`quarantine` or `delete`); anything else falls through to the saved
    /// setting, so a bad override can only ever make a run safer, never more
    /// destructive, and the Recycle Bin choice is untouched by it. Only an
    /// explicit `false` turns Quarantine off (a file written before the key
    /// existed keeps the safer behaviour); overwrite needs the exact `true`; so
    /// does deleting locked files at restart (a machine-wide registry write that
    /// needs administrator).
    pub fn from_settings(settings: &Settings, removal_override: Option<&str>) -> CleanGuards {
        let get = |key: &str| settings.rest.get(key);
        let hours = js_number(get("skipRecentHours"));
        let saved = get("deepCleanRemoval").and_then(Value::as_str);
        let removal = match removal_override {
            Some(o @ ("quarantine" | "delete")) => normalize_removal(Some(o)),
            _ => normalize_removal(saved),
        };
        CleanGuards {
            exclude_folders: string_list(get("excludeFolders")),
            exclude_extensions: string_list(get("excludeExtensions")),
            cookie_keep_list: string_list(get("cookieKeepList")),
            skip_recent_hours: if hours.is_finite() && hours > 0.0 { hours } else { 0.0 },
            auto_quarantine: get("autoQuarantine") != Some(&Value::Bool(false)),
            removal,
            overwrite_passes: if get("overwriteBeforeDelete") == Some(&Value::Bool(true)) {
                normalize_passes(get("overwritePasses"))
            } else {
                0
            },
            wipe_drive: normalize_wipe_drive(get("wipeDrive")),
            wipe_passes: normalize_passes(get("wipePasses")),
            delete_locked_on_restart: get("deleteLockedFilesOnRestart") == Some(&Value::Bool(true)),
            installed_program_names: HashSet::new(),
        }
    }

    /// The per-file guards, for a curated rule (no protected-places check) or,
    /// with `protect`, for one nobody curated.
    pub fn hold_options<'a>(&'a self, protect: Option<&'a PathGuard>) -> HoldOptions<'a> {
        HoldOptions {
            exclude_folders: &self.exclude_folders,
            exclude_extensions: &self.exclude_extensions,
            skip_recent_hours: self.skip_recent_hours,
            protect,
            now_ms: now_ms(),
        }
    }
}
