//! Reading and writing `.lnk` files, through the shell's own link object (what
//! `WScript.Shell`'s `CreateShortcut` wraps).
use std::path::Path;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Shortcut {
    pub target: String,
    pub arguments: String,
    pub folder: String,
    /// The picture it asks for: a file and which one in it.
    pub icon: (String, i32),
}

#[cfg(windows)]
mod imp {
    use super::Shortcut;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize, IPersistFile,
        STGM_READ, STGM_READWRITE,
    };
    use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
    use windows::core::{HSTRING, Interface, Result};

    fn text(buffer: &[u16]) -> String {
        let end = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
        String::from_utf16_lossy(&buffer[..end])
    }

    /// `work` with COM on this thread, left as it was found.
    fn with_com<T>(work: impl FnOnce() -> Result<T>) -> Result<T> {
        // SAFETY: balanced; every interface `work` made is gone when it returns.
        unsafe {
            let initialised = CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_ok();
            let out = work();
            if initialised {
                CoUninitialize();
            }
            out
        }
    }

    pub fn read(path: &str) -> Result<Shortcut> {
        // SAFETY: each buffer outlives the call it is handed to.
        with_com(|| unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.cast::<IPersistFile>()?.Load(&HSTRING::from(path), STGM_READ)?;
            let mut buffer = vec![0u16; 32768];
            let mut out = Shortcut::default();
            if link.GetPath(&mut buffer, std::ptr::null_mut(), 0).is_ok() {
                out.target = text(&buffer);
            }
            if link.GetArguments(&mut buffer).is_ok() {
                out.arguments = text(&buffer);
            }
            if link.GetWorkingDirectory(&mut buffer).is_ok() {
                out.folder = text(&buffer);
            }
            let mut index = 0;
            if link.GetIconLocation(&mut buffer, &mut index).is_ok() {
                out.icon = (crate::winreg::expand_env(&text(&buffer)), index);
            }
            Ok(out)
        })
    }

    /// A new target and its folder; everything else in the file stays.
    pub fn retarget(path: &str, target: &str) -> Result<()> {
        let folder = std::path::Path::new(target).parent().map(|p| p.display().to_string()).unwrap_or_default();
        // SAFETY: every string outlives its call.
        with_com(|| unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            let file: IPersistFile = link.cast()?;
            file.Load(&HSTRING::from(path), STGM_READWRITE)?;
            link.SetPath(&HSTRING::from(target))?;
            link.SetWorkingDirectory(&HSTRING::from(folder.as_str()))?;
            file.Save(&HSTRING::from(path), true)
        })
    }

    /// Another picture; everything else in the file stays.
    pub fn set_icon(path: &str, file: &str, index: i32) -> Result<()> {
        // SAFETY: every string outlives its call.
        with_com(|| unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            let stored: IPersistFile = link.cast()?;
            stored.Load(&HSTRING::from(path), STGM_READWRITE)?;
            link.SetIconLocation(&HSTRING::from(file), index)?;
            stored.Save(&HSTRING::from(path), true)
        })
    }

    pub fn write(path: &str, s: &Shortcut) -> Result<()> {
        // SAFETY: every string outlives its call.
        with_com(|| unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            link.SetPath(&HSTRING::from(s.target.as_str()))?;
            link.SetArguments(&HSTRING::from(s.arguments.as_str()))?;
            link.SetWorkingDirectory(&HSTRING::from(s.folder.as_str()))?;
            link.cast::<IPersistFile>()?.Save(&HSTRING::from(path), true)
        })
    }
}

/// `None` for a file that is no readable shortcut.
pub fn read(path: &str) -> Option<Shortcut> {
    #[cfg(windows)]
    return imp::read(path).ok();
    #[cfg(not(windows))]
    {
        let _ = path;
        None
    }
}

/// Points an existing shortcut at `target`.
pub fn retarget(path: &str, target: &str) -> Result<(), String> {
    #[cfg(windows)]
    return imp::retarget(path, target).map_err(|e| e.message());
    #[cfg(not(windows))]
    {
        let _ = (path, target);
        Err("Windows only".into())
    }
}

/// Gives an existing shortcut the `index`th picture of `file`.
pub fn set_icon(path: &str, file: &str, index: i32) -> Result<(), String> {
    #[cfg(windows)]
    return imp::set_icon(path, file, index).map_err(|e| e.message());
    #[cfg(not(windows))]
    {
        let _ = (path, file, index);
        Err("Windows only".into())
    }
}

/// Never over a file that is already there.
pub fn write(path: &Path, shortcut: &Shortcut) -> Result<(), String> {
    if path.exists() {
        return Err("There is already a shortcut with that name.".into());
    }
    #[cfg(windows)]
    return imp::write(&path.display().to_string(), shortcut).map_err(|e| e.message());
    #[cfg(not(windows))]
    {
        let _ = shortcut;
        Err("Windows only".into())
    }
}
