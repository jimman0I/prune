//! Report a bug (3.x `bugReport.js`): opens a pre-filled issue on Prune's own
//! GitHub page, in the person's browser. Prune sends nothing: the person reads
//! the page and posts it, or does not.
use crate::winreg::{Key, Root};

pub const ISSUE_BASE: &str = "https://github.com/jimman0I/prune/issues/new?";
pub const MAX_TITLE: usize = 120;
pub const MAX_DESCRIPTION: usize = 4000;
/// GitHub refuses a longer address.
pub const MAX_URL: usize = 7000;

/// All that goes with the person's own words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    pub version: String,
    pub windows: String,
    pub arch: String,
}

/// The name people know a build by.
pub fn windows_name(build: Option<u32>) -> String {
    match build {
        Some(build) if build >= 22000 => format!("Windows 11 (build {build})"),
        Some(build) => format!("Windows 10 (build {build})"),
        None => "Windows".into(),
    }
}

/// `x64` and `arm64`, as 3.x's reports say it.
pub fn arch_name(arch: &str) -> &str {
    match arch {
        "x86_64" => "x64",
        "aarch64" => "arm64",
        other => other,
    }
}

/// This PC's Windows build.
pub fn windows_build() -> Option<u32> {
    let key = Key::open(Root::LocalMachine, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")?;
    key.string("CurrentBuildNumber")?.trim().parse().ok()
}

pub fn info(version: &str) -> Info {
    Info {
        version: version.to_owned(),
        windows: windows_name(windows_build()),
        arch: arch_name(std::env::consts::ARCH).to_owned(),
    }
}

/// The first `most` characters.
fn cut(text: &str, most: usize) -> &str {
    text.char_indices().nth(most).map_or(text, |(at, _)| &text[..at])
}

/// `application/x-www-form-urlencoded`, as `URLSearchParams` writes it.
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for b in text.bytes() {
        match b {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'*' | b'-' | b'.' | b'_' => out.push(b as char),
            b' ' => out.push('+'),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

fn url_for(title: &str, description: &str, info: &Info, programs: Option<usize>) -> String {
    let programs = programs.map(|n| format!(" · Programs found: {n}")).unwrap_or_default();
    let Info { version, windows, arch } = info;
    let body = format!("{description}\n\n---\nPrune {version} · {windows} · {arch}{programs}");
    format!("{ISSUE_BASE}title={}&body={}", encode(title), encode(&body))
}

/// The page to open. A description too long for an address is cut, with an
/// ellipsis where it was; `None` when nothing was described.
pub fn issue_url(title: &str, description: &str, info: &Info, programs: Option<usize>) -> Option<String> {
    let title = cut(title.trim(), MAX_TITLE);
    let text = cut(description.trim(), MAX_DESCRIPTION);
    if text.is_empty() {
        return None;
    }
    let url = url_for(title, text, info, programs);
    if url.len() <= MAX_URL {
        return Some(url);
    }
    let shorter = |chars: usize| url_for(title, &format!("{}…", cut(text, chars)), info, programs);
    let (mut low, mut high) = (0, text.chars().count());
    while low < high {
        let mid = (low + high).div_ceil(2);
        if shorter(mid).len() <= MAX_URL { low = mid } else { high = mid - 1 }
    }
    Some(shorter(low))
}

/// Shows `url` in the browser. Only a page [`issue_url`] made is opened.
pub fn open(url: &str) -> Result<(), String> {
    if !url.starts_with(ISSUE_BASE) {
        return Err("Not a Prune issue page.".into());
    }
    let handler = crate::system::system_program("rundll32.exe").ok_or("rundll32.exe not found")?;
    crate::system::open(&handler.to_string_lossy(), &format!("url.dll,FileProtocolHandler {url}"), None)
}
