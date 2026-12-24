//! Which file names count as junk (3.x `lib/junkPatterns.js`).
//!
//! The list can be edited, so most of this is saying no: a pattern that would
//! match everything, programs, or the file that gives a folder its icon is
//! refused before it can be saved, and such files are refused again by name at
//! the scan whatever the pattern said.
//!
//! A pattern is matched against a file's **name** only, ignoring case: `*` is
//! any run of characters (none included), `?` exactly one, and a trailing `.*`
//! also matches a name with no extension. Nothing else is special.
use std::collections::HashSet;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JunkPattern {
    pub pattern: String,
    pub enabled: bool,
}

/// What a new install starts with and Reset puts back. Each is here for a reason,
/// and two are listed but off so they are turned on knowingly.
pub const DEFAULT_JUNK_PATTERNS: [(&str, bool); 11] = [
    // Scratch files a program means to delete when it is done, left by crashes
    // and killed installers.
    ("*.tmp", true),
    ("*.temp", true),
    // Office's owner files, orphaned when it closes badly. Never pre-ticked:
    // some people start their own file names with a tilde.
    ("~*.*", true),
    // Editor backups. A backup can be the only copy from before a bad save.
    ("*.~*", true),
    // Check Disk's recovered fragments, and no other .chk (see `match_name`).
    ("*.chk", true),
    // Renamed aside before an update; often the only copy of an old setting.
    ("*.old", true),
    // Windows Help's index cache, rebuilt on demand.
    ("*.gid", true),
    // Crash dumps: large, and kept on purpose only by someone debugging.
    ("*.dmp", true),
    // Explorer's old per-folder thumbnail cache.
    ("thumbs.db", true),
    // A deliberate backup is the opposite of junk.
    ("*.bak", false),
    // Logs are what anyone reaches for when something breaks.
    ("*.log", false),
];

/// Whose results start ticked: names that are never the only copy of anything.
/// A pattern the person adds is never among them.
pub const PRESELECTED_PATTERNS: [&str; 4] = ["*.tmp", "*.temp", "*.gid", "thumbs.db"];

/// Programs, libraries, drivers, installers and what Windows loads with them:
/// never offered, and refused in the list.
pub const NEVER_EXTENSIONS: [&str; 14] =
    ["exe", "dll", "sys", "msi", "msp", "msu", "com", "scr", "cpl", "ocx", "drv", "efi", "mui", "cat"];

/// How Windows gives a folder its icon and localized name.
const DESKTOP_INI: &str = "desktop.ini";
/// The one pattern that is more than a name.
const CHK_PATTERN: &str = "*.chk";

pub const MAX_PATTERN_LENGTH: usize = 64;
pub const MAX_PATTERNS: usize = 100;

/// Why a pattern, or a list of them, cannot be saved. The screen says it in the
/// person's language from [`Refusal::code`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    Empty,
    Long,
    Separator,
    Invalid,
    Everything,
    Executable,
    DesktopIni,
    Duplicate,
    TooMany,
}

impl Refusal {
    pub fn code(self) -> &'static str {
        match self {
            Refusal::Empty => "empty",
            Refusal::Long => "long",
            Refusal::Separator => "separator",
            Refusal::Invalid => "invalid",
            Refusal::Everything => "everything",
            Refusal::Executable => "executable",
            Refusal::DesktopIni => "desktopIni",
            Refusal::Duplicate => "duplicate",
            Refusal::TooMany => "tooMany",
        }
    }
}

fn lower(text: &str) -> Vec<char> {
    text.chars().map(|c| c.to_lowercase().next().unwrap_or(c)).collect()
}

/// `*` and `?` over a whole name, both already lower-cased. Backtracks to the
/// last `*` only, so no pattern can make it slow.
fn wildcard(pattern: &[char], name: &[char]) -> bool {
    let (mut p, mut n) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while n < name.len() {
        if p < pattern.len() && pattern[p] == '*' {
            star = Some((p, n));
            p += 1;
        } else if p < pattern.len() && (pattern[p] == '?' || pattern[p] == name[n]) {
            p += 1;
            n += 1;
        } else if let Some((at, taken)) = star {
            p = at + 1;
            n = taken + 1;
            star = Some((at, taken + 1));
        } else {
            return false;
        }
    }
    pattern[p..].iter().all(|&c| c == '*')
}

/// Whether `name` matches, with Windows' rule that a trailing `.*` also matches
/// a name with no extension.
pub fn matches_glob(pattern: &str, name: &str) -> bool {
    let name = lower(name);
    let mut body = lower(pattern);
    if body.len() > 2 && body.ends_with(&['.', '*']) {
        body.truncate(body.len() - 2);
        return wildcard(&body, &name)
            || name.iter().enumerate().any(|(i, &c)| c == '.' && wildcard(&body, &name[..i]));
    }
    wildcard(&body, &name)
}

