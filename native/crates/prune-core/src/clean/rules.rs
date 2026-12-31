//! The Deep Clean rules (3.x `cleanerRules.js`: `loadCleanerRules` and
//! `normalizeRule`, over `data/cleaners.json`).
//!
//! A rule names what to clean and how: a list of actions, each of one kind
//! (delete files, remove registry keys, edit a JSON file, clear a browser
//! database, search the profile for files by name, wipe free space, run a
//! command). The data is 3.x's own file, embedded unchanged, so there is one
//! source of truth until the Electron tree is removed. Most of its rules are
//! written in the older shape (a bare `paths` list, or a `command`); those are
//! given an `actions` list here, so every rule keeps working with no migration
//! and nothing past this module ever looks at `paths` or `command` again.
//!
//! A rule that cannot be understood fails the whole load, naming itself. A
//! clear failure at the one broken rule beats a confusing one later, inside an
//! action that tries to act on a target that was never there; and a cleaner
//! that silently skips what it could not parse is a cleaner that does not do
//! what its list says.
use std::fmt;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// The rule data, as 3.x ships it.
const EMBEDDED: &str = include_str!("../../../../../backend/src/data/cleaners.json");

/// The rules added since 4.1. Kept apart so that 3.x, which reads the file
/// above and wants each of its rules in its own words, is left as it is.
const ADDED: &str = include_str!("rules_4x.json");

/// What one step of a rule does. Serialises as `{"type": "...", ...}` with
/// 3.x's type names and field names.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Action {
    /// Runs one command, such as `ipconfig /flushdns`.
    #[serde(rename = "shell")]
    Shell { command: String },
    /// Removes the files the paths match.
    #[serde(rename = "delete")]
    Delete {
        paths: Vec<String>,
        #[serde(default, rename = "excludeNames", skip_serializing_if = "Vec::is_empty")]
        exclude_names: Vec<String>,
        #[serde(default, rename = "filesOnly", skip_serializing_if = "is_false")]
        files_only: bool,
        /// A rule nobody curated (the person's own, an imported one): kept out of the protected places.
        #[serde(default, rename = "userDefined", skip_serializing_if = "is_false")]
        user_defined: bool,
    },
    /// Compacts a SQLite database in place.
    #[serde(rename = "sqlite.vacuum")]
    SqliteVacuum { path: String },
    /// Removes a registry key, or one value inside it.
    #[serde(rename = "winreg")]
    Winreg {
        key: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        value: Option<String>,
    },
    /// Removes one key (a slash-separated address) from a JSON file.
    #[serde(rename = "json")]
    Json { path: String, address: String },
    /// Clears a browser's cookie database, keeping the sites the person listed.
    #[serde(rename = "cookie")]
    Cookie { path: String },
    #[serde(rename = "chrome.autofill")]
    ChromeAutofill { path: String },
    #[serde(rename = "chrome.keywords")]
    ChromeKeywords { path: String },
    #[serde(rename = "chrome.history")]
    ChromeHistory { path: String },
    #[serde(rename = "mozilla.url.history")]
    MozillaUrlHistory { path: String },
    #[serde(rename = "mozilla.favicons")]
    MozillaFavicons { path: String },
    /// Looks for files by name everywhere under a root (the profile by default).
    #[serde(rename = "deepscan")]
    Deepscan {
        #[serde(default = "profile_root")]
        root: String,
        patterns: Vec<String>,
    },
    /// Overwrites the free space of a drive so deleted files cannot be recovered.
    #[serde(rename = "wipe.freespace")]
    WipeFreespace,
    /// Has Windows empty this account's Recycle Bin.
    #[serde(rename = "recyclebin.empty")]
    RecycleBinEmpty,
}

fn is_false(b: &bool) -> bool {
    !*b
}

/// 3.x: `action.root || '~'`.
fn profile_root() -> String {
    "~".to_owned()
}

impl Action {
    /// The `type` string 3.x uses for this kind of action.
    pub fn kind(&self) -> &'static str {
        match self {
            Action::Shell { .. } => "shell",
            Action::Delete { .. } => "delete",
            Action::SqliteVacuum { .. } => "sqlite.vacuum",
            Action::Winreg { .. } => "winreg",
            Action::Json { .. } => "json",
            Action::Cookie { .. } => "cookie",
            Action::ChromeAutofill { .. } => "chrome.autofill",
            Action::ChromeKeywords { .. } => "chrome.keywords",
            Action::ChromeHistory { .. } => "chrome.history",
            Action::MozillaUrlHistory { .. } => "mozilla.url.history",
            Action::MozillaFavicons { .. } => "mozilla.favicons",
            Action::Deepscan { .. } => "deepscan",
            Action::WipeFreespace => "wipe.freespace",
            Action::RecycleBinEmpty => "recyclebin.empty",
        }
    }
}

/// One cleaning rule, after normalising: it always has an `actions` list.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Rule {
    pub id: String,
    pub category: String,
    pub name: String,
    pub description: String,
    /// 3.x's data spells this `is_safe`.
    pub is_safe: bool,
    /// Ticked by default.
    pub recommended: bool,
    /// Loses data the person may want (history, cookies): never in the "recommended" preset.
    #[serde(skip_serializing_if = "is_false")]
    pub risky: bool,
    /// Asked about every time, never ticked by "select everything" (the free-space wipe).
    #[serde(rename = "confirmEveryTime", skip_serializing_if = "is_false")]
    pub confirm_every_time: bool,
    /// A launcher's rule applies only when this program is installed.
    #[serde(rename = "requiresProgram", skip_serializing_if = "Option::is_none")]
    pub requires_program: Option<String>,
    pub actions: Vec<Action>,
    /// The person's own rule or an imported cleaner: nobody curated its paths.
    #[serde(rename = "userDefined", skip_serializing_if = "is_false")]
    pub user_defined: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub imported: bool,
}

