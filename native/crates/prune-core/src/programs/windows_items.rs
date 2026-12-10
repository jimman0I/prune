//! Windows' own optional features and installed updates, as rows
//! (`services/windowsComponents.js`, the listing half). Both change Windows
//! itself rather than a program installed on it, so the list marks them and
//! keeps them out of "All".
//!
//! `Get-CimInstance Win32_OptionalFeature` and `Get-HotFix` are WMI queries;
//! this asks WMI the same two questions in process (`IWbemServices::ExecQuery`
//! on `ROOT\CIMV2`) instead of starting PowerShell for each.

use super::collate::{Mode, compare};
use super::model::{Program, Source};

/// What one `IEnumWbemClassObject::Next` call said.
#[derive(Debug, PartialEq, Eq)]
enum Step {
    Row,
    End,
    Failed,
}

/// `hr` is `Next`'s HRESULT, `returned` how many objects it handed back.
/// S_OK gives the row; S_FALSE with none is the end; WBEM_S_TIMEDOUT
/// (0x40004, a success code) and every error mean the list is incomplete.
fn next_step(hr: i32, returned: u32) -> Step {
    const WBEM_S_TIMEDOUT: i32 = 0x0004_0004;
    match hr {
        0 | 1 if returned > 0 => Step::Row,
        1 if returned == 0 => Step::End,
        _ if hr == WBEM_S_TIMEDOUT || hr < 0 || returned == 0 => Step::Failed,
        _ => Step::Row,
    }
}

#[cfg(windows)]
const ENUMERATION_BUDGET: std::time::Duration = std::time::Duration::from_secs(60);
#[cfg(windows)]
use std::time::Instant;

/// Features whose removal breaks things far outside themselves (every .NET
/// program, or the antivirus): listed, never offered.
pub fn is_protected_feature(name: &str) -> bool {
    let lower = name.to_lowercase();
    lower.starts_with("netfx4") || lower.starts_with("windows-defender")
}

pub fn is_feature_name(name: &str) -> bool {
    name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-'))
}

/// `(name, caption)` pairs of the enabled features, as rows sorted by name.
pub fn feature_rows(features: &[(String, String)]) -> Vec<Program> {
    let mut rows: Vec<Program> = features
        .iter()
        .filter(|(name, _)| is_feature_name(name))
        .map(|(name, caption)| Program {
            id: format!("feature:{name}"),
            name: if caption.is_empty() { name.clone() } else { caption.clone() },
            publisher: "Microsoft".to_owned(),
            feature_protected: is_protected_feature(name),
            feature_name: Some(name.clone()),
            source: Source::Feature,
            ..Program::default()
        })
        .collect();
    rows.sort_by(|a, b| compare(&a.name, &b.name, Mode::Default));
    rows
}

/// `KB` in any case and 6 to 8 digits (3.x: `/^KB(\d{6,8})$/i`).
pub fn kb_digits(id: &str) -> Option<String> {
    let (prefix, rest) = id.split_at_checked(2)?;
    if !prefix.eq_ignore_ascii_case("kb") {
        return None;
    }
    ((6..=8).contains(&rest.len()) && rest.bytes().all(|b| b.is_ascii_digit())).then(|| rest.to_owned())
}

/// `(HotFixID, Description, InstalledOn as YYYY-MM-DD)` as rows, newest first.
pub fn update_rows(updates: &[(String, String, Option<String>)]) -> Vec<Program> {
    let mut rows: Vec<Program> = updates
        .iter()
        .filter_map(|(id, description, installed)| {
            let kb = kb_digits(id)?;
            let upper = format!("KB{kb}");
            Some(Program {
                id: format!("update:{upper}"),
                // A bare KB number says nothing; Windows' own word for it does
                // ("Security Update KB5127648").
                name: if description.is_empty() { upper } else { format!("{description} {upper}") },
                publisher: "Microsoft".to_owned(),
                install_date: installed.clone(),
                kb: Some(kb),
                source: Source::Update,
                ..Program::default()
            })
        })
        .collect();
    // 3.x: String(b.installDate || '').localeCompare(String(a.installDate || '')).
    // Dates are fixed-width digits and hyphens, so text order is date order,
    // and a missing date sorts as the empty string: last.
    rows.sort_by(|a, b| b.install_date.cmp(&a.install_date));
    rows
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// `Win32_QuickFixEngineering.InstalledOn` is text: `M/d/yyyy` on most
/// machines, or a hexadecimal FILETIME (`0x01dc...`) on others; both turn up.
/// A date that does not exist (2/31/2026) is no date.
///
/// Deliberate difference 10 from 3.x: `Get-HotFix`'s `InstalledOn` is a
/// ScriptProperty that runs `[DateTime]::Parse` on this raw text under the
/// process culture, so on day/month cultures (el-GR, en-150) 3.x showed
/// swapped or missing update dates. WMI's raw text is always `M/d/yyyy`, and
/// this parses it as that, so the dates are right on every machine.
pub fn parse_installed_on(text: &str) -> Option<String> {
    let text = text.trim();
    if let Some(hex) = text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        return super::dates::filetime_to_local_date(u64::from_str_radix(hex, 16).ok()?);
    }
    let date = text.split_whitespace().next()?;
    let mut parts = date.split('/');
    let (m, d, y) =
        (parts.next()?.parse::<u32>().ok()?, parts.next()?.parse::<u32>().ok()?, parts.next()?.parse::<u32>().ok()?);
    if parts.next().is_some() || !(1..=12).contains(&m) || !(1..=9999).contains(&y) || d < 1 || d > days_in_month(y, m)
    {
        return None;
    }
    Some(format!("{y:04}-{m:02}-{d:02}"))
}

