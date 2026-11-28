//! Whether each program's own files carry a valid digital signature, and
//! whose (`services/programSignatures.js`).
//!
//! Windows' own check, `WinVerifyTrust`, which hashes the file as well as
//! checking the chain (a binary changed after signing still carries an intact
//! certificate and reads as verified to a reader that only loads the
//! certificate), and which also finds the catalog signatures Windows' own
//! files use. 3.x reached it through `Get-AuthenticodeSignature` at about 15
//! seconds for 130 programs; this calls it in process.
//!
//! Revocation is NOT checked, and no URL is retrieved (`WTD_REVOKE_NONE`,
//! `WTD_CACHE_ONLY_URL_RETRIEVAL`): checking would send a request to a
//! certificate authority for every program on the list, and the only outbound
//! requests Prune makes are the update check and download.
//!
//! Which file: the vendor's DisplayIcon when it is an executable, then the
//! program's main executable in its folder, then its uninstaller, which is
//! still the vendor's code. Never a launcher's (a steam:// uninstall would
//! report Valve for every game) and never Windows' own tools (msiexec,
//! rundll32), which would report Microsoft for every MSI on the machine.

use std::collections::HashMap;

use super::model::{Program, SigStatus, Signature};
use super::paths::{icon_source_for, parse_uninstaller_path};
use super::versions::find_main_executable;

/// `\windows\system32` and `\windows\syswow64`, or msiexec/rundll32/cmd by name.
pub fn is_system_tool(path: &str) -> bool {
    // 3.x's pattern looks for backslashes only, so a forward-slash path is not matched there either.
    let lower = path.to_lowercase();
    if lower.contains("\\windows\\system32\\") || lower.contains("\\windows\\syswow64\\") {
        return true;
    }
    let file = lower.rsplit('\\').next().unwrap_or("");
    matches!(file, "msiexec.exe" | "rundll32.exe" | "cmd.exe")
}

fn has_url_scheme(text: &str) -> bool {
    let is_scheme_at = |s: &str| {
        s.find("://").is_some_and(|at| {
            let scheme = &s[..at];
            scheme.starts_with(|c: char| c.is_ascii_alphabetic())
                && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
        })
    };
    is_scheme_at(text) || text.split_whitespace().any(is_scheme_at)
}

/// The file whose signature stands for this program, or `None`.
pub fn signature_file_for(program: &Program, find_executable: &dyn Fn(&str, &str) -> Option<String>) -> Option<String> {
    let is_exe = |p: &str| p.to_lowercase().ends_with(".exe");
    if let Some(declared) = icon_source_for(program).filter(|d| is_exe(&d.path) && !is_system_tool(&d.path)) {
        return Some(declared.path);
    }
    if let Some(location) = program.install_location.as_deref().filter(|l| !l.is_empty())
        && let Some(exe) = find_executable(location, &program.name).filter(|e| is_exe(e) && !is_system_tool(e))
    {
        return Some(exe);
    }
    let uninstall = program.uninstall_string.as_deref().filter(|u| !has_url_scheme(u))?;
    parse_uninstaller_path(uninstall).executable.filter(|e| !is_system_tool(e))
}

/// Windows' answer as the three words the list uses, by the table of Windows
/// PowerShell 5.1's `Get-AuthenticodeSignature` (read off its own
/// `Signature(string, uint)` constructor): 0 is Valid, no signature is
/// Unsigned, and a hash mismatch, a bad message or an explicit distrust is the
/// red-badge Broken. Every other code (an untrusted root or chain, a format
/// Windows cannot sign, an error reading the file) is no answer, and the row
/// says nothing rather than guess.
pub fn status_from_trust_result(hresult: i32) -> Option<SigStatus> {
    const TRUST_E_NOSIGNATURE: i32 = 0x800B_0100_u32 as i32;
    const TRUST_E_BAD_DIGEST: i32 = 0x8009_6010_u32 as i32;
    const CRYPT_E_BAD_MSG: i32 = 0x8009_200D_u32 as i32;
    const TRUST_E_EXPLICIT_DISTRUST: i32 = 0x800B_0111_u32 as i32;
    match hresult {
        0 => Some(SigStatus::Valid),
        TRUST_E_NOSIGNATURE => Some(SigStatus::Unsigned),
        TRUST_E_BAD_DIGEST | CRYPT_E_BAD_MSG | TRUST_E_EXPLICIT_DISTRUST => Some(SigStatus::Broken),
        _ => None,
    }
}

