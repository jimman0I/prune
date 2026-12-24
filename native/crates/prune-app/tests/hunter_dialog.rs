//! The Hunter dialog (3.x `HunterDialog.jsx`): what it does at each step, and
//! how a window's answer becomes what the person sees. The crosshair and the
//! lookup are the app's; these test the dialog and the description.

use prune_app::uninstall::hunter::{Effect, Found, Hunter, Msg, Notice, Outcome, Owner, Phase, Trouble, describe};
use prune_core::programs::hunter::{Hunt, Picked, SelfInfo, StartupEntry};
use prune_core::programs::model::Program;
use prune_core::programs::protection::Env;
use prune_core::relaunch::RestartOutcome;
use prune_core::uninstall::elevate::Elevation;

const G: u64 = 5;

fn found(owner: bool) -> Found {
    Found {
        pid: 4242,
        exe_path: r"D:\Games\Thing\thing.exe".into(),
        name: Some("thing.exe".into()),
        title: "Thing".into(),
        owner: owner.then(|| Owner {
            id: "thing".into(),
            name: "Thing".into(),
            install_location: Some(r"D:\Games\Thing".into()),
        }),
        is_prune: false,
        end_refusal: None,
        startup: vec![],
    }
}

/// A dialog that has been through a hunt and been dropped on `found`.
fn after(found: Found) -> Hunter {
    let mut h = Hunter::new(G);
    let fx = h.update(Msg::Start);
    let [Effect::StartWidget { generation }] = fx.as_slice() else { panic!("{fx:?}") };
    h.update(Msg::Dropped(*generation, 10, 20));
    h.update(Msg::Looked(*generation, Outcome::Picked(Box::new(found))));
    assert_eq!(h.phase, Phase::Result);
    h
}

fn me() -> SelfInfo {
    SelfInfo { pid: 100, parent: Some(99), exe: r"C:\Users\me\AppData\Local\Programs\Prune\Prune.exe".into() }
}
fn env() -> Env {
    Env { system_root: Some(r"C:\Windows".into()), ..Env::default() }
}

// --------------------------------------------------------------- the hunt

#[test]
fn starting_opens_the_crosshair_and_busies_the_dialog_until_it_ends() {
    let mut h = Hunter::new(G);
    assert_eq!(h.phase, Phase::Intro);
    assert!(!h.busy());
    assert_eq!(h.update(Msg::Start), [Effect::StartWidget { generation: 1 }]);
    assert!(h.busy());
    assert!(h.update(Msg::Start).is_empty(), "no second crosshair");
    assert!(h.update(Msg::Close).is_empty(), "no closing under a crosshair");
}

#[test]
fn a_drop_asks_for_a_lookup_and_the_answer_ends_the_hunt() {
    let mut h = Hunter::new(G);
    h.update(Msg::Start);
    assert_eq!(h.update(Msg::Dropped(1, -1920, 400)), [Effect::Lookup { generation: 1, x: -1920, y: 400 }]);
    assert!(h.busy(), "still working until the answer comes");
    assert_eq!(h.update(Msg::Looked(1, Outcome::Nothing)), [Effect::Restore]);
    assert_eq!(h.phase, Phase::Result);
    assert_eq!(h.outcome, Some(Outcome::Nothing));
    assert!(!h.busy());
}

#[test]
fn escape_or_the_cross_cancels_and_prune_comes_back() {
    let mut h = Hunter::new(G);
    h.update(Msg::Start);
    assert_eq!(h.update(Msg::WidgetCancelled(1)), [Effect::Restore]);
    assert_eq!(h.outcome, Some(Outcome::Cancelled));
}

#[test]
fn the_dialogs_own_cancel_closes_the_crosshair_and_a_late_drop_is_ignored() {
    let mut h = Hunter::new(G);
    h.update(Msg::Start);
    assert_eq!(h.update(Msg::CancelHunt), [Effect::CancelWidget, Effect::Restore]);
    assert_eq!(h.outcome, Some(Outcome::Cancelled));
    assert!(h.update(Msg::Dropped(1, 5, 5)).is_empty(), "the crosshair's last words change nothing");
    assert!(h.update(Msg::Looked(1, Outcome::Nothing)).is_empty());
    assert_eq!(h.outcome, Some(Outcome::Cancelled));
}

