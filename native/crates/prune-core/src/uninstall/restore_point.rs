//! A System Restore point (`restorePoint.js`), best effort and never an
//! error: Windows allows one a day and only with administrator rights.
//!
//! 3.x ran `Checkpoint-Computer`, which calls WMI's
//! `SystemRestore.CreateRestorePoint`; 4.0 calls that method itself
//! (deliberate difference 1), with the same types: 1 (`APPLICATION_UNINSTALL`)
//! before an uninstall or a forced removal, 12 (`MODIFY_SETTINGS`) before a
//! Windows feature or update is removed; event 100 (`BEGIN_SYSTEM_CHANGE`).
use std::time::Duration;

use serde::{Deserialize, Serialize};

use super::model::RestorePointResult;

/// `RestorePointType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    ApplicationUninstall = 1,
    ModifySettings = 12,
}

/// A Windows error in words. WMI's own codes (access denied among them) have
/// no system message, so `message` comes back empty and the person read
/// "(...)" with nothing inside; those say so, and name the code.
pub fn describe_error(message: &str, code: u32) -> String {
    let message = message.trim();
    // WBEM_E_ACCESS_DENIED: the restore point needs an administrator.
    if code == 0x8004_1003 {
        return "Windows would not let Prune make one; it needs Prune to run as administrator".into();
    }
    if message.is_empty() { format!("Windows error 0x{code:08X}") } else { format!("{message} (0x{code:08X})") }
}

/// The reason when System Protection is off, which the app offers to turn on.
pub const PROTECTION_OFF: &str = "System Protection may be turned off for the Windows drive.";

/// The answer as the uninstall reports it.
pub fn restore_point_outcome(answer: Result<u32, String>) -> RestorePointResult {
    match answer {
        Ok(0) => RestorePointResult { created: true, reason: None },
        // ERROR_SERVICE_DISABLED.
        Ok(1058) => RestorePointResult { created: false, reason: Some(PROTECTION_OFF.into()) },
        Ok(code) => RestorePointResult {
            created: false,
            reason: Some(format!("System Restore did not create a restore point (error {code}).")),
        },
        // Whatever failed, the person is told something.
        Err(reason) if reason.trim().is_empty() => {
            RestorePointResult { created: false, reason: Some("System Restore is not available".into()) }
        }
        Err(reason) => RestorePointResult { created: false, reason: Some(reason) },
    }
}

/// Before an uninstall or a forced removal.
pub fn try_create(description: &str) -> RestorePointResult {
    let said = restore_point_outcome(create(description, Kind::ApplicationUninstall));
    confirm(said, newest_age())
}

/// The reason when the only restore point is an older one from the same day;
/// the app says this one in the person's language.
pub const ONE_A_DAY: &str = "Windows allows one restore point a day, and there is already one";

/// What the call said, checked against the newest point there is: Windows'
/// one-a-day limit lets the call succeed without making anything.
pub fn confirm(said: RestorePointResult, newest_age: Result<Option<Duration>, String>) -> RestorePointResult {
    let failed = |reason: &str| RestorePointResult { created: false, reason: Some(reason.into()) };
    match newest_age {
        Err(_) => said,
        Ok(Some(age)) if age < Duration::from_secs(10 * 60) => RestorePointResult { created: true, reason: None },
        Ok(_) if !said.created => said,
        Ok(Some(age)) if age < Duration::from_secs(24 * 3600) => failed(ONE_A_DAY),
        Ok(_) => failed(PROTECTION_OFF),
    }
}

/// Whether a Windows feature or update change is protected (3.x's
/// `restorePointBlock`): `created` when the newest restore point is under
/// 10 minutes old, `recent` when under a day; `reason` says why not.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Guard {
    pub created: bool,
    pub recent: bool,
    pub reason: String,
}

/// Judged by the newest restore point, not by the call: under Windows' one-a-day
/// limit the call succeeds without making one, and yesterday's still covers the
/// change.
pub fn judge(create_error: Option<String>, newest_age: Result<Option<Duration>, String>) -> Guard {
    let mut g = Guard { reason: create_error.unwrap_or_default(), ..Guard::default() };
    match newest_age {
        Ok(Some(age)) if age < Duration::from_secs(10 * 60) => g.created = true,
        Ok(Some(age)) if age < Duration::from_secs(24 * 3600) => g.recent = true,
        Ok(_) => {}
        Err(e) => {
            if g.reason.is_empty() {
                g.reason = e;
            }
        }
    }
    if !g.created && !g.recent && g.reason.is_empty() {
        g.reason = PROTECTION_OFF.into();
    }
    g
}

