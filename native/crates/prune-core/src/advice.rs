//! What "Recommended" picks: plain functions of what Prune already read, and
//! Windows' own record of what was opened. Unknown is never a reason to tick.
use std::cmp::Reverse;

use crate::disk::duplicates::{Copy, Group};
use crate::programs::model::{Program, Source};
use crate::winreg::{Key, Root, Value};

/// Not opened for this long is worth naming.
pub const UNUSED_AFTER_DAYS: u64 = 180;
const DAY_MS: u64 = 86_400_000;

/// `folder` as a prefix of the paths inside it.
fn prefix(folder: &str) -> String {
    format!("{}\\", folder.trim_end_matches('\\').to_lowercase())
}

/// The copies in `downloads` that can go, always leaving one of each group.
/// Where every copy is in there, the one with the plainest path stays.
pub fn downloads_copies(groups: &[Group], downloads: &str) -> Vec<String> {
    if downloads.is_empty() {
        return Vec::new();
    }
    let root = prefix(downloads);
    let mut out = Vec::new();
    for group in groups {
        let mut here: Vec<&Copy> = group.files.iter().filter(|f| f.path.to_lowercase().starts_with(&root)).collect();
        if here.len() == group.files.len() {
            here.sort_by_key(|f| Reverse((f.path.len(), &f.path)));
            here.pop();
        }
        out.extend(here.into_iter().map(|f| f.path.clone()));
    }
    out
}

/// Where Windows writes what was opened: programs, and shortcuts to them.
const RECORDS: [&str; 2] = [
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\UserAssist\{CEBFF5CD-ACE2-4F4F-9178-9926F41749EA}\Count",
    r"Software\Microsoft\Windows\CurrentVersion\Explorer\UserAssist\{F4E57C4B-2036-45F0-A9AB-443BCFE33D9F}\Count",
];
/// Known folders Windows writes as their ids.
const FOLDERS: [(&str, &str); 2] =
    [("{6D809377-6AF0-444B-8957-A3773F02200E}", ""), ("{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}", " (x86)")];
/// From 1601 to 1970, in milliseconds.
const EPOCH_MS: u64 = 11_644_473_600_000;

fn rot13(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'a'..='z' => char::from((c as u8 - b'a' + 13) % 26 + b'a'),
            'A'..='Z' => char::from((c as u8 - b'A' + 13) % 26 + b'A'),
            _ => c,
        })
        .collect()
}

/// One record: the program's path in lower case, and when it was last opened.
pub fn opened_from(name: &str, data: &[u8], program_files: &str) -> Option<(String, u64)> {
    let filetime = u64::from_le_bytes(data.get(60..68)?.try_into().ok()?);
    let ms = (filetime / 10_000).checked_sub(EPOCH_MS).filter(|ms| *ms > 0)?;
    let mut path = rot13(name);
    for (id, suffix) in FOLDERS {
        if let Some(rest) = path.strip_prefix(id) {
            path = format!("{program_files}{suffix}{rest}");
        }
    }
    path.contains('\\').then(|| (path.to_lowercase(), ms))
}

/// What Windows recorded for this person. Empty where it keeps no record.
pub fn opened() -> Vec<(String, u64)> {
    let program_files = std::env::var("ProgramW6432")
        .or_else(|_| std::env::var("ProgramFiles"))
        .unwrap_or_else(|_| r"C:\Program Files".into());
    let mut out = Vec::new();
    for path in RECORDS {
        let Some(key) = Key::open(Root::CurrentUser, path) else { continue };
        for name in key.value_names() {
            if let Some(Value::Binary(data)) = key.value(&name) {
                out.extend(opened_from(&name, &data, &program_files));
            }
        }
    }
    out
}

/// A folder deep enough to be one program's own.
fn own_folder(program: &Program) -> Option<String> {
    let folder = program.install_location.as_deref()?.trim_end_matches('\\');
    (folder.split('\\').count() >= 3).then(|| prefix(folder))
}

/// Programs Windows last saw opened long ago, oldest first. One with no record,
/// or with something of it in `busy` (running, or starting at sign-in), is left
/// alone.
pub fn unopened(programs: &[Program], opened: &[(String, u64)], busy: &[String], now_ms: u64) -> Vec<(String, u64)> {
    let limit = now_ms.saturating_sub(UNUSED_AFTER_DAYS * DAY_MS);
    let busy: Vec<String> = busy.iter().map(|b| b.to_lowercase()).collect();
    let mut out = Vec::new();
    for program in programs.iter().filter(|p| p.source == Source::Registry && !p.is_orphaned()) {
        let Some(folder) = own_folder(program) else { continue };
        if busy.iter().any(|b| b.starts_with(&folder)) {
            continue;
        }
        let last = opened.iter().filter(|(path, _)| path.starts_with(&folder)).map(|(_, ms)| *ms).max();
        if let Some(ms) = last.filter(|ms| *ms < limit) {
            out.push((program.id.clone(), ms));
        }
    }
    out.sort_by_key(|(_, ms)| *ms);
    out
}
