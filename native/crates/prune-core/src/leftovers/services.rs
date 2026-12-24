//! Services a program registered (`leftoverScan.scanServices`), Advanced
//! only. Reported so the person can look; never removed (a wrong `sc delete`
//! can stop Windows booting). Anything running out of the Windows folder is
//! dropped whatever it is called.
use super::model::{Group, ServiceItem};
use super::pattern::Pattern;
use super::tasks::anchor_forms;

/// One service as `Win32_Service` lists it: `Name`, `DisplayName`, `PathName`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ServiceRecord {
    pub name: String,
    pub display_name: String,
    pub path_name: String,
    /// Whether Windows starts it by itself.
    pub automatic: bool,
}

pub fn scan_services(
    name: &str,
    publisher: &str,
    tokens: &[String],
    anchor_dirs: &[String],
    all: &[ServiceRecord],
    windows_dir: &str,
) -> Group<ServiceItem> {
    let base = Pattern::for_program(name, Some(publisher));
    if base.is_none() && anchor_dirs.is_empty() {
        return Group::empty();
    }
    let pattern = Pattern::either(base, Pattern::tokens(tokens));
    let anchors = anchor_forms(anchor_dirs);
    let windows = windows_dir.to_lowercase();
    let items = all
        .iter()
        .filter_map(|s| {
            let unquoted = s.path_name.trim_matches('"');
            if !windows.is_empty() && unquoted.to_lowercase().starts_with(&windows) {
                return None;
            }
            let lower = format!(r"{}\", s.path_name.to_lowercase().trim_matches('"'));
            let anchored = !s.path_name.is_empty() && anchors.iter().any(|a| lower.contains(a.as_str()));
            let named = pattern
                .as_ref()
                .is_some_and(|p| p.is_match(&s.name) || p.is_match(&s.display_name) || p.is_match(&s.path_name));
            (anchored || named).then(|| ServiceItem {
                name: s.name.clone(),
                display_name: s.display_name.clone(),
                path_name: s.path_name.clone(),
                confidence: None,
                anchored,
            })
        })
        .collect();
    Group::of(items)
}

/// Every Win32 service, from the Service Control Manager, which is what
/// `Win32_Service` reads: drivers left out, display names resolved by the
/// SCM itself (an `@file.dll,-id` or `@oemN.inf,%Name%;Fallback` reference
/// becomes its text), the path as `QueryServiceConfig` reports it.
#[cfg(windows)]
pub fn list_services() -> Option<Vec<ServiceRecord>> {
    use windows::Win32::System::Services::{
        CloseServiceHandle, ENUM_SERVICE_STATUS_PROCESSW, EnumServicesStatusExW, OpenSCManagerW, OpenServiceW,
        QUERY_SERVICE_CONFIGW, QueryServiceConfigW, SC_ENUM_PROCESS_INFO, SC_MANAGER_ENUMERATE_SERVICE,
        SERVICE_AUTO_START, SERVICE_QUERY_CONFIG, SERVICE_STATE_ALL, SERVICE_WIN32,
    };
    use windows::core::PCWSTR;

    /// A byte buffer aligned for the structs Windows writes into it.
    fn aligned(bytes: usize) -> Vec<u64> {
        vec![0u64; bytes.div_ceil(8) + 1]
    }
    fn as_bytes(buf: &mut [u64]) -> &mut [u8] {
        // SAFETY: a u64 slice is valid as bytes of eight times its length.
        unsafe { std::slice::from_raw_parts_mut(buf.as_mut_ptr().cast::<u8>(), buf.len() * 8) }
    }

    let mut out = Vec::new();
    // SAFETY: every handle is closed below; the buffers are sized from the
    // calls' own answers, aligned, and outlive every pointer read out of them.
    unsafe {
        let scm = OpenSCManagerW(PCWSTR::null(), PCWSTR::null(), SC_MANAGER_ENUMERATE_SERVICE).ok()?;
        let (mut needed, mut returned, mut resume) = (0u32, 0u32, 0u32);
        let _ = EnumServicesStatusExW(
            scm,
            SC_ENUM_PROCESS_INFO,
            SERVICE_WIN32,
            SERVICE_STATE_ALL,
            None,
            &mut needed,
            &mut returned,
            Some(&mut resume),
            PCWSTR::null(),
        );
        let mut buf = aligned(needed as usize + 4096);
        resume = 0;
        let listed = EnumServicesStatusExW(
            scm,
            SC_ENUM_PROCESS_INFO,
            SERVICE_WIN32,
            SERVICE_STATE_ALL,
            Some(as_bytes(&mut buf)),
            &mut needed,
            &mut returned,
            Some(&mut resume),
            PCWSTR::null(),
        )
        .is_ok();
        if listed {
            let entries =
                std::slice::from_raw_parts(buf.as_ptr().cast::<ENUM_SERVICE_STATUS_PROCESSW>(), returned as usize);
            for e in entries {
                let name = e.lpServiceName.to_string().unwrap_or_default();
                let display_name = e.lpDisplayName.to_string().unwrap_or_default();
                let (mut path_name, mut automatic) = (String::new(), false);
                if let Ok(svc) = OpenServiceW(scm, PCWSTR(e.lpServiceName.0), SERVICE_QUERY_CONFIG) {
                    let mut size = 0u32;
                    let _ = QueryServiceConfigW(svc, None, 0, &mut size);
                    let mut cfg = aligned(size as usize + 64);
                    let ptr = cfg.as_mut_ptr().cast::<QUERY_SERVICE_CONFIGW>();
                    if QueryServiceConfigW(svc, Some(ptr), (cfg.len() * 8) as u32, &mut size).is_ok() {
                        path_name = (*ptr).lpBinaryPathName.to_string().unwrap_or_default();
                        automatic = (*ptr).dwStartType == SERVICE_AUTO_START;
                    }
                    let _ = CloseServiceHandle(svc);
                }
                out.push(ServiceRecord { name, display_name, path_name, automatic });
            }
        }
        let _ = CloseServiceHandle(scm);
        listed.then_some(out)
    }
}

#[cfg(not(windows))]
pub fn list_services() -> Option<Vec<ServiceRecord>> {
    None
}
