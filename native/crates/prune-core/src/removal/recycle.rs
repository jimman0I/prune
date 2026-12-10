//! Sending files and folders to the Windows Recycle Bin (3.x `recycleBin.js`).
//!
//! The alternative to quarantining is not deleting outright: the user gets
//! their space back from a place they already know how to empty, and a file
//! taken by mistake is still recoverable through a UI they already trust.
//!
//! 3.x called `Microsoft.VisualBasic.FileIO.FileSystem` through PowerShell.
//! This uses the shell's own `IFileOperation`, the call Explorer's delete
//! makes, one path at a time so each path gets its own answer. A path is
//! counted as recycled only when the shell said yes AND it is gone from the
//! disk: never counted as gone without both.
use std::path::Path;

/// Which paths went, which did not, and why the whole call died if it did.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecycleOutcome {
    pub recycled: Vec<String>,
    pub failed: Vec<String>,
    pub error: Option<String>,
}

/// Reports rather than fails: a batch where one file was locked is a partial
/// success with a name attached. A path that is not there is a failure.
pub fn send_to_recycle_bin(paths: &[String]) -> RecycleOutcome {
    let usable: Vec<&String> = paths.iter().filter(|p| !p.trim().is_empty()).collect();
    let mut out = RecycleOutcome::default();
    if usable.is_empty() {
        return out;
    }
    #[cfg(windows)]
    {
        use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoUninitialize};
        // SAFETY: balanced below; an apartment already set up stays as it is.
        let initialized = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        // The whole call dying (no shell to ask) is the one failure with a
        // reason worth showing against every path.
        let work = match available() {
            Ok(()) => usable,
            Err(e) => {
                out.failed = usable.into_iter().cloned().collect();
                out.error = Some(e.message());
                Vec::new()
            }
        };
        for path in work {
            if !Path::new(path).exists() {
                out.failed.push(path.clone());
                continue;
            }
            match recycle_one(path) {
                Ok(()) if !Path::new(path).exists() => out.recycled.push(path.clone()),
                Ok(()) => out.failed.push(path.clone()),
                Err(_) => out.failed.push(path.clone()),
            }
        }
        if initialized {
            // SAFETY: paired with the successful CoInitializeEx above.
            unsafe { CoUninitialize() };
        }
    }
    #[cfg(not(windows))]
    {
        out.failed = usable.into_iter().cloned().collect();
        out.error = Some("Windows only".into());
    }
    out
}

#[cfg(windows)]
fn available() -> windows::core::Result<()> {
    use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
    use windows::Win32::UI::Shell::{FileOperation, IFileOperation};
    // SAFETY: created and released.
    unsafe { CoCreateInstance::<_, IFileOperation>(&FileOperation, None, CLSCTX_ALL) }.map(|_| ())
}

#[cfg(windows)]
fn recycle_one(path: &str) -> windows::core::Result<()> {
    use windows::Win32::System::Com::{CLSCTX_ALL, CoCreateInstance};
    use windows::Win32::UI::Shell::{
        FOF_ALLOWUNDO, FOF_NOCONFIRMATION, FOF_NOERRORUI, FOF_SILENT, FOFX_EARLYFAILURE, FOFX_RECYCLEONDELETE,
        FileOperation, IFileOperation, IShellItem, SHCreateItemFromParsingName,
    };
    use windows::core::HSTRING;
    // SAFETY: COM objects used within this call only.
    unsafe {
        let op: IFileOperation = CoCreateInstance(&FileOperation, None, CLSCTX_ALL)?;
        op.SetOperationFlags(
            FOF_ALLOWUNDO | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI | FOFX_RECYCLEONDELETE | FOFX_EARLYFAILURE,
        )?;
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(path), None)?;
        op.DeleteItem(&item, None)?;
        op.PerformOperations()?;
        if op.GetAnyOperationsAborted()?.as_bool() {
            return Err(windows::core::Error::new(windows::Win32::Foundation::E_ABORT, "The operation was cancelled."));
        }
    }
    Ok(())
}
