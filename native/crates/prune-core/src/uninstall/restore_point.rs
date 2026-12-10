//! A System Restore point (`restorePoint.js`), best effort and never an
//! error: Windows allows one a day and only with administrator rights.
//!
//! 3.x ran `Checkpoint-Computer`, which calls WMI's
//! `SystemRestore.CreateRestorePoint`; 4.0 calls that method itself
//! (deliberate difference 1), with the same type (12,
//! `APPLICATION_UNINSTALL`) and event (100, `BEGIN_SYSTEM_CHANGE`).
use super::model::RestorePointResult;

/// The answer as the uninstall reports it.
pub fn restore_point_outcome(answer: Result<u32, String>) -> RestorePointResult {
    match answer {
        Ok(0) => RestorePointResult { created: true, reason: None },
        Ok(code) => RestorePointResult {
            created: false,
            reason: Some(format!("System Restore did not create a restore point (error {code}).")),
        },
        Err(reason) => RestorePointResult { created: false, reason: Some(reason) },
    }
}

pub fn try_create(description: &str) -> RestorePointResult {
    restore_point_outcome(create(description))
}

#[cfg(windows)]
fn create(description: &str) -> Result<u32, String> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoSetProxyBlanket,
        CoUninitialize, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL, RPC_C_IMP_LEVEL_IMPERSONATE,
    };
    use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
    use windows::Win32::System::Variant::{VARIANT, VariantClear};
    use windows::Win32::System::Wmi::{IWbemClassObject, IWbemLocator, WBEM_FLAG_RETURN_WBEM_COMPLETE, WbemLocator};
    use windows::core::{BSTR, HSTRING};

    fn call(description: &str) -> Result<u32, String> {
        let err = |e: windows::core::Error| e.message();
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
            class
                .GetMethod(&HSTRING::from("CreateRestorePoint"), 0, &mut signature, std::ptr::null_mut())
                .map_err(err)?;
            let input = signature.ok_or("System Restore is not available.")?.SpawnInstance(0).map_err(err)?;
            let mut text = VARIANT::from(BSTR::from(description));
            let mut kind = VARIANT::from(12i32);
            let mut event = VARIANT::from(100i32);
            input.Put(&HSTRING::from("Description"), 0, &text, 0).map_err(err)?;
            input.Put(&HSTRING::from("RestorePointType"), 0, &kind, 0).map_err(err)?;
            input.Put(&HSTRING::from("EventType"), 0, &event, 0).map_err(err)?;
            let _ = VariantClear(&mut text);
            let _ = VariantClear(&mut kind);
            let _ = VariantClear(&mut event);
            let mut output: Option<IWbemClassObject> = None;
            services
                .ExecMethod(
                    &BSTR::from("SystemRestore"),
                    &BSTR::from("CreateRestorePoint"),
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
        let out = call(description);
        if initialized {
            CoUninitialize();
        }
        out
    }
}

#[cfg(not(windows))]
fn create(_: &str) -> Result<u32, String> {
    Err("Windows only".into())
}
