//! Programs installed for the other people who use this PC (3.x
//! `services/otherAccounts.js`).
//!
//! A per-user install writes its Add/Remove entry into that user's own
//! registry hive (HKCU while they are signed in), so every uninstaller, Prune
//! included, lists only the programs of the person running it.
//!
//! Reading them takes administrator rights: an account that is signed out has
//! its hive only as the `NTUSER.DAT` file in its profile, and one that is
//! signed in keeps its hive readable only by itself and administrators. So the
//! scan has an elevated half, run when the person asks for it, never in the
//! background (`uninstall::elevate`, `CopyAccounts`).
//!
//! A signed-out account's file is never opened in place. It is COPIED, with its
//! `.LOG1`/`.LOG2` journals, by the elevated half into a folder this process
//! made; the copy is then opened with `RegLoadAppKey`: a hive loaded into this
//! one process only, never under `HKEY_USERS`, and unloaded by Windows when its
//! handle closes. The person's own file is only ever read, and nothing can be
//! left mounted to stop their profile loading at the next sign-in. (3.x read
//! the copy with a hive parser of its own; Windows will do it.)
//!
//! Listing only, plus Forced uninstall: running another account's own
//! uninstaller from this account would act on THIS account's registry and
//! folders, not theirs.
use serde_json::{Map, Value};

use super::accounts::Profile;
use super::model::{Program, Source, parse_registry_date};

/// One account's outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountResult {
    pub sid: String,
    pub name: String,
    pub count: usize,
    pub error: Option<String>,
}

/// What a scan found.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Scan {
    pub accounts: Vec<AccountResult>,
    pub programs: Vec<Program>,
}

/// The fields an Add/Remove entry is read for.
pub const FIELDS: [&str; 12] = [
    "DisplayName",
    "Publisher",
    "DisplayVersion",
    "UninstallString",
    "QuietUninstallString",
    "InstallLocation",
    "DisplayIcon",
    "EstimatedSize",
    "InstallDate",
    "SystemComponent",
    "ParentKeyName",
    "ReleaseType",
];

pub const UNINSTALL: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall";

/// `S-1-5-21-a-b-c-d`: a real account, nothing else.
pub fn is_account_sid(sid: &str) -> bool {
    let Some(rest) = sid.strip_prefix("S-1-5-21-") else { return false };
    let parts: Vec<&str> = rest.split('-').collect();
    parts.len() == 4 && parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

/// Every Add/Remove entry under an open `Uninstall` key, as 3.x's script
/// returned it: `{ keyName, <field>: "<text>" ... }`.
#[cfg(windows)]
pub fn read_entries(root: &crate::winreg::Key) -> Vec<Value> {
    let mut found = Vec::new();
    for name in root.subkey_names() {
        let Some(key) = root.open_sub(&name) else { continue };
        let mut entry = Map::new();
        entry.insert("keyName".into(), name.clone().into());
        for field in FIELDS {
            if let Some(v) = key.value(field) {
                entry.insert(field.into(), v.ps_text().into());
            }
        }
        found.push(Value::Object(entry));
    }
    found
}

/// A copied hive's entries.
#[cfg(windows)]
pub fn read_app_hive(copy: &str) -> Result<Vec<Value>, String> {
    use crate::winreg::Key;
    let hive = Key::load_app_hive(copy).ok_or("The registry file could not be opened.")?;
    Ok(hive.open_sub(UNINSTALL).map(|k| read_entries(&k)).unwrap_or_default())
}

#[cfg(not(windows))]
pub fn read_app_hive(_: &str) -> Result<Vec<Value>, String> {
    Err("Windows only".into())
}

/// Registry entries to program rows, filtered the way the main list is: no
/// name, a system component or an update of something else is not a program.
pub fn account_rows(entries: &[Value], profile: &Profile) -> Vec<Program> {
    let text = |e: &Value, k: &str| e.get(k).and_then(Value::as_str).unwrap_or("").to_owned();
    let mut rows = Vec::new();
    for e in entries {
        let name = text(e, "DisplayName");
        let release = text(e, "ReleaseType").to_lowercase();
        if name.is_empty()
            || text(e, "SystemComponent") == "1"
            || !text(e, "ParentKeyName").is_empty()
            || release.contains("update")
            || release.contains("hotfix")
        {
            continue;
        }
        let kb: f64 = text(e, "EstimatedSize").parse().unwrap_or(0.0);
        let install_location = text(e, "InstallLocation");
        rows.push(Program {
            id: format!("user:{}:{}", profile.sid, text(e, "keyName")),
            name,
            publisher: text(e, "Publisher"),
            version: text(e, "DisplayVersion"),
            install_location: (!install_location.is_empty()).then_some(install_location),
            size_bytes: (kb.is_finite() && kb > 0.0).then_some((kb * 1024.0) as u64),
            install_date: parse_registry_date(&text(e, "InstallDate")),
            owner: Some(profile.name.clone()),
            source: Source::OtherUser,
            ..Program::default()
        });
    }
    rows.sort_by_key(|r| r.name.to_lowercase());
    rows
}

/// Why a scan did not happen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refused {
    /// The administrator prompt was declined.
    Cancelled,
    Failed(String),
}