#[cfg(windows)]
fn wmi_query(query: &str, properties: &[&str]) -> Option<Vec<Vec<String>>> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoSetProxyBlanket,
        CoUninitialize, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE,
    };
    use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
    use windows::Win32::System::Variant::{VARIANT, VT_BSTR, VariantClear};
    use windows::Win32::System::Wmi::{
        IWbemLocator, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY, WbemLocator,
    };
    use windows::core::{BSTR, HSTRING};

    fn read(query: &str, properties: &[&str]) -> Option<Vec<Vec<String>>> {
        // SAFETY: COM is initialized on this thread by the caller; every
        // interface and VARIANT below lives only inside this function (all
        // dropped before COM is uninitialized), and each VARIANT is cleared.
        unsafe {
            let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).ok()?;
            let services = locator
                .ConnectServer(
                    &BSTR::from("ROOT\\CIMV2"),
                    &BSTR::new(),
                    &BSTR::new(),
                    &BSTR::new(),
                    0,
                    &BSTR::new(),
                    None,
                )
                .ok()?;
            CoSetProxyBlanket(
                &services,
                RPC_C_AUTHN_WINNT,
                RPC_C_AUTHZ_NONE,
                None,
                RPC_C_AUTHN_LEVEL_CALL,
                RPC_C_IMP_LEVEL_IMPERSONATE,
                None,
                EOAC_NONE,
            )
            .ok()?;
            let rows = services
                .ExecQuery(
                    &BSTR::from("WQL"),
                    &BSTR::from(query),
                    WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                    None,
                )
                .ok()?;
            let mut out = Vec::new();
            // One budget for the whole enumeration, as 3.x's 60 s timeout.
            let deadline = Instant::now() + ENUMERATION_BUDGET;
            loop {
                let mut objects = [None];
                let mut returned = 0u32;
                let left = deadline.saturating_duration_since(Instant::now()).as_millis() as i32;
                let hr = rows.Next(left, &mut objects, &mut returned);
                match next_step(hr.0, returned) {
                    Step::Row => {}
                    Step::End => break,
                    // A partial list would pass for the whole one.
                    Step::Failed => return None,
                }
                let object = objects[0].take()?;
                let mut row = Vec::new();
                for property in properties {
                    let mut value = VARIANT::default();
                    let got = object.Get(&HSTRING::from(*property), 0, &mut value, None, None).is_ok();
                    // The properties asked for are strings; anything else is a blank.
                    let text = if got && value.Anonymous.Anonymous.vt == VT_BSTR {
                        value.Anonymous.Anonymous.Anonymous.bstrVal.to_string()
                    } else {
                        String::new()
                    };
                    let _ = VariantClear(&mut value);
                    row.push(text);
                }
                out.push(row);
            }
            Some(out)
        }
    }

    // SAFETY: balanced below; S_FALSE (already initialized the same way) also
    // counts and is balanced, RPC_E_CHANGED_MODE (another mode) is an error
    // and is not.
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let out = read(query, properties);
        if initialized {
            CoUninitialize();
        }
        out
    }
}

/// The enabled optional features, `(name, caption)`. Empty when WMI cannot answer.
#[cfg(windows)]
pub fn read_enabled_features() -> Vec<(String, String)> {
    wmi_query("SELECT Name, Caption FROM Win32_OptionalFeature WHERE InstallState = 1", &["Name", "Caption"])
        .unwrap_or_default()
        .into_iter()
        .filter_map(|r| Some((r.first()?.clone(), r.get(1)?.clone())))
        .collect()
}

/// The installed updates, `(HotFixID, Description, date)`.
#[cfg(windows)]
pub fn read_installed_updates() -> Vec<(String, String, Option<String>)> {
    wmi_query(
        "SELECT HotFixID, Description, InstalledOn FROM Win32_QuickFixEngineering",
        &["HotFixID", "Description", "InstalledOn"],
    )
    .unwrap_or_default()
    .into_iter()
    .filter_map(|r| Some((r.first()?.clone(), r.get(1)?.clone(), r.get(2).and_then(|t| parse_installed_on(t)))))
    .collect()
}

#[cfg(not(windows))]
pub fn read_enabled_features() -> Vec<(String, String)> {
    Vec::new()
}

#[cfg(not(windows))]
pub fn read_installed_updates() -> Vec<(String, String, Option<String>)> {
    Vec::new()
}

pub fn list_windows_features() -> Vec<Program> {
    feature_rows(&read_enabled_features())
}

pub fn list_windows_updates() -> Vec<Program> {
    update_rows(&read_installed_updates())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_timeout_or_an_error_is_not_the_end_of_the_list() {
        assert_eq!(next_step(0, 1), Step::Row);
        assert_eq!(next_step(1, 0), Step::End);
        assert_eq!(next_step(0x0004_0004, 0), Step::Failed, "timed out");
        assert_eq!(next_step(0x0004_0004, 1), Step::Failed);
        assert_eq!(next_step(-2147217406, 0), Step::Failed, "WBEM_E_FAILED");
        assert_eq!(next_step(0, 0), Step::Failed, "success with nothing is not the end");
    }
}
