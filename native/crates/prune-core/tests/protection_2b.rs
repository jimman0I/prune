//! The protections 2a deferred: crash artifacts (`crashArtifacts.test.js`),
//! leaving the program being removed out of the others (`otherPrograms`),
//! and canonical paths before any removal decision.
use std::fs;
use std::path::{Path, PathBuf};

use prune_core::leftovers::crash::{crash_artifact_exe, scan_crash_artifacts};
use prune_core::programs::model::Program;
use prune_core::programs::protection::{
    Env, canonical, norm, os_component_refusal, other_programs, permanent_deletion_refusal,
};

fn env() -> Env {
    Env {
        system_root: Some(r"C:\Windows".into()),
        program_data: Some(r"C:\ProgramData".into()),
        local_app_data: Some(r"C:\Users\me\AppData\Local".into()),
        ..Env::default()
    }
}

#[test]
fn reads_the_executable_out_of_a_prefetch_file() {
    assert_eq!(
        crash_artifact_exe(r"C:\Windows\Prefetch\NOTEPAD++.EXE-1A2B3C4D.pf", &env()).as_deref(),
        Some("notepad++")
    );
}

#[test]
fn reads_it_out_of_a_windows_error_reporting_folder_machine_wide_or_per_user() {
    assert_eq!(
        crash_artifact_exe(
            r"C:\ProgramData\Microsoft\Windows\WER\ReportArchive\AppCrash_notepad++.exe_5f3c9a1b2c3d4e5f6a7b8c9d0e1f2a3b4c5d_d5e0e4a2_1f3b2c4d",
            &env()
        )
        .as_deref(),
        Some("notepad++")
    );
    assert_eq!(
        crash_artifact_exe(r"C:\Users\me\AppData\Local\Microsoft\Windows\WER\ReportQueue\AppHang_acme_tool.exe_0123456789abcdef0123_00000000_abcd", &env())
            .as_deref(),
        Some("acme_tool")
    );
}

#[test]
fn reads_it_out_of_a_crash_dump() {
    assert_eq!(
        crash_artifact_exe(r"C:\Users\me\AppData\Local\CrashDumps\notepad++.exe.12345.dmp", &env()).as_deref(),
        Some("notepad++")
    );
}

#[test]
fn recognizes_nothing_else_including_the_folders_themselves() {
    for path in [
        r"C:\Windows\Prefetch",
        r"C:\Windows\Prefetch\Layout.ini",
        r"C:\Windows\Prefetch\ReadyBoot\X-1A2B3C4D.pf",
        r"C:\Windows\System32\NOTEPAD.EXE-1A2B3C4D.pf",
        r"C:\ProgramData\Microsoft\Windows\WER\ReportArchive",
        r"C:\ProgramData\Microsoft\Windows\WER\Temp\AppCrash_x.exe_0123456789abcdef0123_1",
        r"C:\Users\me\AppData\Local\CrashDumps",
        r"C:\Users\me\AppData\Local\CrashDumps\notes.txt",
    ] {
        assert_eq!(crash_artifact_exe(path, &env()), None, "{path}");
    }
}

#[test]
fn os_component_refusal_lets_a_recognized_artifact_through() {
    assert_eq!(os_component_refusal(r"C:\Windows\Prefetch\NOTEPAD++.EXE-1A2B3C4D.pf", &env()), None);
    assert_eq!(
        os_component_refusal(
            r"C:\ProgramData\Microsoft\Windows\WER\ReportArchive\AppCrash_notepad++.exe_5f3c9a1b2c3d4e5f6a7b_d5e0e4a2_1f3b",
            &env()
        ),
        None
    );
}

#[test]
fn os_component_refusal_still_refuses_the_folders_that_hold_them_and_anything_else_nearby() {
    for path in [
        r"C:\Windows\Prefetch",
        r"C:\Windows\Prefetch\Layout.ini",
        r"C:\ProgramData\Microsoft\Windows\WER",
        r"C:\ProgramData\Microsoft\Windows\WER\ReportArchive",
        r"C:\Windows\System32\NOTEPAD.EXE-1A2B3C4D.pf",
    ] {
        assert!(os_component_refusal(path, &env()).is_some(), "{path}");
    }
}

#[test]
fn permanent_deletion_lets_a_prefetch_trace_through_while_still_refusing_windows_itself() {
    let e = env();
    assert_eq!(permanent_deletion_refusal(r"C:\Windows\Prefetch\ZEPHYR.EXE-1A2B3C4D.pf", &e), None);
    assert!(permanent_deletion_refusal(r"C:\Windows\Prefetch", &e).is_some());
    assert!(permanent_deletion_refusal(r"C:\Windows\Prefetch\Layout.ini", &e).is_some());
}

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}
fn scratch(tag: &str) -> Scratch {
    let dir = std::env::temp_dir().join(format!("PruneTest-{tag}-{}-{:x}", std::process::id(), rand_tag()));
    fs::create_dir_all(&dir).unwrap();
    Scratch(dir)
}
fn rand_tag() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
}
fn file(path: &Path, bytes: usize) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, vec![0u8; bytes]).unwrap();
}

