//! Removing what is not a registry uninstaller (3.x `removeStoreApp.js`,
//! `chocolateyApps.js`'s `uninstallChocolateyPackage`, and
//! `windowsComponents.js`'s removals).
//!
//! Every one re-reads what is installed right now and refuses what is not
//! there: never taken on the caller's word. The answer is 3.x's removal
//! contract: `{ ok: true, restartNeeded? }`, `{ ok: false, cancelled }` when
//! the UAC prompt was declined, `{ ok: false, needsConsent, reason }` when no
//! restore point could be made and nothing changed, `{ ok: false, error }`.
use serde::Serialize;
use serde_json::Value;

use super::elevate::{ElevatedRequest, Elevation};
use super::restore_point::Guard;
use crate::programs::windows_items::{is_feature_name, is_protected_feature, kb_digits};

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceOutcome {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub cancelled: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub needs_consent: bool,
    /// Why consent is needed: why no restore point could be made.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub restart_needed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub restore_point: Option<Guard>,
}

impl SourceOutcome {
    fn done(restart_needed: bool) -> Self {
        SourceOutcome { ok: true, restart_needed, ..Self::default() }
    }
    fn failed(error: impl Into<String>) -> Self {
        SourceOutcome { error: Some(error.into()), ..Self::default() }
    }
}

/// Runs a request with administrator rights; the app's is `elevate::run`.
pub type Elevate<'a> = &'a dyn Fn(&ElevatedRequest) -> Result<Value, Elevation>;

fn elevated(run: Elevate<'_>, request: &ElevatedRequest) -> Result<Value, SourceOutcome> {
    run(request).map_err(|e| match e {
        Elevation::Cancelled => SourceOutcome { cancelled: true, ..SourceOutcome::default() },
        Elevation::Failed(m) => SourceOutcome::failed(m),
    })
}

/// A feature or update script's answer: changed, an error, or neither
/// (no restore point, and nothing done).
fn interpret(data: &Value, success: impl Fn(&Value) -> SourceOutcome) -> SourceOutcome {
    let restore_point: Option<Guard> = data.get("restorePoint").and_then(|v| serde_json::from_value(v.clone()).ok());
    let changed = data["changed"].as_bool().unwrap_or(false);
    let error = data["error"].as_str().map(str::to_owned);
    if !changed && error.is_none() {
        let reason = restore_point.as_ref().map(|r| r.reason.clone()).filter(|r| !r.is_empty());
        return SourceOutcome {
            needs_consent: true,
            reason: Some(reason.unwrap_or_else(|| "No restore point could be made.".into())),
            restore_point,
            ..SourceOutcome::default()
        };
    }
    if let Some(error) = error {
        return SourceOutcome { error: Some(error), restore_point, ..SourceOutcome::default() };
    }
    SourceOutcome { restore_point, ..success(data) }
}

// ------------------------------------------------------------ features

/// `dism.exe` turning one feature off, quietly and without restarting.
pub fn dism_args(name: &str) -> Vec<String> {
    ["/Online", "/Disable-Feature", &format!("/FeatureName:{name}"), "/NoRestart", "/Quiet"].map(str::to_owned).to_vec()
}

/// Why this feature cannot be turned off, or `None`.
pub fn feature_refusal(name: &str) -> Option<&'static str> {
    if !is_feature_name(name) {
        return Some("That is not a Windows feature name.");
    }
    if is_protected_feature(name) {
        return Some("Prune does not turn that feature off: too much of Windows depends on it.");
    }
    None
}

pub fn disable_feature_with(
    name: &str,
    allow_without_restore_point: bool,
    enabled: &[String],
    run: Elevate<'_>,
) -> SourceOutcome {
    if let Some(why) = feature_refusal(name) {
        return SourceOutcome::failed(why);
    }
    if !enabled.iter().any(|f| f.eq_ignore_ascii_case(name)) {
        return SourceOutcome::failed("That feature is already off.");
    }
    let request = ElevatedRequest::DisableFeature { name: name.to_owned(), allow_without_restore_point };
    match elevated(run, &request) {
        Ok(data) => interpret(&data, |d| SourceOutcome::done(d["restartNeeded"].as_bool().unwrap_or(false))),
        Err(out) => out,
    }
}

