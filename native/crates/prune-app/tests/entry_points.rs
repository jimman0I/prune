//! Prune asked for from outside its window: File Explorer's menu, a start at
//! sign-in, the tray, a drive running out. Tasks are dropped: no window, tray
//! icon or notification is made, and nothing is cleaned.
use std::sync::atomic::Ordering;

use prune_app::app::{App, Message, Startup};
use prune_app::applications;
use prune_app::low_disk_watch::{Eyes, InFront, once};
use prune_app::modal::Modal;
use prune_app::screen::Screen;
use prune_app::tray::TrayCommand;
use prune_core::low_disk::{LowDrive, Told};
use prune_core::open_request::OpenRequest;

fn start(request: Option<OpenRequest>) -> App {
    App::new(Startup { request, reduced_motion: true, ..Startup::default() })
}

fn listed() -> App {
    let mut app = start(None);
    app.load_applications_fixture(applications::fixture::Fixture::default());
    let _ = app.update(Message::WindowPrepared(None, false));
    app
}

fn asked(app: &mut App, flag: &str, path: &str) {
    let args = ["Prune.exe", flag, path].map(String::from).to_vec();
    let _ = app.update(Message::SecondInstance(args));
}

fn shredding(app: &App) -> Vec<String> {
    let Some(Modal::Shred(s)) = app.modal() else { panic!("the Shred tool is not open") };
    s.paths.clone()
}

#[test]
fn a_file_to_shred_waits_for_the_window_and_only_fills_the_list() {
    let mut app = start(Some(OpenRequest::Shred(r"C:\a.txt".into())));
    let _ = app.update(Message::RailHover(false));
    assert!(app.modal().is_none(), "there is no window yet");
    let _ = app.update(Message::WindowPrepared(None, false));
    assert_eq!(app.screen(), Screen::DeepClean);
    assert_eq!(shredding(&app), [r"C:\a.txt"]);
    asked(&mut app, "--shred", r"C:\b.txt");
    assert_eq!(shredding(&app), [r"C:\a.txt", r"C:\b.txt"], "one more, in the same list");
}

#[test]
fn a_program_to_find_waits_for_the_list() {
    let mut app = start(None);
    let _ = app.update(Message::WindowPrepared(None, false));
    asked(&mut app, "--find-program", r"C:\Games\game.exe");
    assert_eq!(app.screen(), Screen::Applications);
    assert!(app.modal().is_none(), "nothing to look in yet");
    app.load_applications_fixture(applications::fixture::Fixture::default());
    let _ = app.update(Message::RailHover(false));
    assert!(matches!(app.modal(), Some(Modal::Find(_))));
}

#[test]
fn a_request_never_takes_the_place_of_a_dialog_in_use() {
    let mut app = listed();
    let _ = app.update(Message::ReportBug);
    asked(&mut app, "--shred", r"C:\a.txt");
    assert!(matches!(app.modal(), Some(Modal::BugReport(_))));
    let _ = app.update(Message::Modal(prune_app::modal::ModalMsg::BugReport(prune_app::bug_report::Msg::Close)));
    assert_eq!(shredding(&app), [r"C:\a.txt"], "its turn came");

    // What's new is only read: it makes way.
    let mut app = listed();
    let _ = app.update(Message::WhatsNewDue);
    assert!(matches!(app.modal(), Some(Modal::WhatsNew(_))));
    asked(&mut app, "--find-program", r"C:\Games\game.exe");
    assert!(matches!(app.modal(), Some(Modal::Find(_))));
}

#[test]
fn a_command_line_that_is_no_request_only_brings_the_window_forward() {
    let mut app = listed();
    asked(&mut app, "--shred", r"\\server\a.txt");
    assert!(app.modal().is_none());
    assert_eq!(app.screen(), Screen::Dashboard);
}

#[test]
fn in_front_is_shown_and_not_left() {
    let mut app = start(None);
    assert!(!app.is_in_front());
    let _ = app.update(Message::WindowPrepared(None, false));
    assert!(app.is_in_front());
    let _ = app.update(Message::WindowUnfocused);
    assert!(!app.is_in_front());
    let _ = app.update(Message::WindowFocused);
    assert!(app.is_in_front());
}

#[test]
fn a_window_that_saves_nothing_cleans_nothing_from_the_tray() {
    let mut app = listed();
    assert_eq!(app.update(Message::Tray(TrayCommand::QuickClean)).units(), 0);
    let _ = app.update(Message::Tray(TrayCommand::Pointed));
}

#[test]
fn a_low_drive_is_told_of_once_a_day_and_not_over_the_window() {
    let dir = tempfile();
    let (settings, told_at) = (dir.join("settings.json"), dir.join("lowDiskNotified.json"));
    std::fs::write(&settings, r#"{"lowDiskWarning":15,"sizeUnits":"decimal"}"#).unwrap();
    let in_front = InFront::default();
    let (mut told, mut said) = (Told::new(), Vec::new());
    let mut look = |day: &str, works: bool| {
        let low = |percent: u8| {
            assert_eq!(percent, 15, "as the settings say now");
            vec![LowDrive {
                drive: "C:".into(),
                free_bytes: 9_000_000_000,
                total_bytes: 100_000_000_000,
                percent_free: 9,
            }]
        };
        let mut tell = |title: &str, body: &str| {
            said.push(format!("{title}: {body}"));
            works
        };
        once(&settings, &told_at, &in_front, &mut told, Eyes { low: &low, tell: &mut tell, today: day.into() });
        std::mem::take(&mut said)
    };
    in_front.store(true, Ordering::Relaxed);
    assert!(look("2026-10-03", true).is_empty(), "the Dashboard says it");
    in_front.store(false, Ordering::Relaxed);
    assert_eq!(look("2026-10-03", false).len(), 1);
    let words = look("2026-10-03", true);
    assert_eq!(words, ["Low disk space on C:: 9 GB free of 100 GB (9%). Open Prune to free some up."]);
    assert!(look("2026-10-03", true).is_empty());
    assert_eq!(look("2026-10-04", true).len(), 1);
    std::fs::remove_dir_all(dir).unwrap();
}

fn tempfile() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("prune-entry-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}
