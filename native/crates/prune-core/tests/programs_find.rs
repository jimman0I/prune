//! From a dropped program file or shortcut to the installed program it
//! belongs to (3.x `programFinder.test.js`).

use prune_core::programs::find::{
    Found, Unresolved, Via, find_program_for_file, resolve_shortcut_target, validate_program_file_path,
};
use prune_core::programs::model::Program;
use prune_core::programs::protection::Env;

fn env() -> Env {
    Env {
        system_root: Some(r"C:\Windows".into()),
        system_drive: Some("C:".into()),
        program_files: Some(r"C:\Program Files".into()),
        program_files_x86: Some(r"C:\Program Files (x86)".into()),
        program_data: Some(r"C:\ProgramData".into()),
        local_app_data: Some(r"C:\Users\u\AppData\Local".into()),
        app_data: Some(r"C:\Users\u\AppData\Roaming".into()),
        ..Env::default()
    }
}

fn programs() -> Vec<Program> {
    vec![
        Program {
            id: "a".into(),
            name: "Acme".into(),
            install_location: Some(r"C:\Program Files\Acme".into()),
            ..Program::default()
        },
        Program {
            id: "b".into(),
            name: "Acme Tools".into(),
            install_location: Some(r"C:\Program Files\Acme\Tools".into()),
            ..Program::default()
        },
    ]
}

fn look(path: &str, target: Option<&str>) -> Result<Found, &'static str> {
    let target = target.map(str::to_owned);
    find_program_for_file(path, &programs(), &env(), |_| true, move |_| target.clone())
}

#[test]
fn only_a_drive_path_to_an_exe_or_lnk_may_be_looked_up() {
    assert_eq!(validate_program_file_path(r"C:\x\a.exe"), None);
    assert_eq!(validate_program_file_path(r"D:\x\A.LNK"), None);
    for bad in [
        "a.exe",
        r"\\server\share\a.exe",
        r"C:\x\..\a.exe",
        r"C:\x\a?.exe",
        "C:\\x\\a\n.exe",
        r"C:\x\a:stream.exe",
        r"C:\x\a.txt",
        "",
    ] {
        assert!(validate_program_file_path(bad).is_some(), "{bad:?}");
    }
    let long = format!(r"C:\{}.exe", "a".repeat(5000));
    assert!(validate_program_file_path(&long).is_some());
    assert!(look("a.exe", None).is_err());
}

#[test]
fn a_program_file_in_an_installed_programs_folder_is_matched_to_the_deepest_owner() {
    assert_eq!(
        look(r"C:\Program Files\Acme\acme.exe", None),
        Ok(Found::Matched { exe: r"C:\Program Files\Acme\acme.exe".into(), via: Via::Program, program: 0 })
    );
    assert_eq!(
        look(r"c:\program files\acme\tools\t.exe", None),
        Ok(Found::Matched { exe: r"c:\program files\acme\tools\t.exe".into(), via: Via::Program, program: 1 })
    );
}

#[test]
fn a_shortcut_is_followed_to_its_program() {
    let found = look(r"C:\Users\u\Desktop\Acme.lnk", Some(r"C:\Program Files\Acme\acme.exe")).unwrap();
    assert_eq!(found, Found::Matched { exe: r"C:\Program Files\Acme\acme.exe".into(), via: Via::Shortcut, program: 0 });
}

#[test]
fn a_shortcut_that_points_nowhere_useful_says_why() {
    let unresolved = |target: Option<&str>| look(r"C:\u\x.lnk", target);
    assert_eq!(unresolved(None), Ok(Found::Unresolved(Unresolved::NoTarget)));
    assert_eq!(unresolved(Some("   ")), Ok(Found::Unresolved(Unresolved::NoTarget)));
    for target in [
        r"C:\Users\u\Documents",
        r"C:\x\readme.txt",
        r"\\nas\share\a.exe",
        "%ProgramFiles%\\a.exe",
        "https://a.example/a.exe",
    ] {
        assert_eq!(unresolved(Some(target)), Ok(Found::Unresolved(Unresolved::NotProgram)), "{target}");
    }
}

#[test]
fn a_file_that_is_gone_is_missing_and_nothing_is_looked_up() {
    let found = find_program_for_file(r"C:\x\a.exe", &programs(), &env(), |_| false, |_| panic!("not read"));
    assert_eq!(found, Ok(Found::Unresolved(Unresolved::Missing)));
}

#[test]
fn windows_own_files_are_never_offered() {
    assert_eq!(
        look(r"C:\Windows\System32\notepad.exe", None),
        Ok(Found::Windows { exe: r"C:\Windows\System32\notepad.exe".into(), via: Via::Program })
    );
    // Through a shortcut too.
    assert_eq!(
        look(r"C:\u\Notepad.lnk", Some(r"C:\Windows\notepad.exe")),
        Ok(Found::Windows { exe: r"C:\Windows\notepad.exe".into(), via: Via::Shortcut })
    );
    // A component outside the Windows folder that nothing claims.
    assert!(matches!(look(r"C:\Program Files\WindowsApps\X_1\x.exe", None), Ok(Found::Windows { .. })));
}

#[test]
fn a_file_no_program_owns_offers_forced_uninstall_with_its_name_and_folder() {
    assert_eq!(
        look(r"C:\Games\Old Game\Game.exe", None),
        Ok(Found::Unmatched {
            exe: r"C:\Games\Old Game\Game.exe".into(),
            via: Via::Program,
            name: "Game".into(),
            folder: r"C:\Games\Old Game".into()
        })
    );
    // The name loses only a trailing .exe, not one in the middle.
    let found = look(r"C:\Tools\a.exe.exe", None).unwrap();
    assert!(matches!(found, Found::Unmatched { ref name, .. } if name == "a.exe"));
}

/// Read-only: the Start Menu's shortcuts are real, and at least one of them
/// points at a program on a drive.
#[cfg(windows)]
#[test]
fn a_real_shortcut_is_read_for_its_target() {
    let root = std::path::PathBuf::from(std::env::var("ProgramData").unwrap_or_default())
        .join(r"Microsoft\Windows\Start Menu\Programs");
    let mut stack = vec![root];
    let mut seen = 0;
    let mut resolved = Vec::new();
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x.eq_ignore_ascii_case("lnk")) && seen < 60 {
                seen += 1;
                if let Some(t) = resolve_shortcut_target(&p.to_string_lossy()) {
                    resolved.push(t);
                }
            }
        }
    }
    if seen == 0 {
        return;
    }
    assert!(resolved.iter().any(|t| t.to_lowercase().ends_with(".exe") && t.as_bytes()[1] == b':'), "{resolved:?}");
    // A file that is not a shortcut has no target.
    assert_eq!(resolve_shortcut_target(r"C:\Windows\notepad.exe"), None);
}