#[test]
fn an_answer_from_an_earlier_hunt_is_dropped() {
    let mut h = Hunter::new(G);
    h.update(Msg::Start);
    h.update(Msg::CancelHunt);
    h.update(Msg::Start); // hunt 3
    assert!(h.update(Msg::Dropped(1, 5, 5)).is_empty());
    assert!(h.update(Msg::Looked(1, Outcome::Nothing)).is_empty());
    assert!(h.update(Msg::WidgetCancelled(2)).is_empty());
    assert!(h.busy(), "still on its own hunt");
}

#[test]
fn a_crosshair_that_could_not_open_goes_back_to_the_start_with_the_reason() {
    let mut h = Hunter::new(G);
    h.update(Msg::Start);
    assert_eq!(h.update(Msg::WidgetFailed(1)), [Effect::Restore]);
    assert_eq!(h.phase, Phase::Intro);
    assert!(matches!(h.error, Some(Trouble::Hunt(_))));
    h.update(Msg::Start);
    assert!(h.error.is_none(), "the next try clears it");
}

#[test]
fn hunt_again_starts_over_from_a_result() {
    let mut h = after(found(true));
    let fx = h.update(Msg::Start);
    assert!(matches!(fx.as_slice(), [Effect::StartWidget { .. }]));
    assert!(h.outcome.is_none());
}

// ------------------------------------------------------------- what it does

#[test]
fn uninstall_hands_the_installed_program_to_the_uninstall_dialog() {
    let mut h = after(found(true));
    assert_eq!(h.update(Msg::Uninstall), [Effect::Uninstall("thing".into())]);
    let mut none = after(found(false));
    assert!(none.update(Msg::Uninstall).is_empty(), "no program, no uninstall");
}

#[test]
fn forced_uninstall_takes_the_programs_own_name_and_folder_or_the_executables() {
    let mut h = after(found(true));
    assert_eq!(h.update(Msg::Forced), [Effect::Forced { name: "Thing".into(), folder: r"D:\Games\Thing".into() }]);
    let mut loose = after(found(false));
    assert_eq!(
        loose.update(Msg::Forced),
        [Effect::Forced { name: String::new(), folder: r"D:\Games\Thing".into() }],
        "a portable program: the folder it runs from"
    );
}

#[test]
fn open_folder_and_properties_use_the_executable_and_properties_is_single_flight() {
    let mut h = after(found(true));
    assert_eq!(h.update(Msg::OpenFolder), [Effect::Reveal(r"D:\Games\Thing\thing.exe".into())]);
    let fx = h.update(Msg::Properties);
    assert_eq!(fx, [Effect::Properties { generation: 1, path: r"D:\Games\Thing\thing.exe".into() }]);
    assert!(h.opening_properties);
    assert!(h.update(Msg::Properties).is_empty(), "a second click opens no second sheet");
    h.update(Msg::PropertiesDone(1, Err("no".into())));
    assert!(!h.opening_properties);
    assert_eq!(h.error, Some(Trouble::Properties("no".into())), "not that a process could not be ended");
}

#[test]
fn ending_a_process_asks_first_and_forgets_the_question_when_kept() {
    let mut h = after(found(true));
    assert!(h.update(Msg::EndNow).is_empty(), "never without the question");
    h.update(Msg::AskEnd);
    assert!(h.confirm_end);
    h.update(Msg::KeepRunning);
    assert!(!h.confirm_end);
    assert!(h.update(Msg::EndNow).is_empty());
    h.update(Msg::AskEnd);
    assert_eq!(
        h.update(Msg::EndNow),
        [Effect::End { generation: 1, pid: 4242, exe: r"D:\Games\Thing\thing.exe".into() }]
    );
    assert!(!h.confirm_end);
    h.update(Msg::Ended(1, Ok(())));
    assert_eq!(h.notice, Some(Notice::Ended("thing.exe".into())));
    h.update(Msg::Ended(1, Err("Access is denied.".into())));
    assert_eq!(h.error, Some(Trouble::End("Access is denied.".into())));
}

