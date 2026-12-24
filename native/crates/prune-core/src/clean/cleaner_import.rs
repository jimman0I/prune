//! Importing a cleaner XML file as Deep Clean rules.
//!
//! A subset, on purpose: `<cleaner>`, `<var>`, `<option>` and `<action
//! command="delete">` searching by `file`, `glob`, `walk.files` or `walk.all`.
//! Everything else is skipped, never guessed at, and counted by what it was, so
//! the person is told what they did not get. Two cases look importable and are
//! not: an action filtered by a regular expression (without the filter it would
//! delete far more than meant), and `walk.top` / `deep`.
//!
//! Nothing in the file is executed or fetched. Its paths go through Prune's own
//! expansion and, when run, every guard a rule has plus the protected places,
//! because nobody here curated them.
use std::collections::HashSet;
use std::path::Path;

use serde::{Deserialize, Serialize};

use super::custom_locations::wildcard_too_high;
use super::expand::expand_path;
use super::rules::{Action, Rule};
use super::xml::{self, Element};

/// Real cleaner files are under 20 KB.
pub const MAX_XML_BYTES: usize = 512 * 1024;
const MAX_OPTIONS: usize = 200;
const MAX_ACTIONS: usize = 5000;
const MAX_PATHS_PER_ACTION: usize = 64;
const MAX_VAR_DEPTH: usize = 8;
/// No Windows path is longer; a variable that grows past it refers to itself.
const MAX_PATH_CHARS: usize = 32_767;

/// The `%VARIABLES%` the expansion knows.
const KNOWN_ENV: [&str; 13] = [
    "APPDATA",
    "LOCALAPPDATA",
    "LOCALAPPDATALOW",
    "SYSTEMROOT",
    "WINDIR",
    "PROGRAMDATA",
    "COMMONAPPDATA",
    "SYSTEMDRIVE",
    "PROGRAMFILES",
    "PROGRAMFILES(X86)",
    "USERPROFILE",
    "TEMP",
    "WINDOWSSYSTEM",
];
const FILTER_ATTRS: [&str; 4] = ["regex", "nregex", "wholeregex", "nwholeregex"];

/// A file that cannot be imported at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportError {
    /// `tooLarge`, `notXml`, `notCleaner`, `noId` or `unreadable`.
    pub code: &'static str,
    pub message: String,
}