pub fn disable_feature(name: &str, allow_without_restore_point: bool) -> SourceOutcome {
    let enabled: Vec<String> =
        crate::programs::windows_items::read_enabled_features().into_iter().map(|(n, _)| n).collect();
    disable_feature_with(name, allow_without_restore_point, &enabled, &super::elevate::run)
}

// ------------------------------------------------------------- updates

/// `wusa.exe` removing one update. It shows Windows' own confirmation and
/// progress: `/quiet` is ignored for an uninstall on Windows 10 and 11, so it
/// is not pretended here.
pub fn wusa_args(kb: &str) -> Vec<String> {
    vec!["/uninstall".into(), format!("/kb:{kb}"), "/norestart".into()]
}

const WUSA_NOT_INSTALLED: i64 = 0x0024_0007;
const WUSA_NOT_APPLICABLE: i64 = 0x8024_0017u32 as i32 as i64;
const WUSA_CANCELLED: [i64; 2] = [1223, 0x8007_04C7u32 as i32 as i64];

/// wusa's answers. 3010 and 1641 are success with a restart to finish.
pub fn wusa_outcome(code: i64) -> SourceOutcome {
    match code {
        0 => SourceOutcome::done(false),
        3010 | 1641 => SourceOutcome::done(true),
        c if WUSA_CANCELLED.contains(&c) => SourceOutcome { cancelled: true, ..SourceOutcome::default() },
        WUSA_NOT_INSTALLED | WUSA_NOT_APPLICABLE => SourceOutcome::failed(
            "Windows says this update cannot be removed. Some updates, like servicing stack updates, are permanent.",
        ),
        c => SourceOutcome::failed(format!("Windows could not remove the update (code {c}).")),
    }
}

pub fn uninstall_update_with(
    kb_id: &str,
    allow_without_restore_point: bool,
    installed: &[String],
    run: Elevate<'_>,
) -> SourceOutcome {
    let Some(digits) = kb_digits(kb_id) else { return SourceOutcome::failed("That is not an update number.") };
    if !installed.iter().any(|id| id.eq_ignore_ascii_case(&format!("KB{digits}"))) {
        return SourceOutcome::failed("That update is no longer installed.");
    }
    let request = ElevatedRequest::UninstallUpdate { kb: digits, allow_without_restore_point };
    match elevated(run, &request) {
        Ok(data) => interpret(&data, |d| wusa_outcome(d["exitCode"].as_i64().unwrap_or(i64::MIN))),
        Err(out) => out,
    }
}

pub fn uninstall_update(kb_id: &str, allow_without_restore_point: bool) -> SourceOutcome {
    let installed: Vec<String> =
        crate::programs::windows_items::read_installed_updates().into_iter().map(|(id, _, _)| id).collect();
    uninstall_update_with(kb_id, allow_without_restore_point, &installed, &super::elevate::run)
}

// ---------------------------------------------------------- Chocolatey

/// 3.x's `SAFE_ID`: a letter or digit, then letters, digits, `.`, `_`, `-`.
pub fn is_chocolatey_id(id: &str) -> bool {
    is_feature_name(id)
}

/// `choco.exe uninstall <id> -y --no-progress`.
pub fn choco_args(id: &str) -> Vec<String> {
    ["uninstall", id, "-y", "--no-progress"].map(str::to_owned).to_vec()
}

pub fn uninstall_chocolatey_with(id: &str, installed: &[String], run: Elevate<'_>) -> SourceOutcome {
    if !is_chocolatey_id(id) {
        return SourceOutcome::failed("That is not a Chocolatey package name.");
    }
    if !installed.iter().any(|p| p.eq_ignore_ascii_case(id)) {
        return SourceOutcome::failed("That package is no longer installed.");
    }
    let data = match elevated(run, &ElevatedRequest::ChocolateyUninstall { id: id.to_owned() }) {
        Ok(d) => d,
        Err(out) => return out,
    };
    // Chocolatey's success codes: 0, and the MSI "restart needed" ones.
    match data["exitCode"].as_i64() {
        Some(0) => SourceOutcome::done(false),
        Some(1641 | 3010) => SourceOutcome::done(true),
        Some(code) => SourceOutcome::failed(format!("Chocolatey could not remove it (exit code {code}).")),
        None => SourceOutcome::failed("Chocolatey could not remove it (exit code unknown)."),
    }
}

