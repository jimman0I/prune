//! The Deep Clean registry and shell actions (3.x `cleanerActions/winreg.js` and
//! `shell.js`). Each test makes its own throwaway key under `HKCU\Software`, and
//! they run one at a time: `reg.exe` and the registry fail now and then when many
//! tests use them at once (see `removal_quarantine.rs`).
#![cfg(windows)]

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};

use prune_core::clean::actions::shell::{self, ShellTarget};
use prune_core::clean::actions::winreg::{RegTarget, execute_all, scan_present};
use prune_core::leftovers::registry::is_protected_key;
use prune_core::removal::quarantine::Store;
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_READ, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey, RegCreateKeyExW,
    RegDeleteTreeW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW,
};
use windows::core::HSTRING;

static REGISTRY: Mutex<()> = Mutex::new(());

struct Fixture {
    /// `Software\PruneTest-<hex>`, relative to HKCU.
    sub: String,
    dir: PathBuf,
    _one_at_a_time: MutexGuard<'static, ()>,
}

impl Fixture {
    fn new() -> Fixture {
        let guard = REGISTRY.lock().unwrap_or_else(|p| p.into_inner());
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let sub = format!(r"Software\PruneTest-w-{:x}-{nanos:x}", std::process::id());
        let dir = std::env::temp_dir().join(format!("PruneTest-w-{}-{nanos:x}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = Fixture { sub, dir, _one_at_a_time: guard };
        f.set("", "Marker", "test-value");
        f
    }
    /// The key as a rule writes it.
    fn key(&self, below: &str) -> String {
        if below.is_empty() { format!(r"HKCU\{}", self.sub) } else { format!(r"HKCU\{}\{below}", self.sub) }
    }
    fn set(&self, below: &str, name: &str, data: &str) {
        let sub = if below.is_empty() { self.sub.clone() } else { format!(r"{}\{below}", self.sub) };
        let mut h = HKEY::default();
        // SAFETY: valid strings; the handle is closed below.
        unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                &HSTRING::from(sub),
                None,
                None,
                REG_OPTION_NON_VOLATILE,
                KEY_WRITE,
                None,
                &mut h,
                None,
            )
            .ok()
            .unwrap();
            let bytes: Vec<u8> = data.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
            RegSetValueExW(h, &HSTRING::from(name), None, REG_SZ, Some(&bytes)).ok().unwrap();
            let _ = RegCloseKey(h);
        }
    }
    fn exists(&self, below: &str) -> bool {
        self.open(below, |_| true).unwrap_or(false)
    }
    fn has_value(&self, below: &str, name: &str) -> bool {
        self.open(below, |h| {
            // SAFETY: an open key and a NUL-terminated name.
            unsafe { RegQueryValueExW(h, &HSTRING::from(name), None, None, None, None).is_ok() }
        })
        .unwrap_or(false)
    }
    fn open<T>(&self, below: &str, f: impl FnOnce(HKEY) -> T) -> Option<T> {
        let sub = if below.is_empty() { self.sub.clone() } else { format!(r"{}\{below}", self.sub) };
        let mut h = HKEY::default();
        // SAFETY: as above.
        unsafe {
            RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(sub), None, KEY_READ, &mut h).is_ok().then(|| {
                let out = f(h);
                let _ = RegCloseKey(h);
                out
            })
        }
    }
    fn store(&self) -> Store {
        Store { root: self.dir.join("quarantine"), stats: self.dir.join("stats.json") }
    }
    fn batches(&self) -> Vec<PathBuf> {
        std::fs::read_dir(self.dir.join("quarantine"))
            .map(|d| d.flatten().map(|e| e.path()).collect())
            .unwrap_or_default()
    }
}

