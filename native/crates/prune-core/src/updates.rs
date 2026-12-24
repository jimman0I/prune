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

/// What the check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Found {
    pub latest: [u64; 3],
    pub newer: bool,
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
    let latest = serde_json::from_slice(&answer.body).ok().and_then(|v| parse_release(&v));
    let latest = latest.ok_or("GitHub's answer was not a release Prune could read.")?;
    // A copy whose own version cannot be read is never told to update.
    Ok(Found { latest, newer: parse_version(current).is_some_and(|mine| latest > mine) })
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
