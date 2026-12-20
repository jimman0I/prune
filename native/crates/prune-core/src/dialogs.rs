//! Windows' own pickers. 3.x asked a PowerShell `FolderBrowserDialog`
//! (`pickPath('folder')`); 4.0 asks the shell directly, with the modern
//! folder dialog, so there is no process to start and no script to quote.

/// The folder the person chose; `None` when they cancelled. Blocks until the
/// dialog closes, so it runs on a worker thread, never the UI's.
#[cfg(windows)]
pub fn pick_folder() -> Result<Option<String>, String> {
    use windows::Win32::Foundation::ERROR_CANCELLED;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::{
        FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH,
    };

    fn ask() -> windows::core::Result<Option<String>> {
        // SAFETY: COM is initialised by the caller; the dialog and the item
        // are released when they drop, and the path string the shell
        // allocated is freed once it has been copied.
        unsafe {
            let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            let options = dialog.GetOptions()?;
            dialog.SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)?;
            if let Err(e) = dialog.Show(None) {
                return if e.code() == ERROR_CANCELLED.to_hresult() { Ok(None) } else { Err(e) };
            }
            let item = dialog.GetResult()?;
            let name = item.GetDisplayName(SIGDN_FILESYSPATH)?;
            let path = name.to_string();
            CoTaskMemFree(Some(name.0.cast()));
            Ok(path.ok())
        }
    }

    // SAFETY: balanced below, as in programs::windows_items.
    unsafe {
        let initialised = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let answer = ask();
        if initialised {
            CoUninitialize();
        }
        answer.map_err(|e| e.message())
    }
}

#[cfg(not(windows))]
pub fn pick_folder() -> Result<Option<String>, String> {
    Err("Windows only".into())
}
