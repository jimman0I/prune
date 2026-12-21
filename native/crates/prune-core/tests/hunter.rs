//! Hunter's lookups, from `hunterMatch.test.js` and `hunter.test.js`:
//! matching a window's executable to an installed program, who may be ended,
//! and what a window turns into. Nothing here finds a real window or ends a
//! real process.

use std::cell::RefCell;

use prune_core::programs::hunter::{
    COORD_LIMIT, Hunt, Picked, SelfInfo, StartupEntry, classify, end_hunted_process_with, end_process_refusal,
    is_shell_surface, match_hunted, valid_point,
};
use prune_core::programs::model::{Program, Source};
use prune_core::programs::protection::Env;

fn env() -> Env {
    Env {
        system_root: Some(r"C:\Windows".into()),
        system_drive: Some("C:".into()),
        program_files: Some(r"C:\Program Files".into()),
        program_files_x86: Some(r"C:\Program Files (x86)".into()),
        program_data: Some(r"C:\ProgramData".into()),
        local_app_data: Some(r"C:\Users\me\AppData\Local".into()),
        app_data: Some(r"C:\Users\me\AppData\Roaming".into()),
        ..Env::default()
    }
}

fn programs() -> Vec<Program> {
    let p = |id: &str, name: &str| Program { id: id.into(), name: name.into(), ..Program::default() };
    vec![
        Program { install_location: Some(r"C:\Program Files (x86)\Steam".into()), ..p("steam", "Steam") },
        Program { install_location: Some(r"C:\Program Files\App".into()), ..p("app", "App") },
        Program { install_location: Some(r"C:\Program Files\App\Extras".into()), ..p("appx", "App Extras") },
        Program {
            display_icon: Some(r#""D:\Tools\byicon\byicon.exe",0"#.into()),
            uninstall_string: Some(r#""D:\Tools\byicon\unins000.exe""#.into()),
            ..p("icon", "By Icon")
        },
        p("none", "No Info"),
    ]
}

fn startup() -> Vec<StartupEntry> {
    let s = |id: &str, name: &str, exe: &str, enabled: bool| StartupEntry {
        id: id.into(),
        name: name.into(),
        executable: Some(exe.into()),
        enabled,
        scope: None,
        toggle_blocked_reason: None,
    };
    vec![
        s("run:user:k:steam", "Steam", r"C:\Program Files (x86)\Steam\steam.exe", true),
        s("run:user:k:other", "Other", r"C:\Other\other.exe", false),
    ]
}

fn id_of(list: &[Program], exe: &str, startup: &[StartupEntry]) -> Option<String> {
    match_hunted(exe, list, startup, &env()).program.map(|i| list[i].id.clone())
}

#[test]
fn finds_the_program_whose_install_folder_holds_the_clicked_executable() {
    let list = programs();
    let id = id_of(&list, r"C:\Program Files (x86)\Steam\bin\cef\steamwebhelper.exe", &startup());
    assert_eq!(id.as_deref(), Some("steam"));
}

#[test]
fn prefers_the_most_specific_folder_when_programs_nest() {
    let list = programs();
    assert_eq!(id_of(&list, r"C:\Program Files\App\Extras\x.exe", &[]).as_deref(), Some("appx"));
    assert_eq!(id_of(&list, r"C:\Program Files\App\app.exe", &[]).as_deref(), Some("app"));
}

#[test]
fn does_not_match_a_folder_that_merely_shares_a_prefix() {
    assert_eq!(id_of(&programs(), r"C:\Program Files\AppleThing\x.exe", &[]), None);
}

#[test]
fn finds_a_program_with_no_install_location_by_its_icon_and_uninstaller_folders() {
    assert_eq!(id_of(&programs(), r"D:\Tools\byicon\byicon.exe", &[]).as_deref(), Some("icon"));
}

#[test]
fn is_case_and_slash_insensitive() {
    assert_eq!(id_of(&programs(), "c:/program files/app/APP.EXE", &[]).as_deref(), Some("app"));
}

#[test]
fn finds_nothing_for_what_is_not_an_installed_program_and_never_matches_windows() {
    let list = programs();
    assert_eq!(id_of(&list, r"C:\Windows\System32\notepad.exe", &[]), None);
    assert_eq!(id_of(&list, "", &[]), None);
    assert_eq!(id_of(&list, "notepad.exe", &[]), None, "a bare name is not a path");
    // Even a program that registers a folder inside Windows is not matched.
    let sneaky = vec![Program {
        id: "x".into(),
        name: "X".into(),
        install_location: Some(r"C:\Windows\X".into()),
        ..Program::default()
    }];
    assert_eq!(id_of(&sneaky, r"C:\Windows\X\x.exe", &[]), None);
}

#[test]
fn lists_the_startup_entries_that_launch_the_executable() {
    let list = programs();
    let m = match_hunted(r"C:\Program Files (x86)\Steam\steam.exe", &list, &startup(), &env());
    let ids: Vec<&str> = m.startup.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["run:user:k:steam"]);
    assert!(m.startup[0].enabled && m.startup[0].name == "Steam");
}

#[test]
fn finds_startup_entries_even_when_no_installed_program_matches() {
    let m = match_hunted(r"C:\Other\other.exe", &programs(), &startup(), &env());
    assert_eq!(m.program, None);
    let names: Vec<&str> = m.startup.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["Other"]);
}

