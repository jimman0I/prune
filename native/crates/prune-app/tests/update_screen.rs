//! The update screen: what the side bar's button opens, and what its buttons do.
//! Tasks are dropped: nothing is downloaded and no installer is started.
#![cfg(windows)]
use prune_app::access::Command;
use prune_app::app::{App, Message, Startup};
use prune_app::screen::Screen;
use prune_app::settings::Msg as Set;
use prune_app::update_button::{Msg, Phase};
use prune_core::updates::{Found, Note};

fn offered(installed: bool) -> App {
    let mut a = App::new(Startup { reduced_motion: true, ..Startup::default() });
    a.set_installed(installed);
    let _ = a.update(Message::Settings(Set::Set("updateCheck", true.into())));
    let notes = vec![Note::Heading("Added".into()), Note::Item("A games shelf.".into())];
    let _ = a.update(Message::Settings(Set::Checked(Ok(Found { latest: [4, 1, 0], newer: true, notes }))));
    a
}

fn page(a: &App) -> String {
    a.access_snapshot().page.iter().map(|n| format!("{n:?}\n")).collect()
}

/// Presses the page's button of this name, as a screen reader would.
fn press(a: &mut App, name: &str) {
    let found = a.access_snapshot().page.into_iter().find(|(_, n)| n.label() == Some(name));
    let (id, _) = found.unwrap_or_else(|| panic!("no {name} in {}", page(a)));
    let _ = a.update(Message::Access(Command::Press(id)));
}

#[test]
fn the_side_bar_button_opens_the_screen_and_downloads_nothing_by_itself() {
    let mut a = offered(true);
    let _ = a.update(Message::Update(Msg::Show));
    assert!(a.update_is_open());
    assert_eq!(a.offered_update().unwrap().phase, Phase::Idle);
    let snapshot = a.access_snapshot();
    assert_eq!(snapshot.heading, "Prune 4.1.0");
    assert_eq!(snapshot.summary, format!("You have {}", env!("CARGO_PKG_VERSION")));
    let current: Vec<&str> = snapshot.nav.iter().filter(|(_, on)| *on).map(|(n, _)| n.as_str()).collect();
    assert_eq!(current, ["Update to Prune 4.1.0"], "the side bar says where you are");
    for words in ["Added", "A games shelf.", "Update now", "Later"] {
        assert!(page(&a).contains(words), "{words}: {}", page(&a));
    }
    press(&mut a, "Update now");
    assert_eq!(a.offered_update().unwrap().phase, Phase::Downloading(0));
    assert!(a.update_is_open() && page(&a).contains("Downloading Prune 4.1.0"));
    assert!(!page(&a).contains("Update now"), "one download at a time");
}

#[test]
fn later_and_any_other_screen_leave_it() {
    let mut a = offered(true);
    let _ = a.update(Message::Update(Msg::Show));
    press(&mut a, "Later");
    assert!(!a.update_is_open());
    for screen in [Screen::Settings, Screen::Dashboard] {
        let _ = a.update(Message::Update(Msg::Show));
        // The screen it was opened over is one of these two.
        let _ = a.update(Message::Navigate(screen));
        assert!(!a.update_is_open(), "{screen:?}");
    }
    let _ = a.update(Message::Update(Msg::Show));
    let _ = a.update(Message::Settings(Set::Set("updateCheck", false.into())));
    assert!(!a.update_is_open(), "there is no update to show");
}

#[test]
fn a_failure_is_said_on_the_screen_with_what_can_be_done() {
    let mut a = offered(true);
    let _ = a.update(Message::Update(Msg::Show));
    a.set_update_phase(Phase::Failed("Couldn't reach GitHub.".into()));
    for words in ["Couldn't update to 4.1.0", "Couldn't reach GitHub.", "Try again", "Open the download page"] {
        assert!(page(&a).contains(words), "{words}: {}", page(&a));
    }
    press(&mut a, "Try again");
    assert_eq!(a.offered_update().unwrap().phase, Phase::Downloading(0));
}

#[test]
fn a_copy_no_installer_put_here_is_offered_the_page() {
    let mut a = offered(false);
    let _ = a.update(Message::Update(Msg::Show));
    assert!(page(&a).contains("Open the download page") && !page(&a).contains("Update now"));
    a.set_update_phase(Phase::Ready);
    a.set_installed(true);
    assert!(page(&a).contains("Restart to update"));
}
