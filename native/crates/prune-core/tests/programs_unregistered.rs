//! "Not registered" folders, the path protection they rest on, and the
//! running-program match, ported from 3.x's unregisteredFolders.test.js,
//! leftoverProtection.test.js and runningPrograms.test.js.

use std::collections::{HashMap, HashSet};

use prune_core::programs::model::{Program, Source};
use prune_core::programs::protection::*;
use prune_core::programs::running::*;
use prune_core::programs::unregistered::*;

fn env() -> Env {
    Env {
        system_root: Some(r"C:\Windows".into()),
        system_drive: Some("C:".into()),
        program_files: Some(r"C:\Program Files".into()),
        program_files_x86: Some(r"C:\Program Files (x86)".into()),
        program_data: Some(r"C:\ProgramData".into()),
        local_app_data: Some(r"C:\Users\u\AppData\Local".into()),
        app_data: Some(r"C:\Users\u\AppData\Roaming".into()),
        quarantine_root: Some(r"C:\Users\u\AppData\Roaming\Prune\quarantine".into()),
        ..Env::default()
    }
}

#[test]
fn windows_and_the_microsoft_container_are_never_a_leftover() {
    let e = env();
    for (path, why) in [
        (r"C:\Windows\System32", "That is Windows itself."),
        (r"C:\Program Files\WindowsApps\X", "That belongs to Windows."),
        (r"C:\Program Files\Common Files\Microsoft Shared", "That is shared by many programs and by Windows."),
        (r"C:\Users\u\AppData\Local\Microsoft", "That folder holds data for every Microsoft program on this machine."),
        (r"C:\Users\u\AppData\Roaming\Microsoft\Crypto", "That belongs to Windows."),
        ("relative\\path", "Only a full path can be a leftover."),
    ] {
        assert_eq!(os_component_refusal(path, &e), Some(why), "{path}");
    }
    // A Microsoft PRODUCT is exactly what an uninstall of it leaves behind.
    assert_eq!(os_component_refusal(r"C:\Program Files\Microsoft Office", &e), None);
    assert_eq!(os_component_refusal(r"C:\Users\u\AppData\Local\Microsoft\VSCode", &e), None);
    assert_eq!(os_component_refusal(r"C:\Windows Kits\10", &e), Some("That belongs to Windows.").filter(|_| false));
}

