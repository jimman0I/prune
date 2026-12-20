//! Which file a program's Properties sheet opens on (3.x `fileProperties.js`).

use prune_core::programs::model::Program;
use prune_core::programs::properties::{main_executable_with, resolve_properties_target};

fn program(icon: Option<&str>, location: Option<&str>) -> Program {
    Program {
        name: "Acme Studio".into(),
        display_icon: icon.map(str::to_owned),
        install_location: location.map(str::to_owned),
        ..Program::default()
    }
}

fn never(_: &str, _: &str) -> Option<String> {
    None
}

#[test]
fn the_vendors_own_exe_icon_is_the_programs_file() {
    let p = program(Some(r#""C:\Apps\Acme\acme.exe",0"#), Some(r"C:\Apps\Acme"));
    assert_eq!(main_executable_with(&p, |_| true, never).as_deref(), Some(r"C:\Apps\Acme\acme.exe"));
}

#[test]
fn an_uninstaller_or_installer_icon_sends_the_search_to_the_folder() {
    for icon in [r"C:\Apps\Acme\uninstall.exe,0", r"C:\Apps\Acme\unins000.exe", r"C:\Apps\Acme\bin\Setup.exe"] {
        let p = program(Some(icon), Some(r"C:\Apps\Acme"));
        let found = main_executable_with(&p, |_| true, |_, _| Some(r"C:\Apps\Acme\Acme Studio.exe".into()));
        assert_eq!(found.as_deref(), Some(r"C:\Apps\Acme\Acme Studio.exe"), "{icon}");
    }
}

#[test]
fn windows_own_tools_and_missing_files_are_not_the_program() {
    for icon in [r"C:\Windows\System32\shell32.dll,3", r"C:\Windows\System32\msiexec.exe", r"C:\x\rundll32.exe,0"] {
        let p = program(Some(icon), None);
        assert_eq!(main_executable_with(&p, |_| true, never), None, "{icon}");
    }
    // A declared exe that is gone from the disk is not used.
    let p = program(Some(r"C:\Apps\Gone\gone.exe"), None);
    assert_eq!(main_executable_with(&p, |_| false, never), None);
    // An icon that is not an exe (an .ico, a dll) does not count either.
    let p = program(Some(r"C:\Apps\Acme\acme.ico"), None);
    assert_eq!(main_executable_with(&p, |_| true, never), None);
}

#[test]
fn a_folder_search_result_that_is_a_system_tool_or_not_an_exe_is_dropped() {
    let p = program(None, Some(r"C:\Apps\Acme"));
    assert_eq!(main_executable_with(&p, |_| true, |_, _| Some(r"C:\Windows\System32\cmd.exe".into())), None);
    assert_eq!(main_executable_with(&p, |_| true, |_, _| Some(r"C:\Apps\Acme\readme.txt".into())), None);
    // No folder, nothing to search.
    let p = program(None, Some("  "));
    assert_eq!(main_executable_with(&p, |_| true, |_, _| Some(r"C:\a.exe".into())), None);
}

#[test]
fn only_a_full_path_to_a_real_file_may_open_a_properties_sheet() {
    let dir = std::env::temp_dir().join(format!("PruneTest-{:x}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("a.exe");
    std::fs::write(&file, b"x").unwrap();
    let path = file.to_string_lossy().into_owned();
    assert_eq!(resolve_properties_target(&path).as_deref(), Ok(path.as_str()));
    assert_eq!(resolve_properties_target(&format!("  {path}  ")).as_deref(), Ok(path.as_str()));
    assert_eq!(resolve_properties_target(&dir.to_string_lossy()), Err("That is a folder, not a file."));
    assert_eq!(resolve_properties_target(&format!("{path}.missing")), Err("That file is no longer on disk."));
    assert_eq!(resolve_properties_target(""), Err("No file given."));
    assert_eq!(resolve_properties_target("notepad.exe"), Err("Needs the full path to a file."));
    assert_eq!(resolve_properties_target(r"\\.\C:\x"), Err("That is not a file path."));
    assert_eq!(resolve_properties_target("C:\\a\"b.exe"), Err("That is not a file path."));
    assert_eq!(resolve_properties_target("C:\\a\nb.exe"), Err("That is not a file path."));
    assert_eq!(resolve_properties_target(r"\\server"), Err("Needs the full path to a file."));
    let _ = std::fs::remove_dir_all(&dir);
}