/// Makes a `MODIFY_SETTINGS` point and judges it.
pub fn guard(description: &str) -> Guard {
    let error = match create(description, Kind::ModifySettings) {
        Ok(0) => None,
        Ok(code) => Some(format!("System Restore did not create a restore point (error {code}).")),
        Err(e) => Some(e),
    };
    judge(error, newest_age())
}

/// `yyyymmddHHMMSS.ffffff+UUU` (a CIM datetime, offset in minutes) as
/// seconds since 1970.
pub fn cim_seconds(text: &str) -> Option<i64> {
    let n = |a: usize, b: usize| text.get(a..b)?.parse::<i64>().ok();
    let (y, mo, d, h, mi, s) = (n(0, 4)?, n(4, 6)?, n(6, 8)?, n(8, 10)?, n(10, 12)?, n(12, 14)?);
    let offset = text.get(21..).and_then(|o| o.parse::<i64>().ok()).unwrap_or(0);
    // Days from 1970-01-01 (Howard Hinnant's civil-from-days, inverted).
    let (y2, m2) = if mo <= 2 { (y - 1, mo + 9) } else { (y, mo - 3) };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * m2 + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Some(days * 86_400 + h * 3600 + mi * 60 + s - offset * 60)
}

/// How old the newest restore point is; `None` when there is none.
fn newest_age() -> Result<Option<Duration>, String> {
    let now =
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e| e.to_string())?.as_secs() as i64;
    Ok(creation_times()?
        .iter()
        .filter_map(|t| cim_seconds(t))
        .max()
        .map(|newest| Duration::from_secs((now - newest).max(0) as u64)))
}

#[cfg(windows)]
fn create(description: &str, kind: Kind) -> Result<u32, String> {
    use windows::Win32::System::Variant::VARIANT;
    use windows::core::BSTR;

    system_restore(
        "CreateRestorePoint",
        vec![
            ("Description", VARIANT::from(BSTR::from(description))),
            ("RestorePointType", VARIANT::from(kind as i32)),
            // BEGIN_SYSTEM_CHANGE.
            ("EventType", VARIANT::from(100i32)),
        ],
    )
}

/// Turns System Protection on for the Windows drive. Needs administrator.
/// Windows then keeps restore points there.
#[cfg(windows)]
pub fn enable() -> Result<(), String> {
    use windows::Win32::System::Variant::VARIANT;
    use windows::core::BSTR;

    let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    let drive = VARIANT::from(BSTR::from(format!("{drive}\\")));
    match system_restore("Enable", vec![("Drive", drive)])? {
        0 => Ok(()),
        code => Err(describe_error("", code)),
    }
}

#[cfg(not(windows))]
pub fn enable() -> Result<(), String> {
    Err("Windows only".into())
}

