//! A small read-only wrapper over the registry calls the Applications list
//! needs. Every function answers `None` or an empty list on failure: a key
//! that is missing or refused is an ordinary outcome here, never an error.

#![cfg(windows)]

use windows::Win32::Foundation::{ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_NO_MORE_ITEMS, FILETIME};
use windows::Win32::System::Environment::ExpandEnvironmentStringsW;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, HKEY_USERS, KEY_READ, KEY_WOW64_64KEY, KEY_WRITE, REG_BINARY,
    REG_DWORD, REG_EXPAND_SZ, REG_MULTI_SZ, REG_OPTION_NON_VOLATILE, REG_QWORD, REG_SZ, REG_VALUE_TYPE, RegCloseKey,
    RegCreateKeyExW, RegDeleteValueW, RegEnumKeyExW, RegEnumValueW, RegLoadAppKeyW, RegOpenKeyExW, RegQueryInfoKeyW,
    RegQueryValueExW, RegSetValueExW,
};
use windows::core::{HSTRING, PWSTR};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Root {
    LocalMachine,
    CurrentUser,
    Users,
}

/// A registry value as PowerShell's `Get-ItemProperty` would hand it over:
/// `REG_EXPAND_SZ` already expanded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Str(String),
    Dword(u32),
    Qword(u64),
    MultiStr(Vec<String>),
    Binary(Vec<u8>),
    Other,
}

impl Value {
    /// The value as PowerShell's `[string]` cast renders .NET's
    /// `RegistryKey.GetValue`: a string as is, a number in decimal, a
    /// multi-string joined by spaces (`$OFS`), bytes as their type name.
    pub fn ps_text(&self) -> String {
        match self {
            Value::Str(s) => s.clone(),
            Value::Dword(n) => n.to_string(),
            Value::Qword(n) => n.to_string(),
            Value::MultiStr(items) => items.join(" "),
            Value::Binary(_) => "System.Byte[]".to_owned(),
            Value::Other => String::new(),
        }
    }
}

pub struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        // SAFETY: the handle was opened by `open` and is closed once.
        unsafe {
            let _ = RegCloseKey(self.0);
        }
    }
}

