//! The other people's accounts on this PC (`services/otherAccounts.js`, the
//! part that needs no rights) and the install monitor's records
//! (`services/installTraces.js`, `frontend/src/lib/installTraces.js`).
//!
//! A per-user install writes into that user's own registry hive, so every
//! uninstaller lists only the programs of the person running it. Reading the
//! other accounts' programs needs administrator rights and is one button
//! (2c); knowing which accounts exist, which decides whether that button is
//! shown, is a plain registry read.

use std::path::Path;

use serde_json::Value;

use super::model::Program;

/// SYSTEM, LOCAL SERVICE and NETWORK SERVICE.
const SYSTEM_SIDS: [&str; 3] = ["S-1-5-18", "S-1-5-19", "S-1-5-20"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileRow {
    pub sid: String,
    pub path: String,
    pub loaded: bool,
    pub me: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Profile {
    pub sid: String,
    pub name: String,
    pub path: String,
    pub loaded: bool,
}

/// The other people's accounts: real user SIDs, not this one, not Windows'
/// service accounts, with a profile folder.
pub fn other_profiles(rows: &[ProfileRow]) -> Vec<Profile> {
    rows.iter()
        .filter(|r| {
            r.sid.starts_with("S-1-5-21-") && !SYSTEM_SIDS.contains(&r.sid.as_str()) && !r.me && !r.path.is_empty()
        })
        .map(|r| Profile {
            sid: r.sid.clone(),
            name: r.path.trim_end_matches(['\\', '/']).rsplit(['\\', '/']).next().unwrap_or("").to_owned(),
            path: r.path.clone(),
            loaded: r.loaded,
        })
        .collect()
}

/// The signed-in account, as Windows writes it (`S-1-5-21-...`).
#[cfg(windows)]
pub(crate) fn current_user_sid() -> Option<String> {
    use windows::Win32::Foundation::{CloseHandle, HANDLE, HLOCAL, LocalFree};
    use windows::Win32::Security::Authorization::ConvertSidToStringSidW;
    use windows::Win32::Security::{GetTokenInformation, TOKEN_QUERY, TOKEN_USER, TokenUser};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    use windows::core::PWSTR;

    // SAFETY: the token handle is closed and the string freed before returning;
    // the buffer is sized by the first GetTokenInformation call.
    unsafe {
        let mut token = HANDLE::default();
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).ok()?;
        let mut len = 0u32;
        let _ = GetTokenInformation(token, TokenUser, None, 0, &mut len);
        // u64 elements: TOKEN_USER holds a pointer, so its buffer must be
        // pointer-aligned to be read in place (a Vec<u8> need not be).
        let mut buf = vec![0u64; (len as usize).div_ceil(8)];
        let ok = GetTokenInformation(token, TokenUser, Some(buf.as_mut_ptr().cast()), len, &mut len).is_ok();
        let _ = CloseHandle(token);
        if !ok {
            return None;
        }
        let user = &*(buf.as_ptr().cast::<TOKEN_USER>());
        let mut text = PWSTR::null();
        ConvertSidToStringSidW(user.User.Sid, &mut text).ok()?;
        let sid = text.to_string().ok();
        let _ = LocalFree(Some(HLOCAL(text.0.cast())));
        sid
    }
}

/// Every account Windows has a profile for.
#[cfg(windows)]
pub fn read_profile_rows() -> Vec<ProfileRow> {
    use crate::winreg::{Key, Root, expand_env};
    let me = current_user_sid();
    let Some(list) = Key::open(Root::LocalMachine, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList") else {
        return Vec::new();
    };
    list.subkey_names()
        .into_iter()
        .filter_map(|sid| {
            let path = list.open_sub(&sid)?.string("ProfileImagePath").map(|p| expand_env(&p)).unwrap_or_default();
            Some(ProfileRow {
                loaded: Key::open(Root::Users, &sid).is_some(),
                me: me.as_deref() == Some(sid.as_str()),
                sid,
                path,
            })
        })
        .collect()
}

#[cfg(not(windows))]
pub fn read_profile_rows() -> Vec<ProfileRow> {
    Vec::new()
}

pub fn list_other_profiles() -> Vec<Profile> {
    other_profiles(&read_profile_rows())
}

/* ----------------------------------------------------------- install traces */

/// What the list needs from a trace file: which program it belongs to.
#[derive(Debug, Clone, PartialEq)]
pub struct TraceSummary {
    pub id: String,
    pub created_at: f64,
    pub program_name: Option<String>,
    pub registry_key: Option<String>,
}

fn is_trace_id(value: &str) -> bool {
    value.len() == 16 && value.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// 3.x's `canonical` in `frontend/src/lib/installTraces.js`, character for
/// character: lowercase, `hkey_local_machine`/`hkey_current_user` to the short
/// form, no colon after it, any run of slashes one backslash, no trailing one.
fn canonical_key(key: &str) -> String {
    let lower = key.to_lowercase();
    let mut text = lower.as_str().to_owned();
    for (long, short) in [("hkey_local_machine", "hklm"), ("hkey_current_user", "hkcu")] {
        if let Some(rest) = text.strip_prefix(long) {
            text = format!("{short}{rest}");
            break;
        }
    }
    for short in ["hklm", "hkcu"] {
        if let Some(rest) = text.strip_prefix(short).and_then(|r| r.strip_prefix(':')) {
            text = format!("{short}{rest}");
            break;
        }
    }
    let mut out = String::new();
    let mut last_sep = false;
    for c in text.chars() {
        let sep = c == '\\' || c == '/';
        if sep && last_sep {
            continue;
        }
        out.push(if sep { '\\' } else { c });
        last_sep = sep;
    }
    out.trim_end_matches('\\').to_owned()
}

fn text(value: &Value, key: &str) -> Option<String> {
    value.get(key).and_then(Value::as_str).map(str::to_owned)
}

/// One summary per `install-traces/<16 hex>.json`, without the file lists,
/// newest first (`listTraces`). The folder sits beside `settings.json` and the
/// quarantine, so an upgrade never touches it.
pub fn list_traces(root: &Path) -> Vec<TraceSummary> {
    let Ok(entries) = std::fs::read_dir(root) else { return Vec::new() };
    let mut found = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(stem) = name.strip_suffix(".json").filter(|s| is_trace_id(s)) else { continue };
        // A file that is not JSON, or is `null`, is no trace (3.x: getTrace -> null).
        let Some(trace) = std::fs::read(entry.path())
            .ok()
            .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
            .filter(|v| !v.is_null())
        else {
            continue;
        };
        let program = trace.get("program");
        found.push(TraceSummary {
            id: text(&trace, "id").unwrap_or_else(|| stem.to_owned()),
            created_at: trace.get("createdAt").and_then(Value::as_f64).unwrap_or(0.0),
            program_name: program.and_then(|p| text(p, "name")),
            registry_key: program.and_then(|p| text(p, "registryKey")),
        });
    }
    found.sort_by(|a, b| b.created_at.total_cmp(&a.created_at));
    found
}

/// The install monitor's record of a program: by its own Add/Remove key
/// first (exact), and by display name only when the program has no key to
/// compare, since two versions side by side can share a name.
pub fn trace_for_program<'a>(program: &Program, traces: &'a [TraceSummary]) -> Option<&'a TraceSummary> {
    if let Some(key) = program.registry_key.as_deref().filter(|k| !k.is_empty()) {
        let key = canonical_key(key);
        return traces.iter().find(|t| t.registry_key.as_deref().is_some_and(|k| canonical_key(k) == key));
    }
    let name = program.name.trim().to_lowercase();
    (!name.is_empty())
        .then(|| traces.iter().find(|t| t.program_name.as_deref().is_some_and(|n| n.trim().to_lowercase() == name)))
        .flatten()
}
