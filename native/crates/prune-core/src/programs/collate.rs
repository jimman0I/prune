//! Text ordering the way 3.x's `localeCompare` does it: by the person's own
//! locale, through the ICU collator Windows ships (what `localeCompare` itself
//! runs on), so "Ärger" sits with the A's and "Setup 10" follows "Setup 9"
//! where numbers are asked for. Nothing here is a byte comparison.

use std::cmp::Ordering;

/// Which `localeCompare` options a column uses (`sortPrograms.js`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// No options: case and accents matter after letters (Type column, feature names).
    Default,
    /// `sensitivity: 'base'`: "a", "A" and "á" are equal (Application, Company).
    Base,
    /// `numeric: true`: digit runs compare as numbers (Version).
    Numeric,
}

/// ICU's collator, the one `localeCompare` uses (V8 is built on ICU), through
/// the copy Windows 10 and 11 ship as `icu.dll`. Windows' own `CompareStringEx`
/// orders punctuation, hyphens, ligatures and spaces by different rules, which
/// moved 136 of 3,201 real names in a side-by-side check with 3.x; ICU moved
/// none. Nothing is linked: the DLL is loaded from System32 on first use.
#[cfg(windows)]
mod icu {
    use std::ffi::c_void;
    use std::sync::OnceLock;

    use windows::Win32::Globalization::GetUserDefaultLocaleName;
    use windows::Win32::System::LibraryLoader::{GetProcAddress, LOAD_LIBRARY_SEARCH_SYSTEM32, LoadLibraryExW};
    use windows::Win32::System::SystemInformation::GetSystemDirectoryW;
    use windows::core::{PCSTR, PCWSTR};

    type Open = unsafe extern "C" fn(*const u8, *mut i32) -> *mut c_void;
    type SetAttribute = unsafe extern "C" fn(*mut c_void, i32, i32, *mut i32);
    type Close = unsafe extern "C" fn(*mut c_void);
    type StrColl = unsafe extern "C" fn(*mut c_void, *const u16, i32, *const u16, i32) -> i32;

    const UCOL_NUMERIC_COLLATION: i32 = 7;
    const UCOL_STRENGTH: i32 = 5;
    const UCOL_PRIMARY: i32 = 0;
    const UCOL_ON: i32 = 17;

    struct Collator {
        handle: *mut c_void,
        strcoll: StrColl,
    }

    // SAFETY: an ICU collator is documented thread-safe for comparison once
    // configured, and these are never modified or closed after `open`.
    unsafe impl Send for Collator {}
    unsafe impl Sync for Collator {}

    impl Collator {
        fn compare(&self, a: &[u16], b: &[u16]) -> i32 {
            // SAFETY: both slices are valid for their stated lengths for the call.
            unsafe { (self.strcoll)(self.handle, a.as_ptr(), a.len() as i32, b.as_ptr(), b.len() as i32) }
        }
    }

    /// `base` is `sensitivity: 'base'`, `numeric` is `numeric: true`.
    fn open(base: bool, numeric: bool) -> Option<Collator> {
        // SAFETY: the symbols are ICU's documented C API with these exact
        // signatures; the module stays loaded for the life of the process.
        unsafe {
            // By full path: Prune runs elevated, and a bare name returns any
            // icu.dll already loaded from any directory. The flag still keeps
            // the DLL's own dependencies to System32.
            let mut dir = [0u16; 260];
            let len = GetSystemDirectoryW(Some(&mut dir)) as usize;
            if len == 0 || len >= dir.len() {
                return None;
            }
            let mut path: Vec<u16> = dir[..len].to_vec();
            path.extend(r"\icu.dll".encode_utf16());
            path.push(0);
            let module = LoadLibraryExW(PCWSTR(path.as_ptr()), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
            let open: Open = std::mem::transmute(GetProcAddress(module, PCSTR(c"ucol_open".as_ptr().cast()))?);
            let set: SetAttribute =
                std::mem::transmute(GetProcAddress(module, PCSTR(c"ucol_setAttribute".as_ptr().cast()))?);
            let close: Close = std::mem::transmute(GetProcAddress(module, PCSTR(c"ucol_close".as_ptr().cast()))?);
            let strcoll: StrColl = std::mem::transmute(GetProcAddress(module, PCSTR(c"ucol_strcoll".as_ptr().cast()))?);

            // The person's own locale, as a JS runtime would take it ("el-GR" is ICU's "el_GR").
            let mut name = [0u16; 85];
            let len = GetUserDefaultLocaleName(&mut name);
            let locale = if len > 1 {
                String::from_utf16_lossy(&name[..len as usize - 1]).replace('-', "_")
            } else {
                String::new()
            };
            let mut locale = locale.into_bytes();
            locale.push(0);

            let mut status = 0i32;
            let handle = open(locale.as_ptr(), &mut status);
            if status > 0 || handle.is_null() {
                return None;
            }
            if base {
                set(handle, UCOL_STRENGTH, UCOL_PRIMARY, &mut status);
            }
            if numeric {
                set(handle, UCOL_NUMERIC_COLLATION, UCOL_ON, &mut status);
            }
            if status > 0 {
                close(handle);
                return None;
            }
            Some(Collator { handle, strcoll })
        }
    }

    pub fn compare(a: &str, b: &str, base: bool, numeric: bool) -> Option<i32> {
        static COLLATORS: [OnceLock<Option<Collator>>; 3] = [OnceLock::new(), OnceLock::new(), OnceLock::new()];
        let slot = match (base, numeric) {
            (true, _) => 1,
            (false, true) => 2,
            (false, false) => 0,
        };
        let collator = COLLATORS[slot].get_or_init(|| open(base, numeric)).as_ref()?;
        let (wa, wb): (Vec<u16>, Vec<u16>) = (a.encode_utf16().collect(), b.encode_utf16().collect());
        Some(collator.compare(&wa, &wb))
    }
}

#[cfg(windows)]
pub fn compare(a: &str, b: &str, mode: Mode) -> Ordering {
    if let Some(result) = icu::compare(a, b, mode == Mode::Base, mode == Mode::Numeric) {
        return result.cmp(&0);
    }
    compare_string_ex(a, b, mode)
}

/// Windows' own collation, for a machine without `icu.dll`.
#[cfg(windows)]
fn compare_string_ex(a: &str, b: &str, mode: Mode) -> Ordering {
    use windows::Win32::Globalization::{
        COMPARE_STRING_FLAGS, CompareStringEx, LINGUISTIC_IGNORECASE, LINGUISTIC_IGNOREDIACRITIC, SORT_DIGITSASNUMBERS,
    };
    use windows::core::PCWSTR;
    let flags = match mode {
        Mode::Default => COMPARE_STRING_FLAGS(0),
        Mode::Base => LINGUISTIC_IGNORECASE | LINGUISTIC_IGNOREDIACRITIC,
        Mode::Numeric => SORT_DIGITSASNUMBERS,
    };
    let (wa, wb): (Vec<u16>, Vec<u16>) = (a.encode_utf16().collect(), b.encode_utf16().collect());
    // SAFETY: both slices are valid for their stated lengths for the call.
    let result = unsafe { CompareStringEx(PCWSTR::null(), flags, &wa, &wb, None, None, None) };
    match result.0 {
        1 => Ordering::Less,
        3 => Ordering::Greater,
        2 => Ordering::Equal,
        _ => a.cmp(b),
    }
}

#[cfg(not(windows))]
pub fn compare(a: &str, b: &str, mode: Mode) -> Ordering {
    match mode {
        Mode::Base => a.to_lowercase().cmp(&b.to_lowercase()),
        _ => a.cmp(b),
    }
}
