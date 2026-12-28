//! Whether a newer Prune is out (3.x `updateCheck.js`): one question a day to
//! GitHub's release list, asked only while the setting is on. The page it offers
//! is built from the version it read, never taken from the answer.
use std::time::Duration;

use serde_json::Value;

pub const RELEASES_API: &str = "https://api.github.com/repos/jimman0I/prune/releases/latest";
pub const DAY_MS: u64 = 24 * 60 * 60 * 1000;
const TIMEOUT: Duration = Duration::from_secs(10);
const MOST: usize = 4 * 1024 * 1024;

/// `4.1.0` or `v4.1.0`, and nothing else.
pub fn parse_version(text: &str) -> Option<[u64; 3]> {
    let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
    let mut next = || {
        let part = parts.next().filter(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))?;
        part.parse().ok()
    };
    let out = [next()?, next()?, next()?];
    parts.next().is_none().then_some(out)
}

pub fn release_page(version: [u64; 3]) -> String {
    let [a, b, c] = version;
    format!("https://github.com/jimman0I/prune/releases/tag/v{a}.{b}.{c}")
}

/// One line of a release's notes, as plain words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    Heading(String),
    Item(String),
    Text(String),
}

const MOST_NOTES: usize = 40;
const MOST_CHARS: usize = 600;

/// The notes of a release, read from its markdown: headings, bullets and
/// paragraphs. Comments, pictures, tables and code are left out, and a link
/// keeps its words only, so nothing here can be followed or run.
pub fn parse_notes(body: &str) -> Vec<Note> {
    let (mut fenced, mut comment) = (false, false);
    let mut out = Vec::new();
    for line in body.lines().map(str::trim) {
        if comment || line.starts_with("<!--") {
            comment = !line.contains("-->");
            continue;
        }
        if line.starts_with("```") {
            fenced = !fenced;
            continue;
        }
        let rule = line.chars().all(|c| "-*_".contains(c));
        if fenced || rule || line.starts_with("![") || line.starts_with('|') || line.starts_with('<') {
            continue;
        }
        let (words, kind): (&str, fn(String) -> Note) = if line.starts_with('#') {
            (line.trim_start_matches('#'), Note::Heading)
        } else if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
            (rest, Note::Item)
        } else {
            (line, Note::Text)
        };
        let words = plain(words);
        if !words.is_empty() {
            out.push(kind(words));
        }
        if out.len() == MOST_NOTES {
            break;
        }
    }
    out
}

/// `[words](address)` becomes its words; bold and code marks go.
fn plain(line: &str) -> String {
    let (mut out, mut rest) = (String::new(), line);
    while let Some(open) = rest.find('[') {
        let Some(middle) = rest[open..].find("](").map(|at| open + at) else { break };
        let Some(end) = rest[middle..].find(')').map(|at| middle + at) else { break };
        out.push_str(&rest[..open]);
        out.push_str(&rest[open + 1..middle]);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    shorten(&emphasis_off(&out.replace("**", "").replace('`', "")))
}

/// `*word*` and `_word_` become the word. A star or underscore that is not one
/// of a pair around words (`*.tmp`, `my_folder`) stays.
fn emphasis_off(line: &str) -> String {
    let chars: Vec<char> = line.chars().collect();
    let word = |i: Option<usize>| i.and_then(|i| chars.get(i)).is_some_and(|c| c.is_alphanumeric());
    let gap = |i: Option<usize>| i.and_then(|i| chars.get(i)).is_none_or(|c| c.is_whitespace());
    let mut gone = vec![false; chars.len()];
    let mut open: Option<usize> = None;
    for (i, c) in chars.iter().enumerate().filter(|(_, c)| matches!(c, '*' | '_')) {
        let (before, after) = (i.checked_sub(1), Some(i + 1));
        match open {
            Some(from) if chars[from] == *c && !gap(before) && !word(after) => {
                (gone[from], gone[i], open) = (true, true, None);
            }
            _ if !word(before) && !gap(after) => open = Some(i),
            _ => {}
        }
    }
    chars.iter().zip(gone).filter(|(_, gone)| !gone).map(|(c, _)| c).collect()
}

/// At most `MOST_CHARS`, ending at a whole word and an ellipsis when cut.
fn shorten(line: &str) -> String {
    let line = line.trim();
    let Some((end, _)) = line.char_indices().nth(MOST_CHARS) else { return line.to_owned() };
    let room = line[..end].char_indices().last().map_or(0, |(at, _)| at);
    let cut = line[..end].rfind(char::is_whitespace).filter(|at| *at > 0).unwrap_or(room);
    format!("{}\u{2026}", line[..cut].trim_end())
}

/// What the check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub latest: [u64; 3],
    pub newer: bool,
    /// What the release says is new. Empty when it says nothing.
    pub notes: Vec<Note>,
}

impl Found {
    pub fn version(&self) -> String {
        self.latest.map(|n| n.to_string()).join(".")
    }
}

/// The version of a published release; a draft or a pre-release is not one.
pub fn parse_release(body: &Value) -> Option<[u64; 3]> {
    let unfinished = |key: &str| body[key] == Value::Bool(true);
    if unfinished("draft") || unfinished("prerelease") {
        return None;
    }
    parse_version(body["tag_name"].as_str()?)
}

/// Reads GitHub's answer, or says why it cannot be used, in 3.x's words.
pub fn judge(answer: Result<crate::http::Answer, String>, current: &str) -> Result<Found, String> {
    let answer = answer.map_err(|why| format!("Couldn't reach GitHub: {why}"))?;
    if !(200..300).contains(&answer.status) {
        return Err(format!("GitHub answered {}.", answer.status));
    }
    let body: Value = serde_json::from_slice(&answer.body).unwrap_or_default();
    let latest = parse_release(&body).ok_or("GitHub's answer was not a release Prune could read.")?;
    let notes = parse_notes(body["body"].as_str().unwrap_or_default());
    // A copy whose own version cannot be read is never told to update.
    Ok(Found { latest, newer: parse_version(current).is_some_and(|mine| latest > mine), notes })
}

/// Asks GitHub now. The caller keeps the answer for a day ([`DAY_MS`]).
pub fn check(current: &str) -> Result<Found, String> {
    let agent = format!("Prune/{current}");
    judge(crate::http::get(RELEASES_API, &agent, "application/vnd.github+json", TIMEOUT, MOST), current)
}

/// Opens the release's page in the browser the person uses.
pub fn open_page(found: &Found) -> Result<(), String> {
    let explorer = crate::system::windows_directory().ok_or("Windows' folder was not found.")?.join("explorer.exe");
    crate::system::open(&explorer.to_string_lossy(), &release_page(found.latest), None)
}
