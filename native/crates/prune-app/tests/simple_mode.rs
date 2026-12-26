//! Simple mode in the window: which screens the side bar lists, what Ctrl+N
//! goes to, and what the list of shortcuts says.
use prune_app::app::{App, KeyInput, Message, Notice, Startup};
use prune_app::modal::{Modal, ModalMsg};
use prune_app::mode_choice;
use prune_app::rail::Stop;
use prune_app::screen::Screen;
use prune_app::settings::Msg as Set;
use prune_app::settings::blocks::{Block, Control};
use prune_core::interface::{Mode, Modules, chosen};
use prune_core::settings::{Settings, begin};

fn app() -> App {
    App::new(Startup { reduced_motion: true, ..Startup::default() })
}

fn choose(app: &mut App, mode: &str) {
    let _ = app.update(Message::Settings(Set::Set("interfaceMode", mode.into())));
}

fn ctrl(app: &mut App, n: usize) {
    let _ = app.update(Message::Key(KeyInput::ctrl(&n.to_string(), &format!("Digit{n}"))));
}

fn names(app: &App) -> Vec<String> {
    app.access_snapshot().nav.into_iter().map(|(name, _)| name).collect()
}

#[test]
fn simple_lists_the_same_screens_as_full_and_names_one_plainly() {
    let mut a = app();
    let full = a.stops();
    assert_eq!(full, Stop::order(false, a.modules()), "everything that is on");
    let named = names(&a);
    choose(&mut a, "simple");
    assert_eq!(a.stops(), full, "Simple differs in help, not in features");
    let plain: Vec<String> = named.iter().map(|n| n.replace("Deep Clean", "Free up space")).collect();
    assert_eq!(names(&a), plain);
    assert!(plain.contains(&"Disk Map".to_owned()) && plain.contains(&"Startup".to_owned()));
}

#[test]
fn ctrl_and_a_number_goes_to_the_same_screen_in_both() {
    for mode in ["simple", "full"] {
        let mut a = app();
        choose(&mut a, mode);
        let listed = Screen::listed(a.modules());
        ctrl(&mut a, 2);
        assert_eq!(a.screen(), listed[1], "{mode}");
    }
}

#[test]
fn a_screen_the_side_bar_leaves_out_can_still_be_opened() {
    let mut a = app();
    let _ = a.update(Message::Settings(Set::Set("moduleQuarantine", false.into())));
    let _ = a.update(Message::Navigate(Screen::Quarantine));
    assert_eq!(a.screen(), Screen::Quarantine);
    assert!(a.access_snapshot().nav.iter().all(|(_, open)| !open), "no row claims to be it");
}

#[test]
fn the_side_bar_keeps_its_order() {
    let listed = Screen::listed(Modules::ALL);
    assert!(listed.windows(2).all(|w| w[0].index() < w[1].index()));
    assert_eq!(listed.last(), Some(&Screen::Settings));
}

// ------------------------------------------------------------- the one question

fn met(settings: Settings) -> App {
    App::new(Startup { settings, reduced_motion: true, ..Startup::default() })
}

fn asked(app: &App) -> Option<Mode> {
    match app.modal() {
        Some(Modal::ModeChoice(d)) => Some(d.picked),
        _ => None,
    }
}

fn answer(app: &mut App, msg: mode_choice::Msg) {
    let _ = app.update(Message::Modal(ModalMsg::ModeChoice(msg)));
}

#[test]
fn an_update_has_full_selected_and_a_first_start_simple() {
    for (settings, selected) in [(Settings::default(), Mode::Full), (begin("en-US", false), Mode::Simple)] {
        let mut a = met(settings);
        assert_eq!(a.next_notice(), Some(Notice::ModeQuestion));
        let _ = a.update(Message::ModeQuestionDue);
        assert_eq!(asked(&a), Some(selected));
    }
}

#[test]
fn the_answer_is_kept_and_not_asked_again() {
    let mut a = met(Settings::default());
    let _ = a.update(Message::ModeQuestionDue);
    answer(&mut a, mode_choice::Msg::Pick(Mode::Simple));
    assert_eq!((asked(&a), a.mode()), (Some(Mode::Simple), Mode::Full), "picking is not yet answering");
    answer(&mut a, mode_choice::Msg::Continue);
    assert!(a.modal().is_none());
    assert_eq!((chosen(a.settings()), a.mode()), (Some(Mode::Simple), Mode::Simple));
    let _ = a.update(Message::ModeQuestionDue);
    assert!(a.modal().is_none());
}

#[test]
fn closing_keeps_the_suggested_one() {
    let mut a = met(Settings::default());
    let _ = a.update(Message::ModeQuestionDue);
    answer(&mut a, mode_choice::Msg::Pick(Mode::Simple));
    answer(&mut a, mode_choice::Msg::Close);
    assert_eq!(chosen(a.settings()), Some(Mode::Full));
}

/// What is new comes after it, so "Show me" leads through the chosen side bar.
#[test]
fn the_question_comes_before_whats_new() {
    let mut settings = Settings::default();
    settings.set_rest("lastSeenVersion", "3.3.0".into());
    let mut a = met(settings);
    assert_eq!(a.next_notice(), Some(Notice::ModeQuestion));
    let _ = a.update(Message::ModeQuestionDue);
    answer(&mut a, mode_choice::Msg::Continue);
    assert_eq!(a.next_notice(), Some(Notice::WhatsNew));
}

#[test]
fn settings_has_the_choice_under_general() {
    let mut a = met(Settings::default());
    let _ = a.update(Message::Navigate(Screen::Settings));
    let chips = |a: &App| -> Vec<(String, bool, Set)> {
        let panels = prune_app::settings::tabs::panels(a.settings_page(), &a.settings_ctx());
        let rows = panels.into_iter().flat_map(|p| p.0).filter_map(|(_, b)| match b {
            Block::Row(r) if r.title == "Mode" => r.control,
            _ => None,
        });
        rows.flat_map(|c| match c {
            Control::Chips(all) => all.into_iter().map(|c| (c.word, c.on, c.msg)).collect(),
            _ => Vec::new(),
        })
        .collect()
    };
    let before = chips(&a);
    assert_eq!(before.iter().map(|c| (c.0.as_str(), c.1)).collect::<Vec<_>>(), [("Simple", false), ("Full", true)]);
    let _ = a.update(Message::Settings(before[0].2.clone()));
    assert_eq!(a.mode(), Mode::Simple);
    assert!(chips(&a)[0].1);
}