#[test]
fn a_process_that_must_not_be_ended_is_never_asked_about() {
    let mut refused = found(false);
    refused.end_refusal = Some("That is part of Windows.");
    let mut h = after(refused);
    assert!(h.update(Msg::AskEnd).is_empty());
    assert!(!h.confirm_end);
    assert!(h.update(Msg::EndNow).is_empty());
}

fn entry(enabled: bool) -> StartupEntry {
    StartupEntry {
        id: "run:1".into(),
        name: "Thing Tray".into(),
        executable: Some(r"D:\Games\Thing\thing.exe".into()),
        enabled,
    }
}

#[test]
fn a_startup_entry_that_launches_it_can_be_stopped_once() {
    let mut h = after(Found { startup: vec![entry(true)], ..found(true) });
    let off = || Msg::DisableStartup("run:1".into());
    assert_eq!(h.update(off()), [Effect::DisableStartup { generation: 1, id: "run:1".into() }]);
    h.update(Msg::StartupDisabled(1, "run:1".into(), Ok(())));
    assert_eq!(h.notice, Some(Notice::StartupOff("Thing Tray".into())));
    assert!(!h.found().unwrap().startup[0].enabled);
    assert!(h.update(off()).is_empty(), "it is off already");
    assert!(h.update(Msg::DisableStartup("run:2".into())).is_empty(), "no entry of this program");
}

#[test]
fn a_startup_entry_that_stays_on_says_why_and_a_declined_prompt_says_nothing() {
    let mut h = after(Found { startup: vec![entry(true)], ..found(true) });
    h.update(Msg::StartupDisabled(1, "run:1".into(), Err(Elevation::Cancelled)));
    assert!(h.error.is_none() && h.notice.is_none());
    h.update(Msg::StartupDisabled(1, "run:1".into(), Err(Elevation::Failed("no".into()))));
    assert_eq!(h.error, Some(Trouble::Startup("no".into())));
    assert!(h.found().unwrap().startup[0].enabled, "and can be tried again");
    // The answer of an earlier hunt is about another program.
    h.update(Msg::StartupDisabled(9, "run:1".into(), Ok(())));
    assert!(h.found().unwrap().startup[0].enabled);
}

#[test]
fn only_the_entries_that_launch_this_very_file_are_described() {
    let other = StartupEntry { executable: Some(r"D:\Games\Thing\updater.exe".into()), ..entry(true) };
    let all = [entry(true), other, StartupEntry { executable: None, ..entry(true) }];
    let Outcome::Picked(f) = describe(pick(r"D:\Games\Thing\thing.exe", 7), &programs(), &all, &me(), &env()) else {
        panic!("picked")
    };
    assert_eq!(f.startup, [entry(true)]);
}

#[test]
fn close_closes_when_not_hunting() {
    let mut h = Hunter::new(G);
    assert_eq!(h.update(Msg::Close), [Effect::Close]);
}

// ------------------------------------------------------------ the description

fn programs() -> Vec<Program> {
    vec![Program {
        id: "thing".into(),
        name: "Thing".into(),
        install_location: Some(r"D:\Games\Thing".into()),
        ..Program::default()
    }]
}

fn pick(exe: &str, pid: u32) -> Hunt {
    Hunt::Picked(Picked { pid, exe_path: exe.into(), name: None, title: String::new() })
}

#[test]
fn a_window_of_an_installed_program_is_described_with_its_owner() {
    let Outcome::Picked(f) = describe(pick(r"D:\Games\Thing\bin\thing.exe", 7), &programs(), &[], &me(), &env()) else {
        panic!("picked")
    };
    assert_eq!(f.owner.as_ref().map(|o| o.name.as_str()), Some("Thing"));
    assert!(!f.is_prune && f.end_refusal.is_none());
    assert_eq!(f.folder(), r"D:\Games\Thing\bin");
}

