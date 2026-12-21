//! Dropping a program or shortcut on the Applications screen (3.x
//! `ProgramDropZone.jsx` and `FindProgramDialog.jsx`): what the lookup's
//! answers do to the dialog, and what a drop does to the app.

use iced::Point;
use prune_app::app::{App, KeyInput, Message, Startup};
use prune_app::applications::fixture::Fixture;
use prune_app::modal::{Modal, ModalMsg};
use prune_app::render::{Options, draw};
use prune_app::screen::Screen;
use prune_app::uninstall::find::{Effect, Find, Msg, Outcome, Phase, outcome_of};
use prune_core::programs::find::{Found, Unresolved, Via};
use prune_core::programs::model::Program;

fn program(id: &str) -> Program {
    Program { id: id.into(), name: id.into(), ..Program::default() }
}

// ------------------------------------------------------------ the answers

#[test]
fn a_lookup_answer_becomes_the_dialogs_outcome_with_the_program_named_by_id() {
    let list = [program("a"), program("b")];
    let exe = "C:\\x\\a.exe".to_owned();
    assert_eq!(
        outcome_of(Ok(Found::Matched { exe: exe.clone(), via: Via::Program, program: 1 }), &list),
        Outcome::Matched { program_id: "b".into() }
    );
    assert_eq!(
        outcome_of(
            Ok(Found::Unmatched { exe: exe.clone(), via: Via::Shortcut, name: "Game".into(), folder: "C:\\g".into() }),
            &list
        ),
        Outcome::Unmatched { name: "Game".into(), folder: "C:\\g".into() }
    );
    assert_eq!(outcome_of(Ok(Found::Windows { exe, via: Via::Program }), &list), Outcome::Windows);
    assert_eq!(outcome_of(Ok(Found::Unresolved(Unresolved::Missing)), &list), Outcome::Missing);
    // 3.x says the same thing for a shortcut with no target and one that is not a program.
    assert_eq!(outcome_of(Ok(Found::Unresolved(Unresolved::NoTarget)), &list), Outcome::NoTarget);
    assert_eq!(outcome_of(Ok(Found::Unresolved(Unresolved::NotProgram)), &list), Outcome::NoTarget);
    assert!(matches!(
        outcome_of(Err("Only a program (.exe) or a shortcut (.lnk) can be looked up."), &list),
        Outcome::Failed(_)
    ));
    // The list it indexes is the one searched; an index outside it is a failure, not a panic.
    let stale = Found::Matched { exe: "C:\\x\\a.exe".into(), via: Via::Program, program: 9 };
    assert!(matches!(outcome_of(Ok(stale), &list), Outcome::Failed(_)));
}

// ------------------------------------------------------------ the dialog

#[test]
fn it_is_busy_until_the_answer_arrives_and_cannot_be_closed_meanwhile() {
    let mut d = Find::new(r"C:\Games\Old\Game.exe", 7);
    assert!(d.busy());
    assert_eq!(d.update(Msg::Close), vec![]);
    d.update(Msg::Found(7, Outcome::Windows));
    assert!(!d.busy());
    assert_eq!(d.update(Msg::Close), vec![Effect::Close]);
}

#[test]
fn a_match_goes_straight_to_the_uninstall_review_and_asks_nothing_itself() {
    let mut d = Find::new(r"C:\Apps\Acme\acme.exe", 1);
    let effects = d.update(Msg::Found(1, Outcome::Matched { program_id: "acme".into() }));
    assert_eq!(effects, vec![Effect::Remove { program_id: "acme".into() }]);
}

#[test]
fn an_answer_from_another_lookup_or_after_the_first_is_dropped() {
    let mut d = Find::new(r"C:\x\a.exe", 5);
    assert_eq!(d.update(Msg::Found(4, Outcome::Missing)), vec![]);
    assert!(d.busy());
    d.update(Msg::Found(5, Outcome::Missing));
    assert_eq!(d.phase, Phase::Answered(Outcome::Missing));
    // A second answer does not change what the person is reading.
    d.update(Msg::Found(5, Outcome::Windows));
    assert_eq!(d.phase, Phase::Answered(Outcome::Missing));
}

#[test]
fn forced_uninstall_is_offered_only_for_a_file_nothing_installed_owns() {
    let mut d = Find::new(r"D:\Games\Old Game\Game.exe", 1);
    assert_eq!(d.update(Msg::Forced), vec![], "not while looking");
    d.update(Msg::Found(1, Outcome::Unmatched { name: "Game".into(), folder: r"D:\Games\Old Game".into() }));
    assert_eq!(
        d.update(Msg::Forced),
        vec![Effect::Forced { name: "Game".into(), folder: r"D:\Games\Old Game".into() }]
    );
    for other in [Outcome::Windows, Outcome::Missing, Outcome::NoTarget, Outcome::Failed("x".into())] {
        let mut d = Find::new(r"C:\x\a.exe", 1);
        d.update(Msg::Found(1, other));
        assert_eq!(d.update(Msg::Forced), vec![]);
    }
}