#[cfg(windows)]
mod win {
    use std::ffi::c_void;

    use windows::Win32::Foundation::{CloseHandle, GENERIC_READ, HANDLE, HWND};
    use windows::Win32::Security::Cryptography::Catalog::{
        CATALOG_INFO, CryptCATAdminAcquireContext2, CryptCATAdminCalcHashFromFileHandle2,
        CryptCATAdminEnumCatalogFromHash, CryptCATAdminReleaseCatalogContext, CryptCATAdminReleaseContext,
        CryptCATCatalogInfoFromContext,
    };
    use windows::Win32::Security::Cryptography::{CERT_CONTEXT, CERT_NAME_ATTR_TYPE, CertGetNameStringW};
    use windows::Win32::Security::WinTrust::{
        WINTRUST_CATALOG_INFO, WINTRUST_DATA, WINTRUST_DATA_0, WINTRUST_FILE_INFO, WTD_CACHE_ONLY_URL_RETRIEVAL,
        WTD_CHOICE_CATALOG, WTD_CHOICE_FILE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY,
        WTD_UI_NONE, WTHelperGetProvCertFromChain, WTHelperGetProvSignerFromChain, WTHelperProvDataFromStateData,
        WinVerifyTrust,
    };
    use windows::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_NORMAL, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    };
    use windows::core::{GUID, HSTRING, PCSTR, PCWSTR};

    use super::{SigStatus, Signature, status_from_trust_result};

    /// `WINTRUST_ACTION_GENERIC_VERIFY_V2`.
    const GENERIC_VERIFY_V2: GUID = GUID::from_u128(0x00aac56b_cd44_11d0_8cc2_00c04fc295ee);

    /// `DRIVER_ACTION_VERIFY`: the policy for catalogs in Windows' own catalog
    /// database, which trusts a catalog only when Windows or its hardware
    /// program signed it. PowerShell 5.1 gives the same answers (measured).
    const DRIVER_VERIFY: GUID = GUID::from_u128(0xf750e6c3_38ee_11d1_85e5_00c04fc295ee);

    /// The signer's common name, else its organization.
    unsafe fn signer_name(state: HANDLE) -> Option<String> {
        // SAFETY: `state` is a live WinVerifyTrust state handle; every pointer
        // returned is owned by that state and used before it is closed.
        unsafe {
            let provider = WTHelperProvDataFromStateData(state);
            if provider.is_null() {
                return None;
            }
            let signer = WTHelperGetProvSignerFromChain(provider, 0, false, 0);
            if signer.is_null() {
                return None;
            }
            let cert = WTHelperGetProvCertFromChain(signer, 0);
            if cert.is_null() || (*cert).pCert.is_null() {
                return None;
            }
            let context: *const CERT_CONTEXT = (*cert).pCert;
            for oid in [PCSTR(c"2.5.4.3".as_ptr().cast()), PCSTR(c"2.5.4.10".as_ptr().cast())] {
                let mut buf = [0u16; 512];
                let len =
                    CertGetNameStringW(context, CERT_NAME_ATTR_TYPE, 0, Some(oid.0.cast::<c_void>()), Some(&mut buf));
                if len > 1 {
                    return Some(String::from_utf16_lossy(&buf[..len as usize - 1]));
                }
            }
            None
        }
    }

    fn verify_embedded(path: &HSTRING) -> (i32, Option<String>) {
        let mut file = WINTRUST_FILE_INFO {
            cbStruct: size_of::<WINTRUST_FILE_INFO>() as u32,
            pcwszFilePath: PCWSTR(path.as_ptr()),
            ..Default::default()
        };
        let mut data = WINTRUST_DATA {
            cbStruct: size_of::<WINTRUST_DATA>() as u32,
            dwUIChoice: WTD_UI_NONE,
            fdwRevocationChecks: WTD_REVOKE_NONE,
            dwUnionChoice: WTD_CHOICE_FILE,
            Anonymous: WINTRUST_DATA_0 { pFile: &mut file },
            dwStateAction: WTD_STATEACTION_VERIFY,
            dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL,
            ..Default::default()
        };
        let mut action = GENERIC_VERIFY_V2;
        // SAFETY: `file` and `data` outlive both calls; the state opened by VERIFY is closed.
        unsafe {
            let result = WinVerifyTrust(HWND(-1isize as *mut c_void), &mut action, (&raw mut data).cast());
            let signer = signer_name(data.hWVTStateData);
            data.dwStateAction = WTD_STATEACTION_CLOSE;
            WinVerifyTrust(HWND(-1isize as *mut c_void), &mut action, (&raw mut data).cast());
            (result, signer)
        }
    }

    /// Windows' own files are signed in a catalog, not in themselves: find the
    /// catalog that lists this file's hash (`algorithm` names the hash, as
    /// PowerShell 5.1 asks for SHA256 and then SHA1) and verify against it.
    fn verify_catalog(path: &HSTRING, algorithm: &HSTRING) -> Option<(i32, Option<String>)> {
        // SAFETY: handles and the catalog context are released on every path;
        // buffers are sized by the calls that fill them.
        unsafe {
            let file = CreateFileW(
                path,
                GENERIC_READ.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
                None,
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                None,
            )
            .ok()?;
            let result = (|| {
                let mut admin = 0isize;
                CryptCATAdminAcquireContext2(&mut admin, None, algorithm, None, None).ok()?;
                let outcome = (|| {
                    let mut len = 0u32;
                    let _ = CryptCATAdminCalcHashFromFileHandle2(admin, file, &mut len, None, None);
                    let mut hash = vec![0u8; len as usize];
                    if CryptCATAdminCalcHashFromFileHandle2(admin, file, &mut len, Some(hash.as_mut_ptr()), None)
                        .is_err()
                    {
                        return None;
                    }
                    // Every catalog that lists the hash, in turn: the first may be one
                    // that does not verify while a later one does. Enumerating with the
                    // previous context releases it; the last one is released here.
                    let tag = HSTRING::from(hash.iter().map(|b| format!("{b:02X}")).collect::<String>());
                    let mut previous = 0isize;
                    let mut first_answer = None;
                    loop {
                        let catalog = CryptCATAdminEnumCatalogFromHash(admin, &hash, None, Some(&mut previous));
                        if catalog == 0 {
                            previous = 0;
                            break;
                        }
                        previous = catalog;
                        let mut info =
                            CATALOG_INFO { cbStruct: size_of::<CATALOG_INFO>() as u32, ..Default::default() };
                        if CryptCATCatalogInfoFromContext(catalog, &mut info, 0).is_err() {
                            continue;
                        }
                        let mut member = WINTRUST_CATALOG_INFO {
                            cbStruct: size_of::<WINTRUST_CATALOG_INFO>() as u32,
                            pcwszCatalogFilePath: PCWSTR(info.wszCatalogFile.as_ptr()),
                            pcwszMemberTag: PCWSTR(tag.as_ptr()),
                            pcwszMemberFilePath: PCWSTR(path.as_ptr()),
                            hMemberFile: file,
                            pbCalculatedFileHash: hash.as_mut_ptr(),
                            cbCalculatedFileHash: len,
                            hCatAdmin: admin,
                            ..Default::default()
                        };
                        let mut data = WINTRUST_DATA {
                            cbStruct: size_of::<WINTRUST_DATA>() as u32,
                            dwUIChoice: WTD_UI_NONE,
                            fdwRevocationChecks: WTD_REVOKE_NONE,
                            dwUnionChoice: WTD_CHOICE_CATALOG,
                            Anonymous: WINTRUST_DATA_0 { pCatalog: &mut member },
                            dwStateAction: WTD_STATEACTION_VERIFY,
                            dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL,
                            ..Default::default()
                        };
                        let mut action = DRIVER_VERIFY;
                        let r = WinVerifyTrust(HWND(-1isize as *mut c_void), &mut action, (&raw mut data).cast());
                        let signer = signer_name(data.hWVTStateData);
                        data.dwStateAction = WTD_STATEACTION_CLOSE;
                        WinVerifyTrust(HWND(-1isize as *mut c_void), &mut action, (&raw mut data).cast());
                        if r == 0 {
                            first_answer = Some((r, signer));
                            break;
                        }
                        first_answer.get_or_insert((r, signer));
                    }
                    if previous != 0 {
                        let _ = CryptCATAdminReleaseCatalogContext(admin, previous, 0);
                    }
                    first_answer
                })();
                let _ = CryptCATAdminReleaseContext(admin, 0);
                outcome
            })();
            let _ = CloseHandle(file);
            result
        }
    }

    /// PowerShell 5.1's order, measured: the catalog first (SHA256, then SHA1),
    /// whose answer stands when it is valid, so a file signed both ways names
    /// the catalog's signer; otherwise the signature inside the file.
    pub fn verify(path: &str) -> Option<Signature> {
        let wide = HSTRING::from(path);
        let catalog = [HSTRING::from("SHA256"), HSTRING::from("SHA1")]
            .iter()
            .find_map(|algorithm| verify_catalog(&wide, algorithm));
        let (result, signer) = match catalog {
            Some((0, signer)) => (0, signer),
            _ => verify_embedded(&wide),
        };
        let status = status_from_trust_result(result)?;
        // 3.x names the signer of every signed file, a broken one included, and of no unsigned one.
        Some(Signature { status, signer: (status != SigStatus::Unsigned).then(|| signer.unwrap_or_default()) })
    }
}