/// Calls a static method of WMI's `SystemRestore` and returns its answer.
#[cfg(windows)]
fn system_restore(method: &str, args: Vec<(&str, windows::Win32::System::Variant::VARIANT)>) -> Result<u32, String> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoSetProxyBlanket,
        CoUninitialize, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE,
    };
    use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
    use windows::Win32::System::Variant::{VARIANT, VariantClear};
    use windows::Win32::System::Wmi::{IWbemClassObject, IWbemLocator, WBEM_FLAG_RETURN_WBEM_COMPLETE, WbemLocator};
    use windows::core::{BSTR, HSTRING};

    fn call(method: &str, args: Vec<(&str, VARIANT)>) -> Result<u32, String> {
        let err = |e: windows::core::Error| describe_error(&e.message(), e.code().0 as u32);
        // SAFETY: COM is initialized by the caller; every interface and
        // VARIANT lives only inside this function, and each VARIANT is cleared.
        unsafe {
            let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).map_err(err)?;
            let services = locator
                .ConnectServer(
                    &BSTR::from("ROOT\\DEFAULT"),
                    &BSTR::new(),
                    &BSTR::new(),
                    &BSTR::new(),
                    0,
                    &BSTR::new(),
                    None,
                )
                .map_err(err)?;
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
            .map_err(err)?;
            let mut class: Option<IWbemClassObject> = None;
            services
                .GetObject(&BSTR::from("SystemRestore"), WBEM_FLAG_RETURN_WBEM_COMPLETE, None, Some(&mut class), None)
                .map_err(err)?;
            let class = class.ok_or("System Restore is not available.")?;
            let mut signature: Option<IWbemClassObject> = None;
            class.GetMethod(&HSTRING::from(method), 0, &mut signature, std::ptr::null_mut()).map_err(err)?;
            let input = signature.ok_or("System Restore is not available.")?.SpawnInstance(0).map_err(err)?;
            for (name, mut value) in args {
                input.Put(&HSTRING::from(name), 0, &value, 0).map_err(err)?;
                let _ = VariantClear(&mut value);
            }
            let mut output: Option<IWbemClassObject> = None;
            services
                .ExecMethod(
                    &BSTR::from("SystemRestore"),
                    &BSTR::from(method),
                    WBEM_FLAG_RETURN_WBEM_COMPLETE,
                    None,
                    &input,
                    Some(&mut output),
                    None,
                )
                .map_err(err)?;
            let output = output.ok_or("System Restore gave no answer.")?;
            let mut value = VARIANT::default();
            output.Get(&HSTRING::from("ReturnValue"), 0, &mut value, None, None).map_err(err)?;
            let code = i32::try_from(&value).map(|v| v as u32).unwrap_or(u32::MAX);
            let _ = VariantClear(&mut value);
            Ok(code)
        }
    }

    // SAFETY: balanced below, as in programs::windows_items.
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let out = call(method, args);
        if initialized {
            CoUninitialize();
        }
        out
    }
}

#[cfg(not(windows))]
fn create(_: &str, _: Kind) -> Result<u32, String> {
    Err("Windows only".into())
}

/// Every restore point's `CreationTime`, from WMI.
#[cfg(windows)]
fn creation_times() -> Result<Vec<String>, String> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoSetProxyBlanket,
        CoUninitialize, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE,
    };
    use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
    use windows::Win32::System::Variant::{VARIANT, VT_BSTR, VariantClear};
    use windows::Win32::System::Wmi::{
        IWbemClassObject, IWbemLocator, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY, WBEM_INFINITE,
        WbemLocator,
    };
    use windows::core::{BSTR, HSTRING};

    fn query() -> Result<Vec<String>, String> {
        let err = |e: windows::core::Error| describe_error(&e.message(), e.code().0 as u32);
        // SAFETY: as in `create`.
        unsafe {
            let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).map_err(err)?;
            let services = locator
                .ConnectServer(
                    &BSTR::from("ROOT\\DEFAULT"),
                    &BSTR::new(),
                    &BSTR::new(),
                    &BSTR::new(),
                    0,
                    &BSTR::new(),
                    None,
                )
                .map_err(err)?;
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
            .map_err(err)?;
            let rows = services
                .ExecQuery(
                    &BSTR::from("WQL"),
                    &BSTR::from("SELECT CreationTime FROM SystemRestore"),
                    WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY,
                    None,
                )
                .map_err(err)?;
            let mut out = Vec::new();
            loop {
                let mut row: [Option<IWbemClassObject>; 1] = [None];
                let mut got = 0u32;
                if rows.Next(WBEM_INFINITE, &mut row, &mut got).is_err() || got == 0 {
                    break;
                }
                let Some(row) = row[0].take() else { break };
                let mut value = VARIANT::default();
                if row.Get(&HSTRING::from("CreationTime"), 0, &mut value, None, None).is_ok()
                    && value.Anonymous.Anonymous.vt == VT_BSTR
                {
                    out.push(value.Anonymous.Anonymous.Anonymous.bstrVal.to_string());
                }
                let _ = VariantClear(&mut value);
            }
            Ok(out)
        }
    }
    // SAFETY: balanced below.
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let out = query();
        if initialized {
            CoUninitialize();
        }
        out
    }
}

#[cfg(not(windows))]
fn creation_times() -> Result<Vec<String>, String> {
    Err("Windows only".into())
}
