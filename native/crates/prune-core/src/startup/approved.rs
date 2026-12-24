//! Where Windows keeps its on/off decision (`startupApproved.js`,
//! `startupToggle.js`): `StartupApproved`, beside the entry, which itself stays
//! where it is. Task Manager and Settings read and write the same values.
use super::model::{Item, Source};

pub const ROOT: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";
pub const KINDS: [&str; 3] = ["Run", "Run32", "StartupFolder"];

/// The first byte decides: even is on, odd is off. No value at all is on.
pub fn is_enabled(value: Option<&[u8]>) -> bool {
    value.and_then(<[u8]>::first).is_none_or(|b| b & 1 == 0)
}

fn ends_with(key: Option<&String>, tail: &str) -> bool {
    key.is_some_and(|k| k.to_lowercase().ends_with(tail))
}

fn is_policy(item: &Item) -> bool {
    ends_with(item.registry_key.as_ref(), r"\policies\explorer\run")
}

/// The subkey an entry's decision is filed under, or none where Windows keeps
/// no such record.
pub fn kind_for(item: &Item) -> Option<&'static str> {
    if item.source == Source::Folder {
        return Some("StartupFolder");
    }
    if item.location.starts_with("RunOnce") || ends_with(item.registry_key.as_ref(), r"\runonce") || is_policy(item) {
        return None;
    }
    let wow = item.registry_key.as_ref().is_some_and(|k| k.to_lowercase().contains("wow6432node"));
    Some(if wow { "Run32" } else { "Run" })
}

/// Why an entry cannot be switched here.
pub fn refusal(item: &Item) -> Option<&'static str> {
    match item.source {
        Source::Task | Source::Service => {
            item.key.is_none().then_some("Windows identifies this entry by a name the list did not receive.")
        }
        Source::Appx => Some(
            "This is a Store app\u{2019}s own startup task. It is switched from the app\u{2019}s settings or from Windows\u{2019} Startup Apps page.",
        ),
        _ if is_policy(item) => Some(
            r"This entry is set by policy (Policies\Explorer\Run). Windows does not keep an on/off record for it, so it cannot be switched here — it is removed in the Registry Editor or by the policy that wrote it.",
        ),
        _ if kind_for(item).is_none() => Some(
            "Windows keeps no on/off record for RunOnce entries — they delete themselves after they run, so there is nothing to switch off.",
        ),
        _ => None,
    }
}

/// The twelve bytes Windows itself writes: the state with its other bits kept,
/// then, for off, when it was switched off (a FILETIME).
pub fn bytes(enabled: bool, previous: Option<&[u8]>, now_ms: u64) -> [u8; 12] {
    let base = previous.and_then(|p| p.first()).copied().unwrap_or(2);
    let mut out = [0u8; 12];
    out[0] = if enabled { base & !1 } else { base | 1 };
    if !enabled {
        out[4..].copy_from_slice(&((now_ms + 11_644_473_600_000) * 10_000).to_le_bytes());
    }
    out
}