/// The pattern, trimmed, or why it cannot be used.
pub fn validate_pattern(raw: &str) -> Result<String, Refusal> {
    let pattern = raw.trim();
    if pattern.is_empty() {
        return Err(Refusal::Empty);
    }
    if pattern.encode_utf16().count() > MAX_PATTERN_LENGTH {
        return Err(Refusal::Long);
    }
    if pattern.contains(['\\', '/', ':']) {
        return Err(Refusal::Separator);
    }
    if pattern.chars().any(|c| matches!(c, '<' | '>' | '"' | '|') || c < ' ') {
        return Err(Refusal::Invalid);
    }
    if pattern.chars().all(|c| matches!(c, '*' | '?' | '.') || c.is_whitespace()) {
        return Err(Refusal::Everything);
    }
    // An extension that can only be a program's is refused outright. A bare `*`
    // extension means "any": the scan drops the programs it reaches by name.
    if let Some((_, extension)) = pattern.rsplit_once('.')
        && extension != "*"
        && NEVER_EXTENSIONS.iter().any(|never| matches_glob(extension, never))
    {
        return Err(Refusal::Executable);
    }
    if matches_glob(pattern, DESKTOP_INI) {
        return Err(Refusal::DesktopIni);
    }
    Ok(pattern.to_owned())
}

pub fn default_patterns() -> Vec<JunkPattern> {
    DEFAULT_JUNK_PATTERNS.iter().map(|&(p, enabled)| JunkPattern { pattern: p.to_owned(), enabled }).collect()
}

/// A plain string is an enabled pattern; only an explicit `false` turns one off.
fn entry_of(value: &Value) -> (&str, bool) {
    match value {
        Value::String(s) => (s, true),
        other => (
            other.get("pattern").and_then(Value::as_str).unwrap_or(""),
            other.get("enabled") != Some(&Value::Bool(false)),
        ),
    }
}

/// The saved list as everything can rely on it: valid entries, in order, without
/// duplicates, capped. Anything that is not a list is the defaults; an empty
/// list stays empty, because removing every pattern is a choice.
pub fn normalize_patterns(value: Option<&Value>) -> Vec<JunkPattern> {
    let Some(Value::Array(list)) = value else { return default_patterns() };
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for (raw, enabled) in list.iter().map(entry_of) {
        let Ok(pattern) = validate_pattern(raw) else { continue };
        if seen.insert(pattern.to_lowercase()) {
            out.push(JunkPattern { pattern, enabled });
            if out.len() >= MAX_PATTERNS {
                break;
            }
        }
    }
    out
}

/// A list about to be saved: refused whole over its first bad entry, so a typo is
/// answered rather than dropped. The `String` is the entry at fault.
pub fn check_list(list: &[JunkPattern]) -> Result<Vec<JunkPattern>, (Refusal, String)> {
    if list.len() > MAX_PATTERNS {
        return Err((Refusal::TooMany, String::new()));
    }
    let mut seen = HashSet::new();
    let mut out = Vec::new();
    for entry in list {
        let pattern = validate_pattern(&entry.pattern).map_err(|why| (why, entry.pattern.clone()))?;
        if !seen.insert(pattern.to_lowercase()) {
            return Err((Refusal::Duplicate, pattern));
        }
        out.push(JunkPattern { pattern, enabled: entry.enabled });
    }
    Ok(out)
}

pub fn is_preselected(pattern: &str) -> bool {
    PRESELECTED_PATTERNS.iter().any(|p| pattern.eq_ignore_ascii_case(p))
}

/// An enabled pattern, ready to match.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compiled {
    pub pattern: String,
    pub preselected: bool,
    chk: bool,
}

/// `FILE0000.CHK`: the names Check Disk writes.
fn is_chk_fragment(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.len() == 12 && n.starts_with("file") && n.ends_with(".chk") && n.as_bytes()[4..8].iter().all(u8::is_ascii_digit)
}

/// `FOUND.000`: the folders Check Disk puts them in.
fn is_found_folder(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    n.len() == 9 && n.starts_with("found.") && n.as_bytes()[6..].iter().all(u8::is_ascii_digit)
}

impl Compiled {
    /// The name alone, before the question of where a `.chk` sits.
    pub fn matches_name(&self, name: &str) -> bool {
        if self.chk { is_chk_fragment(name) } else { matches_glob(&self.pattern, name) }
    }
}

/// The enabled patterns in list order: the first that matches a file is the
/// group it is shown under.
pub fn compile(patterns: &[JunkPattern]) -> Vec<Compiled> {
    let mut seen = HashSet::new();
    patterns
        .iter()
        .filter_map(|p| validate_pattern(&p.pattern).ok().map(|pattern| (pattern, p.enabled)))
        .filter(|(pattern, _)| seen.insert(pattern.to_lowercase()))
        .filter(|(_, enabled)| *enabled)
        .map(|(pattern, _)| Compiled {
            preselected: is_preselected(&pattern),
            chk: pattern.eq_ignore_ascii_case(CHK_PATTERN),
            pattern,
        })
        .collect()
}

/// The first pattern this file matches. `parent_name` is its folder, and
/// `parent_is_drive_child` whether that folder sits directly on a drive: Check
/// Disk fragments only ever appear there.
pub fn match_name<'a>(
    name: &str,
    compiled: &'a [Compiled],
    parent_name: &str,
    parent_is_drive_child: bool,
) -> Option<&'a Compiled> {
    compiled
        .iter()
        .find(|c| c.matches_name(name) && (!c.chk || (parent_is_drive_child && is_found_folder(parent_name))))
}

/// Why a file is never offered, by its name alone.
pub fn file_name_refusal(name: &str) -> Option<&'static str> {
    if name.eq_ignore_ascii_case(DESKTOP_INI) {
        return Some("desktopIni");
    }
    match name.rsplit_once('.') {
        Some((_, extension)) if NEVER_EXTENSIONS.iter().any(|n| extension.eq_ignore_ascii_case(n)) => {
            Some("executable")
        }
        _ => None,
    }
}
