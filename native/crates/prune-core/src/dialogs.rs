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

/// One row of a file dialog's type list: `("Installers", "*.exe;*.msi")`.
pub type Filter<'a> = (&'a str, &'a str);

/// A file to open; `None` when cancelled. Blocks until the dialog closes, so
/// it runs on a worker thread.
#[cfg(windows)]
pub fn pick_file(filters: &[Filter]) -> Result<Option<String>, String> {
    run_file_dialog(false, filters, "")
}

/// Where to save a file, offered `default_name`; `None` when cancelled. The
/// shell asks before overwriting.
#[cfg(windows)]
pub fn save_file(default_name: &str, filters: &[Filter]) -> Result<Option<String>, String> {
    run_file_dialog(true, filters, default_name)
}

#[cfg(windows)]
fn run_file_dialog(save: bool, filters: &[Filter], default_name: &str) -> Result<Option<String>, String> {
    use windows::Win32::Foundation::ERROR_CANCELLED;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{
        FOS_FORCEFILESYSTEM, FOS_OVERWRITEPROMPT, FOS_PATHMUSTEXIST, FileOpenDialog, FileSaveDialog, IFileDialog,
        IFileOpenDialog, IFileSaveDialog, SIGDN_FILESYSPATH,
    };
    use windows::core::{HSTRING, PCWSTR};

    fn ask(save: bool, filters: &[Filter], default_name: &str) -> windows::core::Result<Option<String>> {
        // The wide strings must outlive the dialog.
        let names: Vec<HSTRING> = filters.iter().map(|f| HSTRING::from(f.0)).collect();
        let specs: Vec<HSTRING> = filters.iter().map(|f| HSTRING::from(f.1)).collect();
        let types: Vec<COMDLG_FILTERSPEC> = names
            .iter()
            .zip(&specs)
            .map(|(n, s)| COMDLG_FILTERSPEC { pszName: PCWSTR(n.as_ptr()), pszSpec: PCWSTR(s.as_ptr()) })
            .collect();
        // SAFETY: COM is initialised by the caller; everything made here is
        // released on drop, and the shell's path string is freed once copied.
        unsafe {
            let dialog: IFileDialog = if save {
                CoCreateInstance::<_, IFileSaveDialog>(&FileSaveDialog, None, CLSCTX_INPROC_SERVER)?.into()
            } else {
                CoCreateInstance::<_, IFileOpenDialog>(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?.into()
            };
            let options = dialog.GetOptions()?;
            let extra = if save { FOS_OVERWRITEPROMPT } else { FOS_PATHMUSTEXIST };
            dialog.SetOptions(options | FOS_FORCEFILESYSTEM | extra)?;
            if !types.is_empty() {
                dialog.SetFileTypes(&types)?;
            }
            if save && !default_name.is_empty() {
                dialog.SetFileName(&HSTRING::from(default_name))?;
                if let Some(ext) = default_name.rsplit_once('.').map(|(_, e)| e) {
                    dialog.SetDefaultExtension(&HSTRING::from(ext))?;
                }
            }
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

    // SAFETY: balanced below.
    unsafe {
        let initialised = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let answer = ask(save, filters, default_name);
        if initialised {
            CoUninitialize();
        }
        answer.map_err(|e| e.message())
    }
}

#[cfg(not(windows))]
pub fn pick_file(_: &[Filter]) -> Result<Option<String>, String> {
    Err("Windows only".into())
}

#[cfg(not(windows))]
pub fn save_file(_: &str, _: &[Filter]) -> Result<Option<String>, String> {
    Err("Windows only".into())
}

/// Files, or folders, as many as the person likes; empty when cancelled. The
/// same blocking rule as the others.
#[cfg(windows)]
pub fn pick_many(folders: bool) -> Result<Vec<String>, String> {
    use windows::Win32::Foundation::ERROR_CANCELLED;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::{
        FOS_ALLOWMULTISELECT, FOS_FILEMUSTEXIST, FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog,
        SIGDN_FILESYSPATH,
    };

    fn ask(folders: bool) -> windows::core::Result<Vec<String>> {
        // SAFETY: as in `pick_folder`; each path string the shell allocated is
        // freed once it has been copied.
        unsafe {
            let dialog: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            let kind = if folders { FOS_PICKFOLDERS } else { FOS_FILEMUSTEXIST };
            dialog.SetOptions(dialog.GetOptions()? | FOS_FORCEFILESYSTEM | FOS_ALLOWMULTISELECT | kind)?;
            if let Err(e) = dialog.Show(None) {
                return if e.code() == ERROR_CANCELLED.to_hresult() { Ok(Vec::new()) } else { Err(e) };
            }
            let items = dialog.GetResults()?;
            let mut paths = Vec::new();
            for i in 0..items.GetCount()? {
                let name = items.GetItemAt(i)?.GetDisplayName(SIGDN_FILESYSPATH)?;
                let path = name.to_string();
                CoTaskMemFree(Some(name.0.cast()));
                paths.extend(path);
            }
            Ok(paths)
        }
    }

    // SAFETY: balanced below.
    unsafe {
        let initialised = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
        let answer = ask(folders);
        if initialised {
            CoUninitialize();
        }
        answer.map_err(|e| e.message())
    }
}

#[cfg(not(windows))]
pub fn pick_many(_: bool) -> Result<Vec<String>, String> {
    Err("Windows only".into())
}