pub fn uninstall_chocolatey(id: &str) -> SourceOutcome {
    let root = crate::programs::chocolatey::chocolatey_root();
    let installed: Vec<String> =
        crate::programs::chocolatey::read_packages(&root).into_iter().map(|p| p.meta.id).collect();
    uninstall_chocolatey_with(id, &installed, &super::elevate::run)
}

// ------------------------------------------------------------- the Store

/// A package as Windows reports it right now.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StoreTarget {
    pub full_name: String,
    pub non_removable: bool,
}

/// Letters, digits, `.`, `-`, `+`, `_`, at most 512 characters: every
/// package full name, and nothing that means anything to a shell.
pub fn is_valid_package_full_name(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 512
        && value.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '+' | '_'))
}

/// Why this package may not be removed, or `None`.
pub fn store_removal_refusal(app: &StoreTarget) -> Option<&'static str> {
    if app.full_name.is_empty() {
        return Some("There is no package to remove.");
    }
    if !is_valid_package_full_name(&app.full_name) {
        return Some("That package name is not one Windows could have produced.");
    }
    // Windows' own flag, not a list Prune keeps (the Security interface,
    // the app installer).
    if app.non_removable {
        return Some("Windows marks this app as part of the system and does not allow it to be removed.");
    }
    None
}

/// For the current user only, as "uninstall this app" means to the person
/// looking at their own list: never every account on the machine.
pub fn remove_store_app_with(
    full_name: &str,
    find: &dyn Fn(&str) -> Option<StoreTarget>,
    remove: &dyn Fn(&str) -> Result<(), String>,
) -> SourceOutcome {
    if !is_valid_package_full_name(full_name) {
        return SourceOutcome::failed("That package name is not one Windows could have produced.");
    }
    // The list on screen is a snapshot; the app can be gone already.
    let Some(app) = find(full_name) else { return SourceOutcome::failed("That app is no longer installed.") };
    if let Some(why) = store_removal_refusal(&app) {
        return SourceOutcome::failed(why);
    }
    match remove(&app.full_name) {
        Ok(()) => SourceOutcome::done(false),
        Err(e) if e.trim().is_empty() => SourceOutcome::failed("Windows did not remove the app, and did not say why."),
        Err(e) => SourceOutcome::failed(e),
    }
}

#[cfg(windows)]
fn find_package(full_name: &str) -> Option<StoreTarget> {
    use windows::Management::Deployment::PackageManager;
    use windows::core::HSTRING;
    let manager = PackageManager::new().ok()?;
    let package =
        manager.FindPackageByUserSecurityIdPackageFullName(&HSTRING::new(), &HSTRING::from(full_name)).ok()?;
    let reported = package.Id().ok()?.FullName().ok()?.to_string();
    // An unknown flag reads as "not removable".
    let non_removable = crate::programs::store::read_non_removable().get(&reported).copied().unwrap_or(true);
    Some(StoreTarget { full_name: reported, non_removable })
}

#[cfg(windows)]
fn remove_package(full_name: &str) -> Result<(), String> {
    use windows::Management::Deployment::PackageManager;
    use windows::core::HSTRING;
    let manager = PackageManager::new().map_err(|e| e.message())?;
    let operation = manager.RemovePackageAsync(&HSTRING::from(full_name)).map_err(|e| e.message())?;
    match operation.join() {
        Ok(result) => match result.ExtendedErrorCode() {
            Ok(code) if code.is_err() => {
                Err(result.ErrorText().map(|t| t.to_string()).unwrap_or_else(|_| code.message()))
            }
            _ => Ok(()),
        },
        Err(e) => Err(operation
            .GetResults()
            .ok()
            .and_then(|r| r.ErrorText().ok())
            .map(|t| t.to_string())
            .unwrap_or_else(|| e.message())),
    }
}

#[cfg(not(windows))]
fn find_package(_: &str) -> Option<StoreTarget> {
    None
}

#[cfg(not(windows))]
fn remove_package(_: &str) -> Result<(), String> {
    Err("Windows only".into())
}

pub fn remove_store_app(full_name: &str) -> SourceOutcome {
    remove_store_app_with(full_name, &find_package, &remove_package)
}