#[test]
fn a_window_of_no_installed_program_has_no_owner_and_can_still_be_ended() {
    let Outcome::Picked(f) = describe(pick(r"E:\Portable\tool.exe", 7), &programs(), &[], &me(), &env()) else {
        panic!()
    };
    assert!(f.owner.is_none() && f.end_refusal.is_none());
}

#[test]
fn prunes_own_window_says_so_and_windows_cannot_be_ended() {
    let Outcome::Picked(own) = describe(pick(&me().exe, 100), &programs(), &[], &me(), &env()) else { panic!() };
    assert!(own.is_prune);
    assert_eq!(own.end_refusal, Some("That is Prune itself."));
    let Outcome::Picked(sys) = describe(pick(r"C:\Windows\System32\notepad.exe", 7), &programs(), &[], &me(), &env())
    else {
        panic!()
    };
    assert!(!sys.is_prune && sys.owner.is_none());
    assert_eq!(sys.end_refusal, Some("That is part of Windows."));
}

#[test]
fn every_other_answer_passes_through() {
    let d = |hunt| describe(hunt, &programs(), &[], &me(), &env());
    assert_eq!(d(Hunt::Nothing), Outcome::Nothing);
    assert_eq!(d(Hunt::Unreadable { pid: Some(900), name: None }), Outcome::Unreadable);
    assert_eq!(d(Hunt::Failed("x".into())), Outcome::NoWindow);
}

// ------------------------------------------ restart as administrator (3.x)

/// A dialog showing the "unreadable" answer, in a Prune that is not elevated.
fn unreadable() -> Hunter {
    let mut h = Hunter::new(G);
    h.elevated = false;
    let fx = h.update(Msg::Start);
    let [Effect::StartWidget { generation }] = fx.as_slice() else { panic!("{fx:?}") };
    h.update(Msg::Dropped(*generation, 10, 20));
    h.update(Msg::Looked(*generation, Outcome::Unreadable));
    assert_eq!(h.phase, Phase::Result);
    h
}

#[test]
fn a_press_asks_windows_once_and_the_dialog_cannot_be_closed_while_it_waits() {
    let mut h = unreadable();
    assert!(!h.busy());
    assert_eq!(h.update(Msg::RestartAdmin), vec![Effect::RestartAdmin]);
    assert!(h.busy(), "the Windows prompt is open");
    assert_eq!(h.update(Msg::Close), vec![]);
    // A second press while one is out raises no second prompt.
    assert_eq!(h.update(Msg::RestartAdmin), vec![]);
}

#[test]
fn a_started_elevated_copy_quits_this_one() {
    let mut h = unreadable();
    h.update(Msg::RestartAdmin);
    assert_eq!(h.update(Msg::AdminRestarted(RestartOutcome::Started)), vec![Effect::Quit]);
    assert!(h.admin.restarting, "it stays on Restarting while the app goes away");
}

#[test]
fn a_declined_prompt_changes_nothing_and_says_so() {
    let mut h = unreadable();
    h.update(Msg::RestartAdmin);
    assert_eq!(h.update(Msg::AdminRestarted(RestartOutcome::Declined)), vec![]);
    assert!(!h.admin.restarting);
    assert_eq!(h.admin.failure, Some(prune_app::admin_restart::Failure::Declined));
    assert!(!h.busy());
    // And it can be tried again.
    assert_eq!(h.update(Msg::RestartAdmin), vec![Effect::RestartAdmin]);
}

#[test]
fn a_failed_restart_keeps_the_reason() {
    let mut h = unreadable();
    h.update(Msg::RestartAdmin);
    h.update(Msg::AdminRestarted(RestartOutcome::Failed("no thanks".into())));
    assert_eq!(h.admin.failure, Some(prune_app::admin_restart::Failure::Failed("no thanks".into())));
}

#[test]
fn an_already_elevated_prune_is_never_offered_a_restart_and_a_stray_answer_is_ignored() {
    let mut h = unreadable();
    h.elevated = true;
    assert_eq!(h.update(Msg::RestartAdmin), vec![]);
    assert!(!h.admin.restarting);
    assert_eq!(h.update(Msg::AdminRestarted(RestartOutcome::Started)), vec![], "nothing was asked");
}
