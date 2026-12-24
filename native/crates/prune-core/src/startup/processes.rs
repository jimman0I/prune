//! Tasks, services and running programs: starting, ending, switching
//! (`startupActions.js`, `startupSystemToggle.js`).

/// Why it did not work. `denied`: an administrator could.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub words: String,
    pub denied: bool,
}

impl From<String> for Problem {
    fn from(words: String) -> Problem {
        Problem { words, denied: false }
    }
}

impl From<&str> for Problem {
    fn from(words: &str) -> Problem {
        words.to_owned().into()
    }
}

#[cfg(windows)]
impl From<windows::core::Error> for Problem {
    fn from(e: windows::core::Error) -> Problem {
        Problem { words: e.message(), denied: e.code() == windows::Win32::Foundation::E_ACCESSDENIED }
    }
}

/// `\Folder\Name` to `(\Folder, Name)`, as Task Scheduler takes them.
pub fn split_task(key: &str) -> (&str, &str) {
    match key.rsplit_once('\\') {
        Some(("", name)) => (r"\", name),
        Some(parts) => parts,
        None => (r"\", key),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskWork {
    Enable(bool),
    Run,
    Stop,
}

/// Answers whether the task is enabled afterwards.
#[cfg(windows)]
pub fn task(key: &str, work: TaskWork) -> Result<bool, Problem> {
    use windows::Win32::Foundation::VARIANT_BOOL;
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
    };
    use windows::Win32::System::TaskScheduler::{ITaskService, TaskScheduler};
    use windows::Win32::System::Variant::VARIANT;
    use windows::core::BSTR;

    fn go(key: &str, work: TaskWork) -> windows::core::Result<bool> {
        let (folder, name) = split_task(key);
        // SAFETY: interfaces used within this call only.
        unsafe {
            let service: ITaskService = CoCreateInstance(&TaskScheduler, None, CLSCTX_INPROC_SERVER)?;
            let empty = VARIANT::default();
            service.Connect(&empty, &empty, &empty, &empty)?;
            let task = service.GetFolder(&BSTR::from(folder))?.GetTask(&BSTR::from(name))?;
            match work {
                TaskWork::Enable(on) => task.SetEnabled(VARIANT_BOOL::from(on))?,
                TaskWork::Run => drop(task.Run(&empty)?),
                TaskWork::Stop => task.Stop(0)?,
            }
            Ok(task.Enabled()?.as_bool())
        }
    }

    // SAFETY: balanced; `go` has dropped every interface by the time COM goes.
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_MULTITHREADED).is_ok();
        let out = go(key, work);
        if initialized {
            CoUninitialize();
        }
        Ok(out?)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceWork {
    /// By itself at sign-in, or only when something asks for it.
    Automatic(bool),
    Start,
    Stop,
}

/// Answers whether Windows starts the service by itself afterwards.
#[cfg(windows)]
pub fn service(name: &str, work: ServiceWork) -> Result<bool, Problem> {
    use std::time::{Duration, Instant};
    use windows::Win32::Foundation::{ERROR_SERVICE_ALREADY_RUNNING, ERROR_SERVICE_NOT_ACTIVE};
    use windows::Win32::System::Services::{
        CloseServiceHandle, ControlService, ENUM_SERVICE_STATUSW, EnumDependentServicesW, OpenSCManagerW, OpenServiceW,
        QUERY_SERVICE_CONFIGW, QueryServiceConfigW, QueryServiceStatus, SC_HANDLE, SC_MANAGER_CONNECT, SERVICE_ACTIVE,
        SERVICE_AUTO_START, SERVICE_CHANGE_CONFIG, SERVICE_CONTROL_STOP, SERVICE_DEMAND_START,
        SERVICE_ENUMERATE_DEPENDENTS, SERVICE_ERROR, SERVICE_NO_CHANGE, SERVICE_QUERY_CONFIG, SERVICE_QUERY_STATUS,
        SERVICE_RUNNING, SERVICE_START, SERVICE_STATUS, SERVICE_STATUS_CURRENT_STATE, SERVICE_STOP, SERVICE_STOPPED,
        StartServiceW,
    };
    use windows::core::{HSTRING, PCWSTR};

    struct Handle(SC_HANDLE);
    impl Drop for Handle {
        fn drop(&mut self) {
            // SAFETY: opened by this function and closed once.
            unsafe {
                let _ = CloseServiceHandle(self.0);
            }
        }
    }

    unsafe fn wait_for(h: &Handle, state: SERVICE_STATUS_CURRENT_STATE) -> Result<(), Problem> {
        let start = Instant::now();
        loop {
            let mut status = SERVICE_STATUS::default();
            // SAFETY: the handle is open and the struct is this frame's.
            unsafe { QueryServiceStatus(h.0, &mut status) }?;
            if status.dwCurrentState == state {
                return Ok(());
            }
            if start.elapsed() > Duration::from_secs(30) {
                return Err("The service did not answer in time.".into());
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    unsafe fn stop(scm: &Handle, name: &HSTRING) -> Result<(), Problem> {
        // SAFETY: handles close on drop; the buffer is aligned and sized by the call's own answer.
        unsafe {
            let access = SERVICE_STOP | SERVICE_QUERY_STATUS | SERVICE_ENUMERATE_DEPENDENTS;
            let h = Handle(OpenServiceW(scm.0, name, access)?);
            // What depends on it has to stop first.
            let (mut needed, mut count) = (0u32, 0u32);
            let _ = EnumDependentServicesW(h.0, SERVICE_ACTIVE, None, 0, &mut needed, &mut count);
            if needed > 0 {
                let mut buf = vec![0u64; needed as usize / 8 + 1];
                let first = buf.as_mut_ptr().cast::<ENUM_SERVICE_STATUSW>();
                let size = (buf.len() * 8) as u32;
                EnumDependentServicesW(h.0, SERVICE_ACTIVE, Some(first), size, &mut needed, &mut count)?;
                for one in std::slice::from_raw_parts(first, count as usize) {
                    stop(scm, &one.lpServiceName.to_hstring())?;
                }
            }
            let mut status = SERVICE_STATUS::default();
            match ControlService(h.0, SERVICE_CONTROL_STOP, &mut status) {
                Err(e) if e.code() != ERROR_SERVICE_NOT_ACTIVE.to_hresult() => Err(e.into()),
                _ => wait_for(&h, SERVICE_STOPPED),
            }
        }
    }

    let wide = HSTRING::from(name);
    // SAFETY: as above.
    unsafe {
        let scm = Handle(OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_CONNECT)?);
        match work {
            ServiceWork::Automatic(on) => {
                let h = Handle(OpenServiceW(scm.0, &wide, SERVICE_CHANGE_CONFIG)?);
                let start = if on { SERVICE_AUTO_START } else { SERVICE_DEMAND_START };
                let none = PCWSTR::null();
                windows::Win32::System::Services::ChangeServiceConfigW(
                    h.0,
                    windows::Win32::System::Services::ENUM_SERVICE_TYPE(SERVICE_NO_CHANGE),
                    start,
                    SERVICE_ERROR(SERVICE_NO_CHANGE),
                    none,
                    none,
                    None,
                    none,
                    none,
                    none,
                    none,
                )?;
            }
            ServiceWork::Start => {
                let h = Handle(OpenServiceW(scm.0, &wide, SERVICE_START | SERVICE_QUERY_STATUS)?);
                match StartServiceW(h.0, None) {
                    Err(e) if e.code() != ERROR_SERVICE_ALREADY_RUNNING.to_hresult() => return Err(e.into()),
                    _ => wait_for(&h, SERVICE_RUNNING)?,
                }
            }
            ServiceWork::Stop => stop(&scm, &wide)?,
        }
        let h = Handle(OpenServiceW(scm.0, &wide, SERVICE_QUERY_CONFIG)?);
        let mut size = 0u32;
        let _ = QueryServiceConfigW(h.0, None, 0, &mut size);
        let mut buf = vec![0u64; size as usize / 8 + 1];
        let config = buf.as_mut_ptr().cast::<QUERY_SERVICE_CONFIGW>();
        QueryServiceConfigW(h.0, Some(config), (buf.len() * 8) as u32, &mut size)?;
        Ok((*config).dwStartType == SERVICE_AUTO_START)
    }
}

/// Ends every process running this very file; how many there were. Never this one.
#[cfg(windows)]
pub fn end(executable: &str) -> Result<usize, Problem> {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::System::Threading::{OpenProcess, PROCESS_TERMINATE, TerminateProcess};
    let own = std::process::id();
    let mut ended = 0;
    for p in crate::programs::running::list_processes() {
        if p.id == own || !p.path.eq_ignore_ascii_case(executable) {
            continue;
        }
        // SAFETY: the handle is closed once.
        unsafe {
            let process = OpenProcess(PROCESS_TERMINATE, false, p.id)?;
            let done = TerminateProcess(process, 1);
            let _ = CloseHandle(process);
            done?;
        }
        ended += 1;
    }
    Ok(ended)
}

#[cfg(not(windows))]
mod elsewhere {
    use super::*;
    pub fn task(_: &str, _: TaskWork) -> Result<bool, Problem> {
        Err("Windows only".into())
    }
    pub fn service(_: &str, _: ServiceWork) -> Result<bool, Problem> {
        Err("Windows only".into())
    }
    pub fn end(_: &str) -> Result<usize, Problem> {
        Err("Windows only".into())
    }
}
#[cfg(not(windows))]
pub use elsewhere::*;