impl Drop for Fixture {
    fn drop(&mut self) {
        // SAFETY: deletes only this test's own key.
        unsafe {
            let _ = RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(self.sub.as_str()));
            let _ =
                windows::Win32::System::Registry::RegDeleteKeyW(HKEY_CURRENT_USER, &HSTRING::from(self.sub.as_str()));
        }
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn t(key: &str) -> RegTarget {
    RegTarget { key: key.to_owned(), value: None }
}

fn tv(key: &str, value: &str) -> RegTarget {
    RegTarget { key: key.to_owned(), value: Some(value.to_owned()) }
}

fn has_reg_file(batch: &str) -> bool {
    std::fs::read_dir(batch).unwrap().flatten().any(|e| e.file_name().to_string_lossy().ends_with(".reg"))
}

// ------------------------------------------------------------- winreg scan

#[test]
fn reports_present_for_a_key_that_exists() {
    let f = Fixture::new();
    assert!(scan_present(&f.key(""), None));
}

#[test]
fn reports_absent_for_a_key_that_does_not_exist() {
    let f = Fixture::new();
    assert!(!scan_present(&format!("{}-does-not-exist", f.key("")), None));
}

#[test]
fn scan_reports_a_single_value_present_or_absent() {
    let f = Fixture::new();
    assert!(scan_present(&f.key(""), Some("Marker")));
    assert!(scan_present(&f.key(""), Some("MARKER")), "value names are case-insensitive");
    assert!(!scan_present(&f.key(""), Some("Nope")));
    assert!(!scan_present(&format!("{}-missing", f.key("")), Some("Marker")));
}

#[test]
fn scan_gives_the_same_answers_for_keys_and_values_without_spawning_anything() {
    let f = Fixture::new();
    assert!(scan_present(&f.key(""), None));
    assert!(!scan_present(&format!("{}-missing", f.key("")), None));
    // Another spelling of the hive, as 3.x's rules and PowerShell write it.
    assert!(scan_present(&format!(r"HKEY_CURRENT_USER\{}", f.sub), None));
    assert!(scan_present(&format!(r"HKCU:\{}", f.sub), None));
}

#[test]
fn a_path_that_is_not_a_registry_key_is_absent_never_an_error() {
    assert!(!scan_present("", None));
    assert!(!scan_present(r"C:\Windows", None));
    assert!(!scan_present("HKCU", None));
}

// ----------------------------------------------------------- winreg execute

#[test]
fn deletes_a_real_key_and_reports_one_removed() {
    let f = Fixture::new();
    let store = f.store();
    let result = execute_all(&[t(&f.key(""))], "Test Rule", &store);
    assert_eq!(result.registry_keys_removed, 1);
    assert!(!f.exists(""));
    assert_eq!((result.freed_bytes, result.moved_bytes), (0, 0));
}

#[test]
fn is_quarantined_not_permanently_gone_the_reg_backup_exists_in_the_batch() {
    let f = Fixture::new();
    let store = f.store();
    let result = execute_all(&[t(&f.key(""))], "Test Rule", &store);
    let batch = result.quarantine_batch.expect("a batch");
    assert!(has_reg_file(&batch));
}

#[test]
fn reports_zero_for_a_key_that_is_already_absent_without_erroring() {
    let f = Fixture::new();
    let store = f.store();
    let result = execute_all(&[t(&format!("{}-does-not-exist", f.key("")))], "Test Rule", &store);
    assert_eq!(result.registry_keys_removed, 0);
    assert_eq!(result.freed_bytes, 0);
    assert!(result.skipped.is_empty());
}

#[test]
fn refuses_a_protected_key_the_same_guard_quarantine_already_enforces() {
    // Depth under 3 segments is always protected: `HKCU\Software` alone is
    // exactly that case. Asserted first, so a regression in the guard fails this
    // test before it could delete anything real.
    assert!(is_protected_key(r"HKCU\Software"), "the guard this test relies on");
    let f = Fixture::new();
    let store = f.store();
    let result = execute_all(&[t(r"HKCU\Software")], "Test Rule", &store);
    assert_eq!(result.registry_keys_removed, 0);
    assert_eq!(result.skipped.len(), 1);
    assert_eq!(result.skipped[0].path, r"HKCU\Software");
    assert_eq!(result.skipped[0].reason, "protected or could not be removed");
    assert!(f.exists(""), "and this test's own key was not touched");
}

// ---------------------------------------------------- winreg value targeting

#[test]
fn removes_only_the_named_value_quarantined() {
    let f = Fixture::new();
    f.set("", "Other", "keep");
    let store = f.store();
    let result = execute_all(&[tv(&f.key(""), "Marker")], "Test Rule", &store);
    assert_eq!(result.registry_keys_removed, 1);
    assert!(!f.has_value("", "Marker"));
    assert!(f.has_value("", "Other"));
    assert!(has_reg_file(&result.quarantine_batch.expect("a batch")));
}

// ---------------------------------------------------------- winreg executeAll

#[test]
fn removes_every_present_target_through_one_quarantine_batch() {
    let f = Fixture::new();
    f.set("A", "x", "1");
    f.set("B", "x", "1");
    let store = f.store();
    let result = execute_all(
        &[t(&f.key("A")), t(&f.key("B")), tv(&f.key(""), "Marker"), t(&f.key("Missing"))],
        "Test Rule",
        &store,
    );
    assert_eq!(result.registry_keys_removed, 3);
    assert_eq!(f.batches().len(), 1, "one Quarantine entry per rule, like a delete action's files");
    let manifest: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(Path::new(&result.quarantine_batch.unwrap()).join("manifest.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(manifest["registryKeys"].as_array().unwrap().len(), 3);
    assert_eq!(manifest["programName"], "Deep Clean: Test Rule");
}

#[test]
fn reports_zero_and_creates_no_batch_when_nothing_is_present() {
    let f = Fixture::new();
    let store = f.store();
    let result = execute_all(&[t(&f.key("Missing")), tv(&f.key(""), "Nope")], "Test Rule", &store);
    assert_eq!(result.registry_keys_removed, 0);
    assert!(result.skipped.is_empty() && result.quarantine_batch.is_none());
    assert!(f.batches().is_empty());
}

// ------------------------------------------------- overlapping targets

#[test]
fn parent_then_child_whole_keys_is_one_removal_nothing_skipped() {
    let f = Fixture::new();
    f.set("A", "x", "1");
    f.set(r"A\B", "x", "1");
    let store = f.store();
    let result = execute_all(&[t(&f.key("A")), t(&f.key(r"A\B"))], "Test Rule", &store);
    assert_eq!(result.registry_keys_removed, 1);
    assert!(result.skipped.is_empty());
}

#[test]
fn child_then_parent_whole_keys_is_one_removal_nothing_skipped() {
    let f = Fixture::new();
    f.set("A", "x", "1");
    f.set(r"A\B", "x", "1");
    let store = f.store();
    let result = execute_all(&[t(&f.key(r"A\B")), t(&f.key("A"))], "Test Rule", &store);
    assert_eq!(result.registry_keys_removed, 1);
    assert!(result.skipped.is_empty());
}

#[test]
fn a_target_listed_twice_in_any_case_is_removed_once() {
    let f = Fixture::new();
    let store = f.store();
    let result = execute_all(&[t(&f.key("")), t(&f.key("").to_uppercase())], "Test Rule", &store);
    assert_eq!(result.registry_keys_removed, 1);
    assert!(result.skipped.is_empty());
}

#[test]
fn a_value_under_a_subkey_of_a_whole_key_target_is_dropped_too() {
    let f = Fixture::new();
    f.set("A", "x", "1");
    f.set(r"A\B", "x", "1");
    let store = f.store();
    let result = execute_all(&[tv(&f.key(r"A\B"), "x"), t(&f.key("A"))], "Test Rule", &store);
    assert_eq!(result.registry_keys_removed, 1);
    assert!(result.skipped.is_empty());
}

#[test]
fn a_value_in_a_key_that_is_itself_removed_whole_is_dropped_too() {
    // 3.x drops targets *below* a whole-key target but not a value in that very
    // key, so the value's own export would run after its key was gone and be
    // misreported as "protected or could not be removed".
    let f = Fixture::new();
    f.set("A", "x", "1");
    let store = f.store();
    let result = execute_all(&[t(&f.key("A")), tv(&f.key("A"), "x")], "Test Rule", &store);
    assert_eq!(result.registry_keys_removed, 1);
    assert!(result.skipped.is_empty(), "{:?}", result.skipped);
    // And the other way round.
    f.set("C", "x", "1");
    let result = execute_all(&[tv(&f.key("C"), "x"), t(&f.key("C"))], "Test Rule", &store);
    assert_eq!(result.registry_keys_removed, 1);
    assert!(result.skipped.is_empty(), "{:?}", result.skipped);
}

#[test]
fn a_value_in_a_key_that_is_not_itself_a_whole_key_target_is_kept() {
    let f = Fixture::new();
    f.set("A", "x", "1");
    let store = f.store();
    let result = execute_all(&[tv(&f.key("A"), "x")], "Test Rule", &store);
    assert_eq!(result.registry_keys_removed, 1);
}

#[test]
fn a_protected_target_lands_in_skipped_with_its_path_while_a_real_key_is_still_removed() {
    // Depth 2, and not an ancestor of the scratch key.
    assert!(is_protected_key(r"HKCU\Environment"), "the guard this test relies on");
    let f = Fixture::new();
    f.set("A", "x", "1");
    let store = f.store();
    let result = execute_all(&[t(r"HKCU\Environment"), t(&f.key("A"))], "Test Rule", &store);
    assert_eq!(result.registry_keys_removed, 1);
    assert_eq!(result.skipped.len(), 1);
    assert_eq!(result.skipped[0].path, r"HKCU\Environment");
    assert!(f.exists("") && !f.exists("A"));
}

// ---------------------------------------------------------------- the shell action

#[test]
fn runs_a_command_and_says_so() {
    let result = shell::execute(&ShellTarget { command: "hostname" });
    assert!(result.ran_command);
    assert!(result.error.is_none(), "{:?}", result.error);
    assert_eq!((result.freed_bytes, result.moved_bytes), (0, 0));
    assert!(result.skipped.is_empty());
}

#[test]
fn a_command_that_fails_is_an_error_on_the_result_not_a_throw() {
    // `ipconfig` with an option it does not have exits with a failure code.
    let result = shell::execute(&ShellTarget { command: "ipconfig /PruneTestNotAnOption" });
    assert!(result.ran_command);
    let error = result.error.expect("a failure is reported");
    assert!(error.starts_with("Command failed: ipconfig /PruneTestNotAnOption"), "{error}");
}

#[test]
fn a_program_that_is_not_there_is_an_error_too() {
    let result = shell::execute(&ShellTarget { command: "prune-test-no-such-program --x" });
    assert!(result.ran_command);
    assert!(result.error.is_some());
}

#[test]
fn a_command_that_names_a_path_is_refused_only_a_windows_program_by_name_is_run() {
    // 3.x hands the first word to the operating system's own lookup (the working
    // folder, then PATH). A rule's command is always the name of a program
    // Windows ships, so 4.0 starts it by full path under System32 and refuses
    // anything that names a path, which no lookup order can redirect.
    let dir = std::env::temp_dir().join(format!("PruneTest-shell-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let result = shell::execute(&ShellTarget { command: &format!(r"{}\cmd.exe /c echo hi", dir.display()) });
    assert!(result.ran_command);
    assert!(result.error.as_deref().unwrap_or("").contains("not a Windows program"), "{:?}", result.error);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_command_with_no_text_is_an_error_not_a_panic() {
    let result = shell::execute(&ShellTarget { command: "" });
    assert!(result.error.is_some());
}