fn refuse<T>(code: &'static str, message: impl Into<String>) -> Result<T, ImportError> {
    Err(ImportError { code, message: message.into() })
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tally {
    pub total: u64,
    pub imported: u64,
    pub skipped: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skip {
    /// `command`, `search`, `filter`, `os`, `variable` or `path`.
    pub kind: String,
    pub detail: String,
    pub count: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Report {
    pub options: Tally,
    pub actions: Tally,
    pub skipped: Vec<Skip>,
}

impl Report {
    fn skip(&mut self, kind: &str, detail: &str) {
        match self.skipped.iter_mut().find(|s| s.kind == kind && s.detail == detail) {
            Some(known) => known.count += 1,
            None => self.skipped.push(Skip { kind: kind.into(), detail: detail.into(), count: 1 }),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Imported {
    pub id: String,
    pub label: String,
    pub description: String,
    pub rules: Vec<Rule>,
    pub report: Report,
}

/// A safe id fragment: lower-case letters, digits and underscores.
fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.to_lowercase().chars() {
        if c.is_ascii_lowercase() || c.is_ascii_digit() {
            out.push(c);
        } else if !out.ends_with('_') {
            out.push('_');
        }
    }
    out.trim_matches('_').chars().take(40).collect()
}

type Vars = Vec<(String, Vec<String>)>;

/// The values of each `<var>` that apply on Windows.
fn variables(root: &Element) -> Vars {
    let mut vars: Vars = Vec::new();
    for var in root.children_named("var") {
        let Some(name) = var.attr("name").filter(|n| !n.is_empty()) else { continue };
        let values = var
            .children_named("value")
            .filter(|v| v.attr("os").is_none_or(|os| os.is_empty() || os.eq_ignore_ascii_case("windows")))
            .map(Element::collapsed_text)
            .filter(|v| !v.is_empty())
            .collect();
        match vars.iter_mut().find(|(n, _)| n == name) {
            Some(known) => known.1 = values,
            None => vars.push((name.to_owned(), values)),
        }
    }
    vars
}

/// `$$name$$` resolved against the cleaner's variables: one path for each
/// combination of values, or what could not be resolved.
fn substitute(path: &str, vars: &Vars) -> Result<Vec<String>, String> {
    let mut results = vec![path.to_owned()];
    for _ in 0..MAX_VAR_DEPTH {
        let mut changed = false;
        let mut next = Vec::new();
        for current in &results {
            let Some(open) = current.find("$$") else {
                next.push(current.clone());
                continue;
            };
            let Some(close) = current[open + 2..].find("$$").map(|i| open + 2 + i) else {
                return Err(current[open..].to_owned());
            };
            let name = &current[open + 2..close];
            let values = vars
                .iter()
                .find(|(n, _)| n == name)
                .or_else(|| vars.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)))
                .map(|(_, v)| v)
                .filter(|v| !v.is_empty());
            let Some(values) = values else { return Err(format!("$${name}$$")) };
            for value in values {
                let replaced = format!("{}{value}{}", &current[..open], &current[close + 2..]);
                if replaced.len() > MAX_PATH_CHARS || next.len() >= MAX_PATHS_PER_ACTION {
                    return Err("(too many combinations)".into());
                }
                next.push(replaced);
            }
            changed = true;
        }
        results = next;
        if results.len() > MAX_PATHS_PER_ACTION {
            return Err("(too many combinations)".into());
        }
        if !changed {
            return Ok(results);
        }
    }
    // Still holding a `$$` after that much nesting: a variable that refers to
    // itself, directly or round a loop.
    let stuck = results.iter().find(|r| r.contains("$$")).or(results.first()).cloned().unwrap_or_default();
    let open = stuck.find("$$").unwrap_or(0);
    match stuck.get(open + 2..).and_then(|rest| rest.find("$$")) {
        Some(close) => Err(stuck[open..open + 2 + close + 2].to_owned()),
        None => Err(stuck[open..].to_owned()),
    }
}

/// Backslashes, none doubled, none trailing.
fn normalize_slashes(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for c in path.chars() {
        let c = if c == '/' { '\\' } else { c };
        if c != '\\' || !out.ends_with('\\') {
            out.push(c);
        }
    }
    out.truncate(out.trim_end_matches('\\').len());
    out
}

/// The first `%NAME%` the expansion does not know.
fn unknown_token(path: &str) -> Option<String> {
    let mut at = 0;
    while let Some(open) = path[at..].find('%').map(|i| at + i) {
        let close = path[open + 1..].find('%').map(|i| open + 1 + i)?;
        let name = &path[open + 1..close];
        // A token is a short run of name characters; anything else is a literal
        // % in a folder name.
        if !name.is_empty() && name.encode_utf16().count() <= 24 && !name.contains(['\\', '/', '*', '?']) {
            if !KNOWN_ENV.iter().any(|k| k.eq_ignore_ascii_case(name)) {
                return Some(format!("%{name}%"));
            }
            at = close + 1;
        } else {
            at = close;
        }
    }
    None
}

/// Why a resolved path is not acceptable: the variable at fault, or `None` for
/// the path itself.
fn path_problem(path: &str) -> Result<(), Option<String>> {
    let b = path.as_bytes();
    let drive = b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':';
    if path.is_empty() || path.contains("..") || !(drive || path.starts_with('%') || path.starts_with('~')) {
        return Err(None);
    }
    if let Some(token) = unknown_token(path) {
        return Err(Some(token));
    }
    let expanded = expand_path(path);
    let e = expanded.as_bytes();
    if !(e.len() >= 3 && e[0].is_ascii_alphabetic() && e[1] == b':' && e[2] == b'\\') || wildcard_too_high(&expanded) {
        return Err(None);
    }
    Ok(())
}

/// One `<action>`: its paths and whether they name files only, or why it is left.
fn action_paths(action: &Element, vars: &Vars) -> Result<(Vec<String>, bool), (&'static str, String)> {
    if let Some(os) = action.attr("os").map(str::to_lowercase).filter(|os| !os.is_empty() && os != "windows") {
        return Err(("os", os));
    }
    let command = action.attr("command").unwrap_or("");
    if command != "delete" {
        return Err(("command", if command.is_empty() { "(none)".into() } else { command.into() }));
    }
    let search = action.attr("search").unwrap_or("");
    let files_only = matches!(search, "file" | "glob");
    if !files_only && !matches!(search, "walk.files" | "walk.all") {
        return Err(("search", if search.is_empty() { "(none)".into() } else { search.into() }));
    }
    if FILTER_ATTRS.iter().any(|a| action.attrs.contains_key(*a)) {
        return Err(("filter", "regex".into()));
    }
    let raw = action.attr("path").unwrap_or("").trim();
    if raw.is_empty() {
        return Err(("path", String::new()));
    }
    let resolved = substitute(raw, vars).map_err(|missing| ("variable", missing))?;
    let mut accepted = Vec::with_capacity(resolved.len());
    for candidate in resolved {
        let path = normalize_slashes(candidate.trim());
        match path_problem(&path) {
            Ok(()) => accepted.push(path),
            Err(Some(token)) => return Err(("variable", token)),
            Err(None) => return Err(("path", String::new())),
        }
    }
    Ok((accepted, files_only))
}

fn delete(paths: Vec<String>, files_only: bool) -> Action {
    let mut seen = HashSet::new();
    let paths = paths.into_iter().filter(|p| seen.insert(p.clone())).collect();
    Action::Delete { paths, exclude_names: Vec::new(), files_only, user_defined: true }
}

fn child_text(element: &Element, name: &str) -> String {
    element.first_child(name).map(Element::collapsed_text).unwrap_or_default()
}

/// Imports one cleaner file's text.
pub fn import(text: &str) -> Result<Imported, ImportError> {
    if text.len() > MAX_XML_BYTES {
        return refuse("tooLarge", format!("The file is larger than {} KB.", MAX_XML_BYTES / 1024));
    }
    let root = xml::parse(text).or_else(|e| refuse("notXml", e.to_string()))?;
    if root.name != "cleaner" {
        return refuse("notCleaner", "This is not a cleaner file.");
    }
    let id = slug(root.attr("id").unwrap_or(""));
    if id.is_empty() {
        return refuse("noId", "The cleaner has no id.");
    }
    let label = Some(child_text(&root, "label"))
        .filter(|l| !l.is_empty())
        .unwrap_or_else(|| root.attr("id").unwrap_or("").to_owned());
    let wrong_os = root.attr("os").map(str::to_lowercase).filter(|os| !os.is_empty() && os != "windows");
    let vars = variables(&root);

    let options: Vec<&Element> = root.children_named("option").collect();
    if options.len() > MAX_OPTIONS {
        return refuse("tooLarge", format!("More than {MAX_OPTIONS} options."));
    }
    let total: usize = options.iter().map(|o| o.children_named("action").count()).sum();
    if total > MAX_ACTIONS {
        return refuse("tooLarge", format!("More than {MAX_ACTIONS} actions."));
    }

    let mut report = Report {
        options: Tally { total: options.len() as u64, ..Tally::default() },
        actions: Tally { total: total as u64, ..Tally::default() },
        skipped: Vec::new(),
    };
    let mut rules = Vec::new();
    for option in options {
        let option_id = option.attr("id").unwrap_or("");
        let (mut trees, mut files) = (Vec::new(), Vec::new());
        let (mut seen, mut imported) = (0u64, 0u64);
        for action in option.children_named("action") {
            seen += 1;
            let judged = match &wrong_os {
                Some(os) => Err(("os", os.clone())),
                None => action_paths(action, &vars),
            };
            match judged {
                Ok((paths, files_only)) => {
                    if files_only { &mut files } else { &mut trees }.extend(paths);
                    imported += 1;
                }
                Err((kind, detail)) => report.skip(kind, &detail),
            }
        }
        report.actions.imported += imported;
        report.actions.skipped += seen - imported;
        if imported == 0 {
            report.options.skipped += 1;
            continue;
        }
        report.options.imported += 1;

        let warning = child_text(option, "warning");
        let mut actions = Vec::new();
        if !trees.is_empty() {
            actions.push(delete(trees, false));
        }
        if !files.is_empty() {
            actions.push(delete(files, true));
        }
        let number = rules.len() + 1;
        let fragment = Some(slug(option_id)).filter(|s| !s.is_empty()).unwrap_or_else(|| format!("option{number}"));
        let name = [child_text(option, "label"), option_id.to_owned()]
            .into_iter()
            .find(|n| !n.is_empty())
            .unwrap_or_else(|| format!("Option {number}"));
        rules.push(Rule {
            id: format!("imp_{id}_{fragment}"),
            category: label.clone(),
            name,
            description: [child_text(option, "description"), warning.clone()]
                .into_iter()
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join(" "),
            is_safe: false,
            recommended: false,
            risky: !warning.is_empty(),
            confirm_every_time: false,
            requires_program: None,
            actions,
            user_defined: false,
            imported: true,
        });
    }
    Ok(Imported { description: child_text(&root, "description"), id, label, rules, report })
}

/// [`import`] of a file on disk, refused by its size before it is read.
pub fn import_file(path: &Path) -> Result<Imported, ImportError> {
    let size = std::fs::metadata(path).or_else(|e| refuse("unreadable", e.to_string()))?.len();
    if size > MAX_XML_BYTES as u64 {
        return refuse("tooLarge", format!("The file is larger than {} KB.", MAX_XML_BYTES / 1024));
    }
    let bytes = std::fs::read(path).or_else(|e| refuse("unreadable", e.to_string()))?;
    import(&String::from_utf8_lossy(&bytes))
}