/// The signature check for one file, or `None` when Windows gave no answer.
#[cfg(windows)]
pub fn check_file(path: &str) -> Option<Signature> {
    win::verify(path)
}

#[cfg(not(windows))]
pub fn check_file(_: &str) -> Option<Signature> {
    None
}

/// A file's identity for remembering its answer: path, size and modification
/// time. A program update rewrites its executable, and that is exactly when
/// the answer can change.
fn file_key(path: &str) -> Option<String> {
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_nanos();
    Some(format!("{}|{}|{modified}", path.to_lowercase(), meta.len()))
}

/// `{ programId: Signature }`. A program with no file to ask about, or one
/// Windows gave no answer for, is absent. `remembered` carries answers between
/// calls in one session: only answers are kept (as in 3.x), so a file Windows
/// could not answer for this time, a sharing violation say, is asked again.
pub fn resolve_signatures(
    programs: &[Program],
    remembered: &mut HashMap<String, Signature>,
) -> HashMap<String, Signature> {
    resolve_signatures_with(programs, remembered, &find_main_executable, &check_file)
}

/// `resolve_signatures` with the two lookups it makes passed in, so a test can
/// count the questions asked without signing real files.
pub fn resolve_signatures_with(
    programs: &[Program],
    remembered: &mut HashMap<String, Signature>,
    find_executable: &(dyn Fn(&str, &str) -> Option<String> + Sync),
    check: &(dyn Fn(&str) -> Option<Signature> + Sync),
) -> HashMap<String, Signature> {
    let mut file_of: HashMap<&str, String> = HashMap::new();
    for program in programs {
        if let Some(file) = signature_file_for(program, find_executable) {
            file_of.insert(&program.id, file);
        }
    }
    let mut keys: HashMap<String, String> = HashMap::new();
    for file in file_of.values() {
        if let Some(key) = file_key(file) {
            keys.insert(file.clone(), key);
        }
    }
    let mut missing: Vec<&String> = keys.iter().filter(|(_, k)| !remembered.contains_key(*k)).map(|(f, _)| f).collect();
    missing.sort();
    // WinVerifyTrust hashes every file it checks: spread across four threads.
    let answers = {
        use std::sync::Mutex;
        use std::sync::atomic::{AtomicUsize, Ordering};
        let next = AtomicUsize::new(0);
        let out = Mutex::new(Vec::new());
        std::thread::scope(|scope| {
            for _ in 0..missing.len().clamp(1, 4) {
                scope.spawn(|| {
                    while let Some(file) = missing.get(next.fetch_add(1, Ordering::Relaxed)) {
                        if let Some(answer) = check(file)
                            && let Ok(mut out) = out.lock()
                        {
                            out.push(((*file).clone(), answer));
                        }
                    }
                });
            }
        });
        out.into_inner().unwrap_or_default()
    };
    for (file, answer) in answers {
        if let Some(key) = keys.get(&file) {
            remembered.insert(key.clone(), answer);
        }
    }
    file_of
        .into_iter()
        .filter_map(|(id, file)| Some((id.to_owned(), remembered.get(keys.get(&file)?)?.clone())))
        .collect()
}
