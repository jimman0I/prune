//! The question at first start also asks about updates: whether Prune may
//! install them by itself. Asked once; closing the question changes nothing.
use accesskit::{Role, Toggled};
use prune_app::app::{App, Message, Notice, Startup};
use prune_app::modal::{Modal, ModalMsg};
use prune_app::mode_choice::Msg;
use prune_app::settings::state::is_true;
use prune_core::interface::{Mode, chosen};
use prune_core::settings::Settings;

const NAME: &str = "Update Prune automatically";

fn met(settings: Settings) -> App {
    let mut app = App::new(Startup { settings, reduced_motion: true, ..Startup::default() });
    let _ = app.update(Message::ModeQuestionDue);
    app
}

fn answer(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Modal(ModalMsg::ModeChoice(msg)));
}

fn switches(app: &App) -> (bool, bool) {
    (is_true(app.settings(), "updateCheck"), is_true(app.settings(), "autoInstallUpdates"))
}

/// The switch as a screen reader meets it: ticked, and what is said about it.
fn offered(app: &App) -> Option<(bool, String)> {
    let page = app.access_snapshot().page;
    let (_, node) = page.iter().find(|(_, n)| n.role() == Role::CheckBox && n.label() == Some(NAME))?;
    let about = node.description().unwrap_or_default().to_owned();
    Some((node.toggled() == Some(Toggled::True), about))
}

fn asked_again(app: &mut App) -> bool {
    let _ = app.update(Message::ModeQuestionDue);
    app.modal().is_some() || app.next_notice() == Some(Notice::ModeQuestion)
}

#[test]
fn the_first_start_offers_updates_and_recommends_them() {
    let app = met(Settings::default());
    let (on, about) = offered(&app).expect("no switch about updates");
    assert!(on);
    assert!(about.starts_with("Recommended. ") && about.contains("GitHub"), "{about}");
    assert_eq!(switches(&app), (false, false), "nothing is on until the question is answered");
}

#[test]
fn saying_yes_turns_checking_and_installing_on_once_and_for_all() {
    let mut app = met(Settings::default());
    answer(&mut app, Msg::Continue);
    assert_eq!(switches(&app), (true, true));
    assert!(app.modal().is_none() && !asked_again(&mut app));
}

#[test]
fn saying_no_leaves_them_off() {
    let mut app = met(Settings::default());
    answer(&mut app, Msg::Updates(false));
    assert_eq!(offered(&app).map(|o| o.0), Some(false));
    answer(&mut app, Msg::Continue);
    assert_eq!(switches(&app), (false, false));
    assert!(!asked_again(&mut app));
}

#[test]
fn saying_no_keeps_a_daily_check_that_was_already_on() {
    let mut settings = Settings::default();
    settings.set_rest("updateCheck", true.into());
    let mut app = met(settings);
    answer(&mut app, Msg::Updates(false));
    answer(&mut app, Msg::Continue);
    assert_eq!(switches(&app), (true, false));
}

#[test]
fn closing_the_question_changes_nothing_about_updates_and_does_not_ask_again() {
    let mut app = met(Settings::default());
    answer(&mut app, Msg::Close);
    assert_eq!(switches(&app), (false, false));
    assert!(!asked_again(&mut app));
}

#[test]
fn someone_who_chose_a_mode_before_is_still_asked_about_updates() {
    let mut settings = Settings::default();
    settings.set_rest("interfaceMode", "simple".into());
    let mut app = met(settings);
    assert!(matches!(app.modal(), Some(Modal::ModeChoice(d)) if d.picked == Mode::Simple));
    answer(&mut app, Msg::Continue);
    assert_eq!((chosen(app.settings()), switches(&app)), (Some(Mode::Simple), (true, true)));
}