#[test]
fn forced_uninstall_is_named_after_the_file_when_the_lookup_gave_no_name() {
    let mut d = Find::new(r"E:\Tools\thing.v2.exe", 1);
    d.update(Msg::Found(1, Outcome::Unmatched { name: "  ".into(), folder: r"E:\Tools".into() }));
    assert_eq!(d.update(Msg::Forced), vec![Effect::Forced { name: "thing.v2".into(), folder: r"E:\Tools".into() }]);
}

// ------------------------------------------------------------ the app

fn opened() -> App {
    let mut app = App::new(Startup { reduced_motion: true, ..Startup::default() });
    let _ = app.update(Message::Navigate(Screen::Applications));
    app.load_applications_fixture(Fixture::Loaded);
    app
}

fn find_generation(app: &App) -> u64 {
    match app.modal() {
        Some(Modal::Find(f)) => f.generation,
        _ => panic!("no Find dialog"),
    }
}

fn answer(app: &mut App, outcome: Outcome) {
    let g = find_generation(app);
    let _ = app.update(Message::Modal(ModalMsg::Find(Msg::Found(g, outcome))));
}

#[test]
fn the_overlay_shows_only_on_the_applications_screen_and_only_without_a_dialog() {
    let mut app = opened();
    assert!(!app.drop_hover());
    let _ = app.update(Message::DropHover(true));
    assert!(app.drop_hover());
    let _ = app.update(Message::DropHover(false));
    assert!(!app.drop_hover());
    let _ = app.update(Message::Navigate(Screen::Dashboard));
    let _ = app.update(Message::DropHover(true));
    assert!(!app.drop_hover(), "other screens do not take a drop");
}

#[test]
fn a_file_that_is_not_a_program_or_shortcut_is_refused_with_a_reason_and_nothing_opens() {
    let mut app = opened();
    let _ = app.update(Message::FileDropped(r"C:\Users\u\Documents\notes.txt".into()));
    assert!(app.modal().is_none());
    assert_eq!(app.toasts().list().len(), 1);
    assert!(app.toasts().list()[0].message.contains("(.exe)"), "{}", app.toasts().list()[0].message);
}

#[test]
fn a_program_whose_real_path_cannot_be_read_is_refused_as_unreadable() {
    let mut app = opened();
    let _ = app.update(Message::FileDropped(r"\\server\share\tool.exe".into()));
    assert!(app.modal().is_none());
    assert_eq!(app.toasts().list().len(), 1);
    assert!(app.toasts().list()[0].message.contains("couldn't read"), "{}", app.toasts().list()[0].message);
}

#[test]
fn dropping_a_program_looks_it_up_and_dropping_elsewhere_or_during_a_dialog_does_nothing() {
    let mut app = opened();
    let task = app.update(Message::FileDropped(r"C:\Games\Old\Game.exe".into()));
    assert!(task.units() > 0, "the lookup runs on a worker");
    assert!(matches!(app.modal(), Some(Modal::Find(f)) if f.path == r"C:\Games\Old\Game.exe" && f.busy()));
    // A second file dropped with the first (3.x takes the first only).
    let again = app.update(Message::FileDropped(r"C:\Games\Other\Other.exe".into()));
    assert_eq!(again.units(), 0);
    assert!(matches!(app.modal(), Some(Modal::Find(f)) if f.path == r"C:\Games\Old\Game.exe"));

    let mut other = opened();
    let _ = other.update(Message::Navigate(Screen::Dashboard));
    let none = other.update(Message::FileDropped(r"C:\Games\Old\Game.exe".into()));
    assert_eq!(none.units(), 0);
    assert!(other.modal().is_none());
}

#[test]
fn a_matched_registry_program_opens_the_ordinary_uninstall_review() {
    let mut app = opened();
    let _ = app.update(Message::FileDropped(r"C:\Program Files\Steam\steam.exe".into()));
    answer(&mut app, Outcome::Matched { program_id: "steam".into() });
    assert!(matches!(app.modal(), Some(Modal::Uninstall(d)) if d.program.id == "steam"));
}

#[test]
fn a_program_the_current_filter_hides_is_still_found() {
    let mut app = opened();
    let _ = app.update(Message::Applications(prune_app::applications::Msg::Query("zzz-nothing-matches".into())));
    assert!(app.applications().rows().next().is_none());
    let _ = app.update(Message::FileDropped(r"C:\Program Files\Steam\steam.exe".into()));
    answer(&mut app, Outcome::Matched { program_id: "steam".into() });
    assert!(matches!(app.modal(), Some(Modal::Uninstall(d)) if d.program.id == "steam"));
}