#[test]
fn matches_a_store_app_by_its_package_folder() {
    let mut list = programs();
    list.push(Program {
        id: "store:1".into(),
        name: "Paint".into(),
        source: Source::Store,
        install_location: Some(r"C:\Program Files\WindowsApps\Microsoft.Paint_1.0_x64__abc".into()),
        ..Program::default()
    });
    let exe = r"C:\Program Files\WindowsApps\Microsoft.Paint_1.0_x64__abc\PaintApp.exe";
    let m = match_hunted(exe, &list, &[], &env());
    let found = &list[m.program.unwrap()];
    assert_eq!((found.name.as_str(), found.source), ("Paint", Source::Store));
}

// --------------------------------------------------------------- end a process

fn me() -> SelfInfo {
    SelfInfo { pid: 100, parent: Some(99), exe: r"C:\Users\me\AppData\Local\Programs\Prune\Prune.exe".into() }
}

#[test]
fn refuses_prune_itself_in_any_of_its_processes() {
    for (pid, exe) in [(100, r"C:\x.exe"), (99, r"C:\x.exe"), (7, me().exe.as_str())] {
        assert_eq!(end_process_refusal(pid, exe, &me(), &env()), Some("That is Prune itself."), "{pid} {exe}");
    }
    assert_eq!(
        end_process_refusal(7, r"D:\somewhere\Prune.exe", &me(), &env()),
        Some("That is Prune itself."),
        "any Prune.exe"
    );
}

#[test]
fn refuses_windows_own_processes_and_anything_without_a_known_path() {
    assert_eq!(
        end_process_refusal(7, r"C:\Windows\System32\csrss.exe", &me(), &env()),
        Some("That is part of Windows.")
    );
    assert!(end_process_refusal(7, "", &me(), &env()).is_some());
    assert!(end_process_refusal(0, r"C:\a.exe", &me(), &env()).is_some());
    assert!(end_process_refusal(4, r"C:\a.exe", &me(), &env()).is_some());
}

#[test]
fn allows_an_ordinary_program() {
    assert_eq!(end_process_refusal(7, r"D:\Games\Thing\thing.exe", &me(), &env()), None);
}

#[test]
fn ends_a_process_that_is_still_the_same_program() {
    let killed = RefCell::new(Vec::new());
    let r = end_hunted_process_with(
        7,
        r"D:\Games\Thing\thing.exe",
        &me(),
        &env(),
        &|_| Some(r"d:\games\thing\THING.exe".into()),
        &|pid| {
            killed.borrow_mut().push(pid);
            Ok(())
        },
    );
    assert_eq!(r, Ok(()));
    assert_eq!(*killed.borrow(), [7]);
}

#[test]
fn will_not_end_a_process_whose_pid_now_belongs_to_another_program() {
    let killed = RefCell::new(0);
    let r = end_hunted_process_with(
        7,
        r"D:\Games\Thing\thing.exe",
        &me(),
        &env(),
        &|_| Some(r"D:\Other\other.exe".into()),
        &|_| {
            *killed.borrow_mut() += 1;
            Ok(())
        },
    );
    assert_eq!(r, Err("That process is no longer the same program.".into()));
    assert_eq!(*killed.borrow(), 0);
}

#[test]
fn says_so_when_the_process_has_already_gone() {
    let r = end_hunted_process_with(7, r"D:\Games\Thing\thing.exe", &me(), &env(), &|_| None, &|_| Ok(()));
    assert_eq!(r, Err("That process is no longer running.".into()));
}

#[test]
fn refuses_prune_and_windows_without_looking_anything_up() {
    let looked = RefCell::new(0);
    for (pid, exe) in [(100, r"C:\x.exe"), (7, r"C:\Windows\System32\csrss.exe")] {
        let r = end_hunted_process_with(
            pid,
            exe,
            &me(),
            &env(),
            &|_| {
                *looked.borrow_mut() += 1;
                None
            },
            &|_| Ok(()),
        );
        assert!(r.is_err());
    }
    assert_eq!(*looked.borrow(), 0);
}

#[test]
fn reports_a_refusal_from_windows() {
    let r = end_hunted_process_with(
        7,
        r"D:\Games\Thing\thing.exe",
        &me(),
        &env(),
        &|_| Some(r"D:\Games\Thing\thing.exe".into()),
        &|_| Err("Access is denied.".into()),
    );
    assert_eq!(r, Err("Windows would not end it: Access is denied.".into()));
}

// ------------------------------------------------------------ a window's answer

#[test]
fn accepts_whole_coordinates_including_negative_ones_for_a_monitor_left_of_the_main_one() {
    assert!(valid_point(0, 0) && valid_point(-1920, 400) && valid_point(COORD_LIMIT, -COORD_LIMIT));
    assert!(!valid_point(COORD_LIMIT + 1, 0) && !valid_point(0, -COORD_LIMIT - 1));
}