fn utf16_to_string(buf: &[u16]) -> String {
    let end = buf.iter().position(|c| *c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

/// `%NAME%` references expanded; the text itself when it cannot be.
pub fn expand_env(text: &str) -> String {
    let wide = HSTRING::from(text);
    // SAFETY: `wide` is a valid NUL-terminated string for both calls.
    unsafe {
        let needed = ExpandEnvironmentStringsW(&wide, None);
        if needed == 0 {
            return text.to_owned();
        }
        let mut out = vec![0u16; needed as usize];
        let written = ExpandEnvironmentStringsW(&wide, Some(&mut out));
        if written == 0 { text.to_owned() } else { utf16_to_string(&out) }
    }
}

impl Key {
    /// Opens `path` under `root` for reading, in the 64-bit view (a
    /// `WOW6432Node` key is a real key in that view, which is how 3.x's
    /// 64-bit PowerShell reads it).
    pub fn open(root: Root, path: &str) -> Option<Key> {
        let base = match root {
            Root::LocalMachine => HKEY_LOCAL_MACHINE,
            Root::CurrentUser => HKEY_CURRENT_USER,
            Root::Users => HKEY_USERS,
        };
        let mut handle = HKEY::default();
        // SAFETY: `handle` outlives the call; the path is a valid wide string.
        let status =
            unsafe { RegOpenKeyExW(base, &HSTRING::from(path), None, KEY_READ | KEY_WOW64_64KEY, &mut handle) };
        status.is_ok().then_some(Key(handle))
    }

    /// A registry file opened as a hive of this process alone
    /// (`RegLoadAppKey`): never under `HKEY_USERS`, gone when the handle
    /// closes or the process ends, so nothing can be left mounted. It wants a
    /// file it may write beside (its journals), so it is given a COPY.
    pub fn load_app_hive(path: &str) -> Option<Key> {
        let mut handle = HKEY::default();
        // SAFETY: `handle` outlives the call; the path is a valid wide string.
        let status = unsafe { RegLoadAppKeyW(&HSTRING::from(path), &mut handle, KEY_READ.0, 0, None) };
        status.is_ok().then_some(Key(handle))
    }

    /// Opens `path` for writing, made if it is not there.
    pub fn create(root: Root, path: &str) -> Result<Key, String> {
        let base = match root {
            Root::LocalMachine => HKEY_LOCAL_MACHINE,
            Root::CurrentUser => HKEY_CURRENT_USER,
            Root::Users => HKEY_USERS,
        };
        let mut handle = HKEY::default();
        // SAFETY: `handle` outlives the call; the path is a valid wide string.
        let status = unsafe {
            RegCreateKeyExW(
                base,
                &HSTRING::from(path),
                None,
                None,
                REG_OPTION_NON_VOLATILE,
                KEY_READ | KEY_WRITE | KEY_WOW64_64KEY,
                None,
                &mut handle,
                None,
            )
        };
        status.ok().map_err(|e| e.message())?;
        Ok(Key(handle))
    }

    fn set(&self, name: &str, kind: REG_VALUE_TYPE, data: &[u8]) -> Result<(), String> {
        // SAFETY: the data slice is valid for the call.
        unsafe { RegSetValueExW(self.0, &HSTRING::from(name), None, kind, Some(data)) }.ok().map_err(|e| e.message())
    }

    pub fn set_string(&self, name: &str, text: &str) -> Result<(), String> {
        let wide: Vec<u8> = text.encode_utf16().chain(std::iter::once(0)).flat_map(u16::to_le_bytes).collect();
        self.set(name, REG_SZ, &wide)
    }

    pub fn set_dword(&self, name: &str, number: u32) -> Result<(), String> {
        self.set(name, REG_DWORD, &number.to_le_bytes())
    }

    pub fn set_qword(&self, name: &str, number: u64) -> Result<(), String> {
        self.set(name, REG_QWORD, &number.to_le_bytes())
    }

    /// Takes the value away; one that is already gone is no error.
    pub fn delete_value(&self, name: &str) -> Result<(), String> {
        // SAFETY: the handle is open for writing and the name is a wide string.
        let status = unsafe { RegDeleteValueW(self.0, &HSTRING::from(name)) };
        if status == ERROR_FILE_NOT_FOUND {
            return Ok(());
        }
        status.ok().map_err(|e| e.message())
    }

    pub fn set_binary(&self, name: &str, bytes: &[u8]) -> Result<(), String> {
        self.set(name, REG_BINARY, bytes)
    }

    pub fn open_sub(&self, path: &str) -> Option<Key> {
        let mut handle = HKEY::default();
        // SAFETY: as in `open`.
        let status =
            unsafe { RegOpenKeyExW(self.0, &HSTRING::from(path), None, KEY_READ | KEY_WOW64_64KEY, &mut handle) };
        status.is_ok().then_some(Key(handle))
    }

    /// Subkey names, in the order Windows enumerates them (sorted, case-insensitive).
    pub fn subkey_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        for index in 0.. {
            let mut buf = [0u16; 256];
            let mut len = buf.len() as u32;
            // SAFETY: `buf` and `len` describe the same writable buffer.
            let status = unsafe {
                RegEnumKeyExW(self.0, index, Some(PWSTR(buf.as_mut_ptr())), &mut len, None, None, None, None)
            };
            if status == ERROR_NO_MORE_ITEMS || status.is_err() && status != ERROR_MORE_DATA {
                break;
            }
            if status.is_ok() {
                names.push(String::from_utf16_lossy(&buf[..len as usize]));
            }
        }
        names
    }

    pub fn value_names(&self) -> Vec<String> {
        let mut names = Vec::new();
        for index in 0.. {
            let mut buf = vec![0u16; 16384];
            let mut len = buf.len() as u32;
            // SAFETY: as in `subkey_names`.
            let status = unsafe {
                RegEnumValueW(self.0, index, Some(PWSTR(buf.as_mut_ptr())), &mut len, None, None, None, None)
            };
            if status == ERROR_NO_MORE_ITEMS {
                break;
            }
            if status.is_ok() {
                names.push(String::from_utf16_lossy(&buf[..len as usize]));
            } else if status != ERROR_MORE_DATA {
                break;
            }
        }
        names
    }

    pub fn value(&self, name: &str) -> Option<Value> {
        let wide = HSTRING::from(name);
        let mut kind = REG_VALUE_TYPE(0);
        let mut len = 0u32;
        // SAFETY: the first call only asks for the size and type.
        let status = unsafe { RegQueryValueExW(self.0, &wide, None, Some(&mut kind), None, Some(&mut len)) };
        if status.is_err() && status != ERROR_MORE_DATA {
            return None;
        }
        let mut data = vec![0u8; len as usize + 2];
        // SAFETY: `data` holds at least `len` bytes.
        let status =
            unsafe { RegQueryValueExW(self.0, &wide, None, Some(&mut kind), Some(data.as_mut_ptr()), Some(&mut len)) };
        if status.is_err() {
            return None;
        }
        data.truncate(len as usize);
        Some(match kind {
            k if k == REG_SZ || k == REG_EXPAND_SZ => {
                let wide: Vec<u16> = data.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).collect();
                let text = utf16_to_string(&wide);
                Value::Str(if k == REG_EXPAND_SZ { expand_env(&text) } else { text })
            }
            k if k == REG_DWORD && data.len() >= 4 => Value::Dword(u32::from_le_bytes(data[..4].try_into().ok()?)),
            k if k == REG_QWORD && data.len() >= 8 => Value::Qword(u64::from_le_bytes(data[..8].try_into().ok()?)),
            k if k == REG_MULTI_SZ => {
                let wide: Vec<u16> = data.as_chunks::<2>().0.iter().map(|b| u16::from_le_bytes(*b)).collect();
                // .NET stops at the first empty string (the list's terminator).
                let items =
                    wide.split(|c| *c == 0).take_while(|s| !s.is_empty()).map(String::from_utf16_lossy).collect();
                Value::MultiStr(items)
            }
            k if k == REG_BINARY => Value::Binary(data),
            _ => Value::Other,
        })
    }

    /// A string value, or `None` when it is absent or not a string.
    pub fn string(&self, name: &str) -> Option<String> {
        match self.value(name)? {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    /// The key's last write time as a FILETIME tick count (100 ns since 1601).
    pub fn last_write(&self) -> Option<u64> {
        let mut ft = FILETIME::default();
        // SAFETY: only the last-write out parameter is requested.
        let status = unsafe {
            RegQueryInfoKeyW(self.0, None, None, None, None, None, None, None, None, None, None, Some(&mut ft))
        };
        status.is_ok().then(|| (u64::from(ft.dwHighDateTime) << 32) | u64::from(ft.dwLowDateTime))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Registry::RegDeleteKeyW;

    /// A scratch key under HKCU, removed when dropped.
    struct Scratch(String);

    impl Scratch {
        fn new(tag: &str) -> Scratch {
            let path = format!(r"Software\PruneTest-{}-{tag}", std::process::id());
            let mut handle = HKEY::default();
            // SAFETY: `handle` outlives the call; the path is a valid wide string.
            unsafe {
                RegCreateKeyExW(
                    HKEY_CURRENT_USER,
                    &HSTRING::from(path.as_str()),
                    None,
                    None,
                    REG_OPTION_NON_VOLATILE,
                    KEY_WRITE,
                    None,
                    &mut handle,
                    None,
                )
                .ok()
                .unwrap();
                let _ = RegCloseKey(handle);
            }
            Scratch(path)
        }

        fn set(&self, name: &str, kind: REG_VALUE_TYPE, data: &[u8]) {
            let mut handle = HKEY::default();
            // SAFETY: as in `new`; the data slice is valid for the call.
            unsafe {
                RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(self.0.as_str()), None, KEY_WRITE, &mut handle)
                    .ok()
                    .unwrap();
                RegSetValueExW(handle, &HSTRING::from(name), None, kind, Some(data)).ok().unwrap();
                let _ = RegCloseKey(handle);
            }
        }

        fn open(&self) -> Key {
            Key::open(Root::CurrentUser, &self.0).expect("the scratch key opens")
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            // SAFETY: the path is a valid wide string.
            unsafe {
                let _ = RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(self.0.as_str()));
            }
        }
    }

    fn wide(text: &str) -> Vec<u8> {
        text.encode_utf16().chain(std::iter::once(0)).flat_map(u16::to_le_bytes).collect()
    }

    #[test]
    fn a_string_with_an_embedded_nul_reads_as_the_text_before_it() {
        let scratch = Scratch::new("nul");
        // Roblox's DisplayName: "Roblox Player for <user>", NUL, then a space.
        scratch.set("DisplayName", REG_SZ, &wide("Roblox Player for jim\0 "));
        assert_eq!(scratch.open().string("DisplayName").as_deref(), Some("Roblox Player for jim"));
    }

    #[test]
    fn values_read_by_type_and_a_missing_one_is_none() {
        let scratch = Scratch::new("types");
        scratch.set("Size", REG_DWORD, &7u32.to_le_bytes());
        scratch.set("Big", REG_QWORD, &9u64.to_le_bytes());
        scratch.set("Text", REG_SZ, &wide("hello"));
        let key = scratch.open();
        assert_eq!(key.value("Size"), Some(Value::Dword(7)));
        assert_eq!(key.value("Big"), Some(Value::Qword(9)));
        assert_eq!(key.string("Text").as_deref(), Some("hello"));
        assert_eq!(key.string("Size"), None, "a DWORD is not a string");
        assert_eq!(key.value("Nope"), None);
        assert!(key.last_write().is_some());
        let mut names = key.value_names();
        names.sort();
        assert_eq!(names, ["Big", "Size", "Text"]);
    }

    #[test]
    fn a_missing_key_is_none_not_an_error() {
        assert!(Key::open(Root::CurrentUser, r"Software\Prune-does-not-exist-4f1c").is_none());
    }

    #[test]
    fn environment_references_expand_and_plain_text_is_unchanged() {
        assert_eq!(expand_env("no references"), "no references");
        assert!(!expand_env("%SystemRoot%").contains('%'));
    }
}
