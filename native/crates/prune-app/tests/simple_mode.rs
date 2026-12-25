//! Simple mode in the window: which screens the side bar lists, what Ctrl+N
//! goes to, and what the list of shortcuts says.
use prune_app::app::{App, KeyInput, Message, Startup};
use prune_app::rail::Stop;
use prune_app::screen::Screen;
use prune_app::settings::Msg as Set;
use prune_core::interface::Mode;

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
fn simple_lists_four_screens_and_the_bug_report() {
    let mut a = app();
    assert_eq!(a.stops(), Stop::ORDER, "nobody has chosen: everything");
    choose(&mut a, "simple");
    assert_eq!(names(&a), ["Dashboard", "Applications", "Free up space", "Report a bug", "Settings"]);
    choose(&mut a, "full");
    assert_eq!(a.stops(), Stop::ORDER);
}

#[test]
fn ctrl_and_a_number_counts_the_rows_that_are_there() {
    let mut a = app();
    choose(&mut a, "simple");
    ctrl(&mut a, 3);
    assert_eq!(a.screen(), Screen::DeepClean);
    ctrl(&mut a, 4);
    assert_eq!(a.screen(), Screen::Settings);
    ctrl(&mut a, 2);
    ctrl(&mut a, 7);
    assert_eq!(a.screen(), Screen::Applications, "there is no seventh row");
}

#[test]
fn a_screen_the_side_bar_leaves_out_can_still_be_opened() {
    let mut a = app();
    choose(&mut a, "simple");
    let _ = a.update(Message::Navigate(Screen::Quarantine));
    assert_eq!(a.screen(), Screen::Quarantine);
    assert!(a.access_snapshot().nav.iter().all(|(_, open)| !open), "no row claims to be it");
}

#[test]
fn every_mode_lists_its_screens_in_the_order_of_the_full_side_bar() {
    for mode in [Mode::Simple, Mode::Full] {
        let listed = Screen::listed(mode);
        assert!(listed.windows(2).all(|w| w[0].index() < w[1].index()));
        assert_eq!(listed.last(), Some(&Screen::Settings));
    }
}
