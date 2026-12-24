//! WMI questions asked in process (`IWbemServices::ExecQuery`), where 3.x
//! started PowerShell for each. Blocks: a worker thread's work.
use std::time::Duration;

/// One property of one row.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Cell {
    /// Null, or a type nothing here asks for.
    #[default]
    Blank,
    Text(String),
    Number(i64),
}

impl Cell {
    pub fn text(&self) -> Option<&str> {
        match self {
            Cell::Text(t) => Some(t),
            _ => None,
        }
    }

    /// A number, 64-bit ones included: WMI hands those over as text.
    pub fn number(&self) -> Option<u64> {
        match self {
            Cell::Number(n) => u64::try_from(*n).ok(),
            Cell::Text(t) => t.trim().parse().ok(),
            Cell::Blank => None,
        }
    }
}

/// What one `IEnumWbemClassObject::Next` call said.
#[cfg_attr(not(windows), allow(dead_code))]
#[derive(Debug, PartialEq, Eq)]
enum Step {
    Row,
    End,
    Failed,
}

/// `hr` is `Next`'s HRESULT, `returned` how many objects it handed back.
/// S_OK gives the row; S_FALSE with none is the end; WBEM_S_TIMEDOUT
/// (0x40004, a success code) and every error mean the list is incomplete.
#[cfg_attr(not(windows), allow(dead_code))]
fn next_step(hr: i32, returned: u32) -> Step {
    const WBEM_S_TIMEDOUT: i32 = 0x0004_0004;
    match hr {
        0 | 1 if returned > 0 => Step::Row,
        1 if returned == 0 => Step::End,
        _ if hr == WBEM_S_TIMEDOUT || hr < 0 || returned == 0 => Step::Failed,
        _ => Step::Row,
    }
}

/// The rows `query` finds in `namespace`, each with `properties` in the order
/// given. `None` when WMI cannot answer, or not in full within `budget`: a
/// partial list would pass for the whole one.
#[cfg(windows)]
pub fn query(namespace: &str, query: &str, properties: &[&str], budget: Duration) -> Option<Vec<Vec<Cell>>> {
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
    // SAFETY: balanced below; S_FALSE (already initialized the same way) also
    // counts and is balanced, RPC_E_CHANGED_MODE (another mode) is an error
    // and is not. `read` drops every interface it made before this returns.
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let out = read(namespace, query, properties, budget);
        if initialized {
            CoUninitialize();
        }
        out
    }
}

#[cfg(not(windows))]
pub fn query(_: &str, _: &str, _: &[&str], _: Duration) -> Option<Vec<Vec<Cell>>> {
    None
}

/// # Safety
/// COM must be initialized on this thread until this returns.
#[cfg(windows)]
unsafe fn read(namespace: &str, query: &str, properties: &[&str], budget: Duration) -> Option<Vec<Vec<Cell>>> {
    use std::time::Instant;

    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, CoCreateInstance, CoSetProxyBlanket, EOAC_NONE, RPC_C_AUTHN_LEVEL_CALL,
        RPC_C_IMP_LEVEL_IMPERSONATE,
    };
    use windows::Win32::System::Rpc::{RPC_C_AUTHN_WINNT, RPC_C_AUTHZ_NONE};
    use windows::Win32::System::Variant::{VARIANT, VariantClear};
    use windows::Win32::System::Wmi::{
        IWbemLocator, WBEM_FLAG_FORWARD_ONLY, WBEM_FLAG_RETURN_IMMEDIATELY, WbemLocator,
    };
    use windows::core::{BSTR, HSTRING};

    let none = BSTR::new();
    // SAFETY: COM is up (the caller's promise); every interface and VARIANT
    // lives only inside this function, and each VARIANT is cleared.
    unsafe {
        let locator: IWbemLocator = CoCreateInstance(&WbemLocator, None, CLSCTX_INPROC_SERVER).ok()?;
        let services = locator.ConnectServer(&BSTR::from(namespace), &none, &none, &none, 0, &none, None).ok()?;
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
        let how = WBEM_FLAG_FORWARD_ONLY | WBEM_FLAG_RETURN_IMMEDIATELY;
        let rows = services.ExecQuery(&BSTR::from("WQL"), &BSTR::from(query), how, None).ok()?;
        let mut out = Vec::new();
        let deadline = Instant::now() + budget;
        loop {
            let mut objects = [None];
            let mut returned = 0u32;
            let left = deadline.saturating_duration_since(Instant::now()).as_millis() as i32;
            match next_step(rows.Next(left, &mut objects, &mut returned).0, returned) {
                Step::Row => {}
                Step::End => return Some(out),
                Step::Failed => return None,
            }
            let object = objects[0].take()?;
            let row = properties.iter().map(|property| {
                let mut value = VARIANT::default();
                let got = object.Get(&HSTRING::from(*property), 0, &mut value, None, None).is_ok();
                let cell = if got { cell(&value) } else { Cell::Blank };
                let _ = VariantClear(&mut value);
                cell
            });
            out.push(row.collect());
        }
    }
}

#[cfg(windows)]
fn cell(value: &windows::Win32::System::Variant::VARIANT) -> Cell {
    use windows::Win32::System::Variant::{VT_BOOL, VT_BSTR, VT_I2, VT_I4, VT_UI1};
    // SAFETY: `vt` says which member of the union is the live one.
    unsafe {
        let inner = &value.Anonymous.Anonymous;
        match inner.vt {
            VT_BSTR => Cell::Text(inner.Anonymous.bstrVal.to_string()),
            VT_I4 => Cell::Number(inner.Anonymous.lVal.into()),
            VT_I2 => Cell::Number(inner.Anonymous.iVal.into()),
            VT_UI1 => Cell::Number(inner.Anonymous.bVal.into()),
            VT_BOOL => Cell::Number(i64::from(inner.Anonymous.boolVal.as_bool())),
            _ => Cell::Blank,
        }
    }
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

    #[test]
    fn a_big_number_arrives_as_text() {
        assert_eq!(Cell::Text("1024209543168".into()).number(), Some(1_024_209_543_168));
        assert_eq!(Cell::Number(-1).number(), None);
        assert_eq!(Cell::Blank.number(), None);
        assert_eq!(Cell::Number(4).text(), None);
    }
}