#[test]
fn a_matched_store_app_opens_the_source_review() {
    let mut app = opened();
    let _ = app.update(Message::FileDropped(r"C:\Program Files\WindowsApps\Paint_11\paint.exe".into()));
    answer(&mut app, Outcome::Matched { program_id: "store:Paint_11".into() });
    assert!(matches!(app.modal(), Some(Modal::Source(s)) if s.program.id == "store:Paint_11"));
}

#[test]
fn a_file_nothing_owns_offers_forced_uninstall_filled_in_with_its_name_and_folder() {
    let mut app = opened();
    let _ = app.update(Message::FileDropped(r"D:\Games\Old Game\Game.exe".into()));
    answer(&mut app, Outcome::Unmatched { name: "Game".into(), folder: r"D:\Games\Old Game".into() });
    assert!(matches!(app.modal(), Some(Modal::Find(f)) if !f.busy()));
    let _ = app.update(Message::Modal(ModalMsg::Find(Msg::Forced)));
    let Some(Modal::Forced(f)) = app.modal() else { panic!("no Forced uninstall") };
    assert_eq!(f.name, "Game");
    assert_eq!(f.folder, r"D:\Games\Old Game");
    assert!(f.ready());
}

#[test]
fn an_answer_that_arrives_after_the_dialog_was_closed_goes_nowhere() {
    let mut app = opened();
    let _ = app.update(Message::FileDropped(r"C:\x\a.exe".into()));
    let g = find_generation(&app);
    // Looking is busy, so Escape cannot close it; once answered it can.
    let _ = app.update(Message::Key(KeyInput::named("Escape")));
    assert!(app.modal().is_some());
    answer(&mut app, Outcome::Windows);
    let _ = app.update(Message::Key(KeyInput::named("Escape")));
    assert!(app.modal().is_none());
    let _ = app.update(Message::Modal(ModalMsg::Find(Msg::Found(g, Outcome::Matched { program_id: "steam".into() }))));
    assert!(app.modal().is_none(), "a late answer must not open a dialog on its own");
}

// ------------------------------------------------------------ drawing

#[test]
fn the_overlay_is_drawn_over_the_page_and_the_rail_is_left_alone() {
    let o = Options::default();
    let mut app = opened();
    let plain = draw(&app, &o);
    let _ = app.update(Message::DropHover(true));
    let shown = draw(&app, &o);
    let at = |img: &prune_app::render::Image, x: u32, y: u32| {
        let i = ((y * img.width + x) * 4) as usize;
        img.rgba[i..i + 4].to_vec()
    };
    // Well inside the page: changed. Inside the collapsed rail: untouched.
    let (px, py) = ((o.scale * 640.0) as u32, (o.scale * 420.0) as u32);
    assert_ne!(at(&plain, px, py), at(&shown, px, py), "the panel tints the page");
    let (rx, ry) = ((o.scale * 30.0) as u32, (o.scale * 420.0) as u32);
    assert_eq!(at(&plain, rx, ry), at(&shown, rx, ry), "the rail is not covered");
    let _ = Point::ORIGIN;
}

/// The refusal is a long sentence: it has to wrap inside its toast, not run
/// off the window's edge. Set `PRUNE_TOAST_PNG` to keep the picture.
#[test]
fn a_refusal_toast_is_drawn_inside_the_window() {
    let o = Options::default();
    let mut app = opened();
    let plain = draw(&app, &o);
    let _ = app.update(Message::FileDropped(r"C:\Users\u\Documents\notes.txt".into()));
    let shown = draw(&app, &o);
    if let Ok(path) = std::env::var("PRUNE_TOAST_PNG") {
        prune_app::render::write_png(std::path::Path::new(&path), &shown).unwrap();
    }
    // The toast sits at the bottom right: something changed there, and the
    // last columns of the window (past the toast's right margin) did not.
    let changed = |x0: u32, x1: u32| {
        let (y0, y1) = ((shown.height as f32 * 0.78) as u32, (shown.height as f32 * 0.93) as u32);
        (y0..y1).any(|y| {
            (x0..x1).any(|x| {
                let i = ((y * plain.width + x) * 4) as usize;
                plain.rgba[i..i + 4] != shown.rgba[i..i + 4]
            })
        })
    };
    assert!(changed(shown.width - 400, shown.width - 40), "the toast is drawn at the bottom right");
    assert!(!changed(shown.width - 12, shown.width), "nothing is drawn past the toast's right margin");
}