fn fake_env(base: &Path) -> Env {
    Env {
        system_root: Some(base.join("Windows").display().to_string()),
        program_data: Some(base.join("ProgramData").display().to_string()),
        local_app_data: Some(base.join("Local").display().to_string()),
        ..Env::default()
    }
}

#[test]
fn finds_the_programs_artifacts_by_executable_name_and_nothing_else() {
    let s = scratch("crash");
    let base = &s.0;
    let e = fake_env(base);
    file(&base.join(r"Windows\Prefetch\ZEPHYR.EXE-1A2B3C4D.pf"), 10);
    file(&base.join(r"Windows\Prefetch\OTHER.EXE-1A2B3C4D.pf"), 10);
    let report = base
        .join(r"ProgramData\Microsoft\Windows\WER\ReportArchive\AppCrash_zephyr.exe_0123456789abcdef0123_00000000_ab");
    file(&report.join("Report.wer"), 20);
    file(&base.join(r"Local\CrashDumps\zephyr.exe.4242.dmp"), 30);
    file(&base.join(r"Local\CrashDumps\other.exe.4242.dmp"), 10);

    let result = scan_crash_artifacts(&|exe: &str| exe.contains("zephyr"), &e);
    assert!(result.ok);
    let mut got: Vec<String> = result.items.iter().map(|i| i.path.clone()).collect();
    got.sort();
    let mut want = vec![
        base.join(r"Local\CrashDumps\zephyr.exe.4242.dmp").display().to_string(),
        report.display().to_string(),
        base.join(r"Windows\Prefetch\ZEPHYR.EXE-1A2B3C4D.pf").display().to_string(),
    ];
    want.sort();
    assert_eq!(got, want);
    assert!(result.items.iter().all(|i| i.size_bytes > 0));
}

#[test]
fn treats_a_folder_it_may_not_read_as_empty_not_a_failure() {
    let s = scratch("crash-missing");
    let mut e = fake_env(&s.0);
    e.system_root = Some(s.0.join("Missing").display().to_string());
    assert!(scan_crash_artifacts(&|_| true, &e).ok);
}

fn program(id: &str, key: Option<&str>) -> Program {
    Program { id: id.into(), name: id.into(), registry_key: key.map(Into::into), ..Program::default() }
}

#[test]
fn other_programs_leave_out_the_program_by_id_or_by_its_own_key() {
    let all = vec![
        program("acme", Some(r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Acme")),
        program("zephyr", Some(r"HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\Zephyr")),
        program("other", None),
    ];
    let ids = |v: Vec<Program>| v.into_iter().map(|p| p.id).collect::<Vec<_>>();
    assert_eq!(ids(other_programs(&all, Some("acme"), None)), vec!["zephyr", "other"]);
    // The key as the registry scan spells it still names the same program.
    assert_eq!(
        ids(other_programs(
            &all,
            None,
            Some(r"HKEY_CURRENT_USER\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Zephyr")
        )),
        vec!["acme", "other"]
    );
    assert_eq!(ids(other_programs(&all, None, None)), vec!["acme", "zephyr", "other"]);
}

#[test]
fn canonical_folds_slashes_dots_and_trailing_dots() {
    let pf = std::env::var("ProgramFiles").unwrap();
    let want = norm(&format!(r"{pf}\Foo"));
    assert_eq!(norm(&canonical(&format!("{}/./Foo/", pf.replace('\\', "/")))), want);
    assert_eq!(norm(&canonical(&format!(r"{pf}\Foo."))), want);
    assert_eq!(norm(&canonical(&format!(r"{pf}\\Foo\\"))), want);
}

#[test]
fn canonical_leaves_what_it_must_not_resolve() {
    // A relative path would resolve against the working folder, and a
    // climbing one is refused by the rules as written: both stay as given.
    assert_eq!(canonical(r"Program Files\Foo"), r"Program Files\Foo");
    assert_eq!(canonical(r"C:\Program Files\Foo\..\.."), r"C:\Program Files\Foo\..\..");
}

#[cfg(windows)]
fn short_name(path: &Path) -> String {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Storage::FileSystem::GetShortPathNameW;
    use windows::core::PCWSTR;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut buf = vec![0u16; 1024];
    let n = unsafe { GetShortPathNameW(PCWSTR(wide.as_ptr()), Some(&mut buf)) } as usize;
    String::from_utf16_lossy(&buf[..n])
}

#[cfg(windows)]
#[test]
fn canonical_expands_short_names() {
    let s = scratch("short");
    let long = s.0.join("Long Folder Name For Prune");
    fs::create_dir_all(&long).unwrap();
    let short = short_name(&long);
    if norm(&short) == norm(&long.display().to_string()) {
        eprintln!("8.3 names are off on this volume; nothing to expand");
        return;
    }
    assert_eq!(norm(&canonical(&short)), norm(&canonical(&long.display().to_string())));
}

#[cfg(windows)]
#[test]
fn refusals_see_through_short_names() {
    let pf = std::env::var("ProgramFiles").unwrap();
    let short = short_name(Path::new(&pf));
    let e = Env::from_env();
    assert!(permanent_deletion_refusal(&canonical(&short), &e).is_some(), "{short}");
}