#[test]
fn the_desktop_and_the_taskbar_are_nothing_identifiable() {
    for class in ["Progman", "WorkerW", "Shell_TrayWnd", "Shell_SecondaryTrayWnd"] {
        assert!(is_shell_surface(class), "{class}");
        assert_eq!(classify(class, 42, Some(r"C:\Windows\explorer.exe".into()), None, String::new()), Hunt::Nothing);
    }
    assert!(!is_shell_surface("Notepad"));
}

#[test]
fn a_window_with_a_path_is_picked_and_one_without_is_unreadable() {
    let picked = classify("Notepad", 42, Some(r"C:\a\b.exe".into()), Some("b.exe".into()), "B".into());
    assert_eq!(
        picked,
        Hunt::Picked(Picked { pid: 42, exe_path: r"C:\a\b.exe".into(), name: Some("b.exe".into()), title: "B".into() })
    );
    // An elevated program's window: Windows will not say what it is.
    assert_eq!(classify("X", 900, None, None, String::new()), Hunt::Unreadable { pid: Some(900), name: None });
    assert_eq!(
        classify("X", 900, Some(String::new()), None, String::new()),
        Hunt::Unreadable { pid: Some(900), name: None }
    );
    // No process at all is a failure, not a program.
    assert!(matches!(classify("X", 0, None, None, String::new()), Hunt::Failed(_)));
}

// ---------------------------------------------- a launcher that uninstalls every game

fn steam_game(id: &str, location: Option<&str>) -> Program {
    Program {
        id: id.into(),
        name: id.into(),
        install_location: location.map(str::to_owned),
        uninstall_string: Some(r#""C:\Program Files (x86)\Steam\steam.exe" steam://uninstall/230410"#.into()),
        ..Program::default()
    }
}

#[test]
fn the_launchers_own_program_file_goes_to_the_launcher_whatever_the_list_order() {
    // Found live (2026-12-21) dropping steam.exe on Prune: it offered Warframe.
    let steam = Program {
        id: "steam".into(),
        name: "Steam".into(),
        install_location: Some(r"C:\Program Files (x86)\Steam".into()),
        ..Program::default()
    };
    let warframe = steam_game("warframe", Some(r"C:\Program Files (x86)\Steam\steamapps\common\Warframe"));
    let exe = r"C:\Program Files (x86)\Steam\steam.exe";
    let env = env();
    for list in [
        vec![warframe.clone(), steam.clone()],
        vec![steam.clone(), warframe.clone()],
        vec![steam_game("a", None), warframe.clone(), steam.clone(), steam_game("b", None)],
    ] {
        let m = match_hunted(exe, &list, &[], &env);
        assert_eq!(list[m.program.unwrap()].id, "steam");
    }
}

#[test]
fn a_game_still_gets_its_own_files_in_its_deeper_folder() {
    let steam = Program {
        id: "steam".into(),
        name: "Steam".into(),
        install_location: Some(r"C:\Program Files (x86)\Steam".into()),
        ..Program::default()
    };
    let warframe = steam_game("warframe", Some(r"C:\Program Files (x86)\Steam\steamapps\common\Warframe"));
    let list = vec![steam, warframe];
    let m =
        match_hunted(r"C:\Program Files (x86)\Steam\steamapps\common\Warframe\Warframe.x64.exe", &list, &[], &env());
    assert_eq!(list[m.program.unwrap()].id, "warframe");
}

#[test]
fn with_no_program_registering_the_folder_as_its_location_the_first_to_name_it_wins() {
    let list = vec![steam_game("first", None), steam_game("second", None)];
    let m = match_hunted(r"C:\Program Files (x86)\Steam\steam.exe", &list, &[], &env());
    assert_eq!(list[m.program.unwrap()].id, "first");
}

#[test]
fn the_same_when_steam_registers_no_install_location_as_on_a_real_pc() {
    // Real registrations: Steam has only an icon and uninstall.exe in its
    // folder; every game's command is steam.exe steam://uninstall/<id>.
    let steam = Program {
        id: "steam".into(),
        name: "Steam".into(),
        display_icon: Some(r"C:\Program Files (x86)\Steam\uninstall.exe".into()),
        uninstall_string: Some(r"C:\Program Files (x86)\Steam\uninstall.exe".into()),
        ..Program::default()
    };
    let no_location = |id: &str| Program {
        id: id.into(),
        name: id.into(),
        display_icon: Some(r"C:\Program Files (x86)\Steam\steam\games\abc.ico".into()),
        uninstall_string: Some(r#""C:\Program Files (x86)\Steam\steam.exe" steam://uninstall/230410"#.into()),
        ..Program::default()
    };
    let exe = r"C:\Program Files (x86)\Steam\steam.exe";
    for list in [
        vec![no_location("Warframe"), steam.clone()],
        vec![steam.clone(), no_location("Warframe")],
        vec![no_location("A"), no_location("B"), steam.clone()],
    ] {
        let m = match_hunted(exe, &list, &[], &env());
        assert_eq!(list[m.program.unwrap()].id, "steam");
    }
}