#[test]
fn a_command_line_anchors_on_the_programs_own_folder() {
    let e = env();
    let anchor = |c: &str| anchor_root_from_command(c, &e);
    // Below a programs root: the first folder under it, not the deeper one.
    assert_eq!(
        anchor(r#""C:\Program Files\Vendor\App\bin\uninstall.exe" /S"#).as_deref(),
        Some(r"C:\Program Files\Vendor")
    );
    assert_eq!(
        anchor(r"C:\Program Files (x86)\Foo\unins000.exe /SILENT").as_deref(),
        Some(r"C:\Program Files (x86)\Foo")
    );
    assert_eq!(
        anchor(r"C:\Users\u\AppData\Local\Programs\Thing\app.exe,0").as_deref(),
        Some(r"C:\Users\u\AppData\Local\Programs\Thing")
    );
    // Anywhere else: the file's own folder.
    assert_eq!(anchor(r"D:\Games\Thing\u.exe -x").as_deref(), Some(r"D:\Games\Thing"));
    // Nothing a program owns.
    for none in [
        r"C:\Windows\System32\msiexec.exe /X{A}",
        r"C:\u.exe",
        r"C:\Program Files\Common Files\x\y.exe",
        r"C:\ProgramData\Package Cache\{g}\setup.exe",
        "winget uninstall",
        "",
        r"C:\Program Files\Microsoft\x.exe",
    ] {
        assert_eq!(anchor(none), None, "{none:?}");
    }
}

#[test]
fn a_folder_holding_or_inside_another_installed_program_is_refused() {
    let e = env();
    let installed = Program {
        id: "p".into(),
        name: "Vendor App".into(),
        install_location: Some(r"C:\Program Files\Vendor".into()),
        ..Program::default()
    };
    let fps = build_footprints(&[installed], &e);
    assert_eq!(
        footprint_refusal(r"C:\Program Files\Vendor", &fps, false).as_deref(),
        Some("That is where Vendor App is installed.")
    );
    assert!(footprint_refusal(r"C:\Program Files", &fps, false).is_some(), "a folder CONTAINING it");
    assert_eq!(
        footprint_refusal(r"C:\Program Files\Vendor\Sub", &fps, false).as_deref(),
        Some("That is inside the folder Vendor App is installed in.")
    );
    assert_eq!(
        footprint_refusal(r"C:\Program Files\Vendor\Sub", &fps, true),
        None,
        "certain excuses 'inside', never 'is'"
    );
    assert_eq!(footprint_refusal(r"C:\Program Files\Other", &fps, false), None);
}

#[test]
fn permanent_deletion_refuses_what_holds_everyones_but_not_one_programs_own() {
    let e = env();
    assert_eq!(permanent_deletion_refusal(r"C:\Program Files\OldTool", &e), None);
    for (path, why) in [
        (r"C:\Program Files", "That is where every installed program lives."),
        (r"C:\Program Files\Common Files", "Common Files is shared by many programs."),
        (r"C:\ProgramData", "That folder holds data for every program on this machine."),
        (r"C:\Users", "That is every user account on this machine."),
        (r"C:\Users\u", "That is a whole user profile."),
        (r"C:\Users\u\Documents", "That is one of your profile's own folders, not a program's."),
        (r"C:\Users\u\AppData\Roaming\Prune\quarantine\b1", "That holds Prune's own quarantine."),
        (r"C:\Users\u\AppData\Roaming\Prune", "That holds Prune's own quarantine."),
        (r"C:\Windows", "That is Windows itself."),
        (r"C:\", "That is a whole drive."),
        (r"C:\a\..\b", "Paths that climb out of themselves are refused."),
        ("a\\b", "Only a full path can be removed."),
    ] {
        assert_eq!(permanent_deletion_refusal(path, &e), Some(why), "{path}");
    }
}

#[test]
fn product_tokens_keep_distinctive_words_only() {
    assert_eq!(product_tokens(&["Adobe Photoshop 2026", "Adobe Inc."]), ["adobe", "photoshop"]);
    // "Team" from "Notepad++ Team" once matched Adobe's "Team Projects Local Hub".
    assert_eq!(product_tokens(&["Notepad++", "Notepad++ Team"]), ["notepad++"]);
    assert!(product_tokens(&["Microsoft Windows Runtime"]).is_empty());
}

fn program(name: &str, publisher: &str, location: &str) -> Program {
    Program {
        id: name.into(),
        name: name.into(),
        publisher: publisher.into(),
        install_location: Some(location.into()),
        ..Program::default()
    }
}

#[test]
fn which_folders_are_offered_as_not_registered() {
    let e = env();
    let programs = vec![program("MuMuPlayer", "Netease", r"C:\Program Files\MuMuPlayer")];
    let footprints = build_footprints(&programs, &e);
    let in_use = in_use_folders(&[r#""C:\Program Files\DriverThing\svc.exe" -k"#.to_owned(), "winget".to_owned()], &e);
    let msi = msi_top_folders(&[r"C:\Program Files\Python314\".to_owned(), r"C:\Windows\x\".to_owned()], &e);
    let ctx = Context { footprints: &footprints, in_use: &in_use, msi_folders: &msi, programs: &programs, env: &e };
    let reason = |d: &str| unregistered_reason(d, &ctx);

    assert_eq!(reason(r"C:\Program Files\OldTool"), None);
    assert_eq!(
        reason(r"C:\Program Files\Common Files").as_deref(),
        Some("That folder is shared by many programs or by Windows.")
    );
    assert!(reason(r"C:\Program Files\MuMuPlayer").unwrap().contains("MuMuPlayer"));
    assert!(reason(r"C:\Program Files\DriverThing").unwrap().starts_with("Something running"));
    assert!(reason(r"C:\Program Files\Python314").unwrap().starts_with("Windows Installer tracks"));
    // A shared leading run of four letters, or a distinctive word.
    assert_eq!(reason(r"C:\Program Files\MuMuVMMVbox").as_deref(), Some("That folder looks like part of MuMuPlayer."));
}

#[test]
fn services_drivers_and_run_values_are_anchored_to_their_top_folder() {
    let e = env();
    let used = in_use_folders(
        &[
            r"C:\Program Files\Realtek\Audio\HDA\RtkAudUService64.exe".to_owned(),
            r"C:\Windows\system32\svchost.exe -k x".to_owned(),
        ],
        &e,
    );
    assert_eq!(used, HashSet::from([r"c:\program files\realtek".to_owned()]));
}

fn proc(name: &str, path: &str) -> ProcessInfo {
    ProcessInfo { name: name.into(), path: path.into(), id: 0 }
}

#[test]
fn a_process_belongs_to_the_longest_folder_it_runs_from() {
    // Warframe runs from inside Steam's folder: it must not read as "Steam is running".
    let owners = vec![
        ("steam".to_owned(), r"C:\Games\Steam".to_owned()),
        ("warframe".to_owned(), r"C:\Games\Steam\steamapps\common\Warframe".to_owned()),
        ("app".to_owned(), r"C:\Apps\App".to_owned()),
    ];
    let procs = [
        proc("Warframe.x64", r"C:\Games\Steam\steamapps\common\Warframe\Warframe.x64.exe"),
        proc("steam", r"C:\Games\Steam\steam.exe"),
        proc("brave", r"C:\Apps\App\brave.exe"),
        proc("brave", r"c:/apps/app/brave.exe"),
        proc("other", r"C:\Apps\App2\other.exe"),
    ];
    let running = match_running_programs(&procs, &owners);
    assert_eq!(running["warframe"], Running { count: 1, names: vec!["Warframe.x64".into()] });
    assert_eq!(running["steam"].count, 1);
    // Thirty processes of one name are one name.
    assert_eq!(running["app"], Running { count: 2, names: vec!["brave".into()] });
    // "C:\Apps\App2" is not inside "C:\Apps\App".
    assert_eq!(running.len(), 3);
}

#[test]
fn owner_folders_use_a_shared_uninstaller_folder_only_when_it_is_one_programs() {
    let steam = Program {
        id: "Steam".into(),
        name: "Steam".into(),
        uninstall_string: Some(r#""C:\Games\Steam\uninstall.exe""#.into()),
        ..Program::default()
    };
    let a = Program {
        id: "a".into(),
        name: "A".into(),
        uninstall_string: Some(r#""C:\Ubi\Launcher\u.exe""#.into()),
        ..Program::default()
    };
    let b = Program {
        id: "b".into(),
        name: "B".into(),
        uninstall_string: Some(r#""C:\Ubi\Launcher\u.exe""#.into()),
        ..Program::default()
    };
    let store = Program {
        id: "store:x".into(),
        name: "X".into(),
        source: Source::Store,
        install_location: Some(r"C:\Program Files\WindowsApps\X".into()),
        ..Program::default()
    };
    let owners = owner_folders(&[steam, a, b, store], &HashMap::new());
    let ids: Vec<&str> = owners.iter().map(|(i, _)| i.as_str()).collect();
    assert_eq!(ids, ["Steam", "store:x"], "the two sharing a folder have none");
}

// ---- 3.x parity details pinned beyond the ported tests ----

#[test]
fn doubled_separators_cannot_walk_past_a_rule() {
    // 3.x collapses runs of separators before comparing; a plain lower-casing does not.
    let e = env();
    assert_eq!(os_component_refusal(r"C:\\Windows\System32", &e), Some("That is Windows itself."));
    assert_eq!(
        os_component_refusal(r"C:\Program Files\\Common Files\\Microsoft Shared", &e),
        Some("That is shared by many programs and by Windows.")
    );
    assert_eq!(permanent_deletion_refusal(r"C:\\Windows", &e), Some("That is Windows itself."));
    assert_eq!(
        permanent_deletion_refusal(r"C:\\Program Files\\", &e),
        Some("That is where every installed program lives.")
    );
    assert_eq!(permanent_deletion_refusal(r"C://Users//u", &e), Some("That is a whole user profile."));
    assert_eq!(
        permanent_deletion_refusal(r"C:\Users\u\\Documents", &e),
        Some("That is one of your profile's own folders, not a program's.")
    );
    assert!(is_at_or_under(r"C:\\A//B", r"c:\a"));
    assert!(!is_at_or_under(r"C:\AppData", r"C:\App"));
}

#[test]
fn windows_is_found_even_when_the_environment_does_not_name_it() {
    let bare = Env::default();
    assert_eq!(permanent_deletion_refusal(r"C:\Windows\x", &bare), Some("That is Windows itself."));
    assert_eq!(os_component_refusal(r"C:\Windows\x", &bare), Some("That is Windows itself."));
    assert_eq!(anchor_root_from_command(r"C:\Windows\system32\a.exe", &bare), None);
    // The programs roots fall back to the system drive's too.
    assert_eq!(
        anchor_root_from_command(r"C:\Program Files\Foo\a.exe", &bare).as_deref(),
        Some(r"C:\Program Files\Foo")
    );
}

#[test]
fn a_share_needs_exactly_two_separators_and_a_name() {
    let e = env();
    assert_eq!(permanent_deletion_refusal(r"\\\x", &e), Some("Only a full path can be removed."));
    assert_eq!(permanent_deletion_refusal(r"\\", &e), Some("Only a full path can be removed."));
    assert_eq!(permanent_deletion_refusal(r"\\server\share\Thing", &e), None);
    assert_eq!(permanent_deletion_refusal("//server/share/Thing", &e), None);
    assert_eq!(permanent_deletion_refusal("", &e), Some("That is not a path."));
    assert_eq!(permanent_deletion_refusal("  ", &e), Some("That is not a path."));
    assert_eq!(
        permanent_deletion_refusal(r"C:\Program Files\a..b", &e),
        Some("Paths that climb out of themselves are refused.")
    );
    // Only a drive LETTER is a whole drive.
    assert_eq!(permanent_deletion_refusal(r"Z:\", &e), Some("That is a whole drive."));
}

#[test]
fn the_quarantine_is_protected_wherever_it_lives() {
    let e = env();
    assert_eq!(
        permanent_deletion_refusal(r"C:\Users\u\AppData\Local\Prune\quarantine\b2", &e),
        Some("That holds Prune's own quarantine.")
    );
    assert_eq!(
        permanent_deletion_refusal(r"C:\Users\u\AppData\Local\Prune", &e),
        Some("That holds Prune's own quarantine."),
        "a folder holding it is refused too"
    );
    assert_eq!(
        permanent_deletion_refusal(r"C:\Users\u\AppData\Roaming\Prune\quarantine", &e),
        Some("That holds Prune's own quarantine.")
    );
}

#[test]
fn windows_kits_is_a_windows_name_only_for_anchoring() {
    let e = env();
    // 3.x's anchor tests ^windows( |$) on its own, with no "kits" exception...
    assert_eq!(anchor_root_from_command(r"C:\Program Files (x86)\Windows Kits\10\bin\x.exe", &e), None);
    assert_eq!(anchor_root_from_command(r"C:\Program Files\Windows Foo\x.exe", &e), None);
    assert_eq!(
        anchor_root_from_command(r"C:\Program Files\Windowsfoo\x.exe", &e).as_deref(),
        Some(r"C:\Program Files\Windowsfoo")
    );
    // ...while the path rules call it a product, not the operating system.
    assert_eq!(os_component_refusal(r"C:\Program Files (x86)\Windows Kits\10", &e), None);
    assert_eq!(os_component_refusal(r"C:\Program Files\Windows Defender", &e), Some("That belongs to Windows."));
}

#[test]
fn an_anchor_is_the_first_folder_by_components() {
    let e = env();
    // 3.x slices by string length, finds an empty name after a doubled separator and anchors nothing;
    // nothing anchored is nothing protected, so the stricter reading anchors the folder.
    assert_eq!(
        anchor_root_from_command(r"C:\Program Files\\Foo\bin\x.exe", &e).as_deref(),
        Some(r"C:\Program Files\Foo")
    );
    assert_eq!(anchor_root_from_command(r"c:\PROGRAM FILES\Foo\x.exe", &e).as_deref(), Some(r"C:\Program Files\Foo"));
    assert_eq!(
        anchor_root_from_command(r"C:\Program Files\Foo/bin/x.exe", &e).as_deref(),
        Some(r"C:\Program Files\Foo")
    );
    // A quoted path with an icon index, and the command text around a bare one.
    assert_eq!(anchor_root_from_command(r#""D:\Tools\T\t.exe",-101"#, &e).as_deref(), Some(r"D:\Tools\T"));
    assert_eq!(anchor_root_from_command(r"D:\Tools\T\t.exe,0", &e).as_deref(), Some(r"D:\Tools\T"));
    assert_eq!(anchor_root_from_command(r"D:\Tools\T\t.exe/S", &e), None, "an extension must end the word");
    assert_eq!(anchor_root_from_command(r#""""#, &e), None);
    // A non-ASCII letter whose lower case is a different length must not move a slice.
    assert_eq!(
        anchor_root_from_command("D:\\Tools\\\u{212A}elvin\\k.exe", &e).as_deref(),
        Some("D:\\Tools\\\u{212A}elvin")
    );
}

#[test]
fn footprints_of_one_program_are_deduplicated_and_named() {
    let e = env();
    let p = Program {
        id: "id".into(),
        install_location: Some(r#" "C:\Program Files\Vendor\" "#.into()),
        display_icon: Some(r"C:\Program Files\Vendor\app.exe,0".into()),
        uninstall_string: Some(r#""C:\Program Files\Vendor\unins000.exe" /S"#.into()),
        ..Program::default()
    };
    assert_eq!(footprints_of(&p, &e), [r"C:\Program Files\Vendor"]);
    // No name: the id; neither: still a name for the refusal to give.
    assert_eq!(build_footprints(std::slice::from_ref(&p), &e)[0].program, "id");
    let nameless = Program { install_location: Some(r"C:\X\Y".into()), ..Program::default() };
    assert_eq!(build_footprints(&[nameless], &e)[0].program, "another program");
    assert_eq!(
        footprints_of(&Program { install_location: Some("relative".into()), ..Program::default() }, &e),
        Vec::<String>::new()
    );
}

#[test]
fn msi_folders_are_found_under_every_root_not_only_the_first() {
    let e = env();
    let folders = [
        r"C:\Program Files (x86)\Common Thing\".to_owned(),
        r"C:\Users\u\AppData\Local\Programs\Tool\sub\".to_owned(),
        r"C:\Program Files".to_owned(),
        r"D:\Elsewhere\Z\".to_owned(),
    ];
    let found = msi_top_folders(&folders, &e);
    assert_eq!(
        found,
        HashSet::from([
            r"c:\program files (x86)\common thing".to_owned(),
            r"c:\users\u\appdata\local\programs\tool".to_owned()
        ])
    );
}

#[test]
fn a_folder_is_judged_by_each_of_3xs_rules_in_3xs_order() {
    let e = env();
    let programs = vec![program("Adobe Photoshop", "Adobe Inc.", r"C:\Program Files\Adobe\Adobe Photoshop")];
    let footprints = build_footprints(&programs, &e);
    let in_use = in_use_folders(&[r"C:\Program Files\Busy\svc.exe".to_owned()], &e);
    let none = HashSet::new();
    let ctx = Context { footprints: &footprints, in_use: &in_use, msi_folders: &none, programs: &programs, env: &e };
    let reason = |d: &str| unregistered_reason(d, &ctx);
    // The skip list is checked first, by name, in any case.
    assert_eq!(
        reason(r"C:\Program Files\COMMON FILES").as_deref(),
        Some("That folder is shared by many programs or by Windows.")
    );
    assert_eq!(
        reason(r"C:\Program Files\difx").as_deref(),
        Some("That folder is shared by many programs or by Windows.")
    );
    // The vendor folder CONTAINS an installed program, so it is that program's.
    assert!(reason(r"C:\Program Files\Adobe").unwrap().contains("Adobe Photoshop"));
    // In use: a path the machine points at, however the case.
    assert!(reason(r"c:\program files\BUSY").unwrap().starts_with("Something running"));
    // Related by name, not by folder: a distinctive word of the program's name.
    assert_eq!(
        reason(r"C:\Program Files\Photoshop Helper").as_deref(),
        Some("That folder looks like part of Adobe Photoshop.")
    );
    // "Team" and "Update" are not evidence.
    assert_eq!(reason(r"C:\Program Files\Team Update"), None);
    // The programs roots follow the environment, and nothing twice.
    assert_eq!(
        unregistered_roots(&e),
        [r"C:\Program Files", r"C:\Program Files (x86)", r"C:\Users\u\AppData\Local\Programs"]
    );
    let same = Env { program_files_x86: Some(r"c:\program files\".into()), ..env() };
    assert_eq!(unregistered_roots(&same).len(), 2);
}

#[test]
fn a_blank_install_location_is_no_location() {
    // 3.x tests the value for truthiness: "" falls through to the uninstaller's folder.
    let blank = Program {
        id: "b".into(),
        name: "B".into(),
        install_location: Some(String::new()),
        uninstall_string: Some(r#""C:\Apps\B\u.exe""#.into()),
        ..Program::default()
    };
    let owners = owner_folders(&[blank], &HashMap::new());
    assert_eq!(owners, [("b".to_owned(), r"C:\Apps\B".to_owned())]);
}

#[test]
fn a_process_without_a_name_still_counts_and_a_blank_folder_owns_nothing() {
    let owners = vec![("a".to_owned(), r"C:\Apps\A\".to_owned()), ("blank".to_owned(), String::new())];
    let running = match_running_programs(&[proc(" ", r"C:\Apps\A\x.exe"), proc("y", r"")], &owners);
    assert_eq!(running["a"], Running { count: 1, names: vec![] });
    assert_eq!(running.len(), 1);
}

#[test]
fn a_registered_drivers_folder_is_in_use() {
    // ImagePath is unquoted and starts \??\ ; the .sys is what names the folder.
    let e = env();
    let raw = r"\??\C:\Program Files\Drv\x64\x.sys";
    let used = in_use_folders(&[image_path_command(raw)], &e);
    assert_eq!(used, HashSet::from([r"c:\program files\drv".to_owned()]));
    assert_eq!(anchor_root_from_command(r#""D:\Vendor\Drv\x.sys""#, &e).as_deref(), Some(r"D:\Vendor\Drv"));
    // The \??\ prefix itself anchors nothing: stripping it is what makes the path readable.
    assert!(in_use_folders(&[raw.to_owned()], &e).is_empty());
    // The main-executable rules are untouched: a .sys is not a program's launcher.
    let none = HashSet::new();
    let programs: Vec<Program> = vec![];
    let ctx = Context { footprints: &[], in_use: &used, msi_folders: &none, programs: &programs, env: &e };
    assert!(unregistered_reason(r"C:\Program Files\Drv", &ctx).unwrap().starts_with("Something running"));
}

#[cfg(windows)]
#[test]
fn the_process_list_reads_without_touching_anything() {
    // Read-only: a snapshot and QueryFullProcessImageNameW. This test process is in it.
    let me = std::env::current_exe().unwrap();
    let processes = list_process_paths();
    assert!(processes.iter().any(|p| prune_core::programs::paths::norm_path(&p.path)
        == prune_core::programs::paths::norm_path(me.to_str().unwrap())));
    assert!(processes.iter().all(|p| !p.name.to_lowercase().ends_with(".exe")));
}

#[cfg(windows)]
#[test]
fn the_machine_can_be_read_and_names_this_process() {
    let machine = read_machine_use().expect("services, processes and the task list are readable here");
    assert!(machine.commands.len() > 50);
    assert!(!machine.folders.is_empty(), "Windows Installer tracks folders on any machine with an MSI install");
}

#[cfg(windows)]
#[test]
fn a_real_folder_is_offered_only_when_it_holds_an_executable() {
    let root = std::env::temp_dir().join(format!("prune-unreg-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("WithExe").join("bin")).unwrap();
    std::fs::write(root.join("WithExe").join("bin").join("tool.EXE"), b"x").unwrap();
    std::fs::create_dir_all(root.join("DataOnly")).unwrap();
    std::fs::write(root.join("DataOnly").join("notes.txt"), b"x").unwrap();
    std::fs::create_dir_all(root.join("Common Files")).unwrap();
    std::fs::write(root.join("Common Files").join("a.exe"), b"x").unwrap();
    std::fs::write(root.join("loose.exe"), b"x").unwrap();
    let e = env();
    let none = HashSet::new();
    let ctx = Context { footprints: &[], in_use: &none, msi_folders: &none, programs: &[], env: &e };
    let rows = scan_unregistered_folders(&[root.to_str().unwrap().to_owned()], &ctx);
    let dir = format!(r"{}\WithExe", root.to_str().unwrap());
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!((rows[0].id.as_str(), rows[0].name.as_str()), (format!("unregistered:{dir}").as_str(), "WithExe"));
    assert_eq!(rows[0].install_location.as_deref(), Some(dir.as_str()));
    assert_eq!(rows[0].size_bytes, Some(1));
    assert_eq!(rows[0].source, Source::Unregistered);
    let _ = std::fs::remove_dir_all(&root);
}

#[cfg(windows)]
#[test]
fn matches_3x_on_this_machine() {
    let Some(dir) = std::env::var_os("PRUNE_3X_DIR").map(std::path::PathBuf::from) else { return };
    let read = |f: &str| -> serde_json::Value { serde_json::from_slice(&std::fs::read(dir.join(f)).unwrap()).unwrap() };
    let installed = prune_core::programs::registry::list_installed_programs();
    let ours = list_unregistered_programs(&installed);
    let theirs = read("unregistered.json");
    let mut a: Vec<&str> = ours.iter().map(|p| p.id.as_str()).collect();
    let mut b: Vec<&str> = theirs["apps"].as_array().unwrap().iter().map(|p| p["id"].as_str().unwrap()).collect();
    a.sort_unstable();
    b.sort_unstable();
    assert_eq!(a, b);
    assert!(ours.iter().all(|p| p.source == Source::Unregistered));

    // Running: every program 3.x saw running is one we see too (a process may
    // have started or ended in between, so the other direction is not asserted).
    let steam = prune_core::programs::launchers::read_steam_apps(
        prune_core::programs::launchers::steam_root_from(&installed).as_deref(),
    );
    let mut everything = installed.clone();
    everything.extend(prune_core::programs::store::list_store_apps());
    let running = running_programs(&everything, &steam);
    let theirs = read("running.json");
    let seen_by_us = theirs["running"].as_object().unwrap().keys().filter(|id| running.contains_key(*id)).count();
    let missing: Vec<&String> =
        theirs["running"].as_object().unwrap().keys().filter(|id| !running.contains_key(*id)).collect();
    eprintln!(
        "running: {seen_by_us} of {} seen; ours {}; not seen: {missing:?}",
        theirs["running"].as_object().unwrap().len(),
        running.len()
    );
    assert!(
        seen_by_us * 10 >= theirs["running"].as_object().unwrap().len() * 8,
        "{seen_by_us} of {}",
        theirs["running"].as_object().unwrap().len()
    );
}

#[test]
fn a_process_name_drops_exe_in_any_case_like_dotnet() {
    assert_eq!(process_name("steam.exe"), "steam");
    assert_eq!(process_name("Steam.EXE"), "Steam");
    assert_eq!(process_name("Warframe.x64.Exe"), "Warframe.x64");
    assert_eq!(process_name("System"), "System");
    assert_eq!(process_name("tool.exe.bak"), "tool.exe.bak");
    assert_eq!(process_name(".exe"), "");
    assert_eq!(process_name("é.exe"), "é");
    assert_eq!(process_name("ab"), "ab");
}