impl Rule {
    /// Whether all it does is look for file names through the whole user folder,
    /// which takes many seconds: no clean nobody is waiting for does that.
    pub fn only_searches(&self) -> bool {
        self.actions.iter().all(|a| matches!(a, Action::Deepscan { .. }))
    }
}

/// A rule, or the file of rules, that cannot be used.
#[derive(Debug, Clone, PartialEq)]
pub struct RuleError {
    pub id: Option<String>,
    pub message: String,
}

impl fmt::Display for RuleError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.id {
            Some(id) => write!(f, "rule \"{id}\": {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for RuleError {}

fn bad(id: Option<&str>, message: impl Into<String>) -> RuleError {
    RuleError { id: id.map(str::to_owned), message: message.into() }
}

/// The rule as written in a file, before `actions` is made.
#[derive(Deserialize)]
struct Raw {
    id: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    is_safe: bool,
    #[serde(default)]
    recommended: bool,
    #[serde(default)]
    risky: bool,
    #[serde(default, rename = "confirmEveryTime")]
    confirm_every_time: bool,
    #[serde(default, rename = "requiresProgram")]
    requires_program: Option<String>,
    #[serde(default)]
    paths: Option<Vec<String>>,
    #[serde(default)]
    command: Option<String>,
    #[serde(default, rename = "excludeNames")]
    exclude_names: Vec<String>,
    #[serde(default)]
    actions: Option<Vec<Value>>,
    #[serde(default, rename = "userDefined")]
    user_defined: bool,
    #[serde(default)]
    imported: bool,
}

/// `normalizeRule`: gives a rule its `actions`. A rule that has `actions` keeps
/// them (even an empty list: that is "already normalised", not "missing"); else
/// a `command` becomes one shell action; else `paths` becomes one delete action
/// carrying `excludeNames`; a rule with none of the three is an error that
/// names it.
pub fn normalize(value: Value) -> Result<Rule, RuleError> {
    let id = value.get("id").and_then(Value::as_str).map(str::to_owned);
    let raw: Raw = serde_json::from_value(value).map_err(|e| bad(id.as_deref(), e.to_string()))?;

    let actions = if let Some(list) = raw.actions {
        let mut actions = Vec::with_capacity(list.len());
        for (i, action) in list.into_iter().enumerate() {
            let parsed: Action =
                serde_json::from_value(action).map_err(|e| bad(Some(&raw.id), format!("action {}: {e}", i + 1)))?;
            actions.push(parsed);
        }
        actions
    } else if let Some(command) = raw.command {
        vec![Action::Shell { command }]
    } else if let Some(paths) = raw.paths {
        vec![Action::Delete { paths, exclude_names: raw.exclude_names, files_only: false, user_defined: false }]
    } else {
        return Err(bad(Some(&raw.id), "has none of actions/command/paths"));
    };

    Ok(Rule {
        id: raw.id,
        category: raw.category,
        name: raw.name,
        description: raw.description,
        is_safe: raw.is_safe,
        recommended: raw.recommended,
        risky: raw.risky,
        confirm_every_time: raw.confirm_every_time,
        requires_program: raw.requires_program,
        actions,
        user_defined: raw.user_defined,
        imported: raw.imported,
    })
}

/// A file of rules: a JSON list, every one of which must be understood.
pub fn parse_rules(json: &str) -> Result<Vec<Rule>, RuleError> {
    let value: Value = serde_json::from_str(json).map_err(|e| bad(None, format!("the rule file is not JSON: {e}")))?;
    let Value::Array(items) = value else {
        return Err(bad(None, "the rule file is not a list of rules"));
    };
    items.into_iter().map(normalize).collect()
}

/// `UNREVO_CLEANERS_PATH`: another whole rule set, how tests and the command
/// line's checks run a real clean against a temp folder. An empty value is unset.
fn override_path() -> Option<PathBuf> {
    std::env::var_os("UNREVO_CLEANERS_PATH").filter(|v| !v.is_empty()).map(PathBuf::from)
}

/// The two files built in, as one list. The searches through the profile stay
/// last, since the categories are shown in the order they first appear.
pub fn embedded_rules() -> Result<Vec<Rule>, RuleError> {
    let mut rules = parse_rules(EMBEDDED)?;
    let at = rules.iter().position(|r| r.category == "Deep scan").unwrap_or(rules.len());
    rules.splice(at..at, parse_rules(ADDED)?);
    Ok(rules)
}

/// Prune's rules (`loadCleanerRules` without the user's own): the embedded
/// file, or the whole of the override file when one is set. Read fresh every
/// call, as 3.x does; the set is small and this is never a hot path. A missing
/// or broken override is an error, never a fall back to the real rules: a test
/// pointed at a temp folder must not end up running the real set.
pub fn load_builtin() -> Result<Vec<Rule>, RuleError> {
    match override_path() {
        Some(path) => {
            let text = std::fs::read_to_string(&path)
                .map_err(|e| bad(None, format!("cannot read the rule file {}: {e}", path.display())))?;
            parse_rules(&text)
        }
        None => embedded_rules(),
    }
}

/// Prune's rules, then the person's own (the Custom locations rule and every
/// imported cleaner, which the caller loads). An override file is the whole set:
/// the user's rules are not added to it.
pub fn load_all(user: Vec<Rule>) -> Result<Vec<Rule>, RuleError> {
    let mut rules = load_builtin()?;
    if override_path().is_none() {
        rules.extend(user);
    }
    Ok(rules)
}