type Ask<'a> = &'a dyn Fn(&[String], &str) -> Result<Value, Refused>;

/// Scans every other account. `ask` does the elevated half: it is given the
/// SIDs and the folder to copy into, and answers what 3.x's script printed,
/// `{ accounts: [{ sid, programs? | copy?, logs?, error? }] }`.
pub fn scan_with(
    profiles: &[Profile],
    ask: Ask,
    read_hive: &dyn Fn(&str) -> Result<Vec<Value>, String>,
) -> Result<Scan, Refused> {
    if profiles.is_empty() {
        return Ok(Scan::default());
    }
    // Made here, by this account, so it can read and delete what the elevated
    // copy puts in it.
    // Numbered as well as timed: two scans started in the same millisecond must not
    // share a folder, or the first to finish deletes the other's copies.
    static SCANS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let copy_dir = std::env::temp_dir().join(format!(
        "prune-accounts-{}-{}-{}",
        std::process::id(),
        crate::monitor::session::now_ms(),
        SCANS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&copy_dir).map_err(|e| Refused::Failed(e.to_string()))?;
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(copy_dir.clone());

    let sids: Vec<String> = profiles.iter().map(|p| p.sid.clone()).collect();
    let answer = ask(&sids, &copy_dir.display().to_string())?;
    let mut scan = Scan::default();
    for account in answer.get("accounts").and_then(Value::as_array).into_iter().flatten() {
        let Some(profile) =
            account.get("sid").and_then(Value::as_str).and_then(|s| profiles.iter().find(|p| p.sid == s))
        else {
            continue;
        };
        let mut error = account.get("error").and_then(Value::as_str).map(str::to_owned);
        let mut entries: Vec<Value> = account.get("programs").and_then(Value::as_array).cloned().unwrap_or_default();
        if error.is_none()
            && let Some(copy) = account.get("copy").and_then(Value::as_str)
        {
            // Only ever a file inside the folder this scan made.
            let inside = std::path::Path::new(copy).starts_with(&copy_dir);
            let read = if inside { read_hive(copy) } else { Err("The copy is not where it should be.".into()) };
            match read {
                Ok(read) => entries = read,
                Err(e) => error = Some(e),
            }
        }
        let rows = account_rows(&entries, profile);
        scan.accounts.push(AccountResult {
            sid: profile.sid.clone(),
            name: profile.name.clone(),
            count: rows.len(),
            error,
        });
        scan.programs.extend(rows);
    }
    Ok(scan)
}

/// The real scan: the elevated copy through one UAC prompt, the real hive read.
pub fn scan_other_accounts(profiles: &[Profile]) -> Result<Scan, Refused> {
    use crate::uninstall::elevate::{ElevatedRequest, Elevation, run};
    scan_with(
        profiles,
        &|sids, copy_dir| {
            run(&ElevatedRequest::CopyAccounts { sids: sids.to_vec(), copy_dir: copy_dir.to_owned() }).map_err(|e| {
                match e {
                    Elevation::Cancelled => Refused::Cancelled,
                    Elevation::Failed(m) => Refused::Failed(m),
                }
            })
        },
        &read_app_hive,
    )
}
