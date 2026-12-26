//! The Games module: what each press asks for and what the screen says. No
//! launcher is read here; the work it asks for is looked at, not done.
use std::sync::Arc;

use accesskit::Role;
use prune_app::app::{App, Message, Startup};
use prune_app::applications::{self, Delivery};
use prune_app::games::{Effect, Games, Msg};
use prune_app::screen::Screen;
use prune_core::games::{Game, Launcher, Order};
use prune_core::programs::loader::Stage;
use prune_core::programs::model::Program;
use prune_core::similar_photos::Picture;

fn game(id: &str, name: &str, size: u64, minutes: u64) -> Game {
    Game {
        launcher: Launcher::Steam,
        id: id.into(),
        name: name.into(),
        folder: None,
        size: Some(size),
        minutes: Some(minutes),
        last_played: Some(1_700_000_000),
        program: None,
    }
}

fn found() -> Arc<Vec<Game>> {
    Arc::new(vec![game("10", "Sample Quest", 5_000_000_000, 90), game("20", "Sample Tale", 9_000_000_000, 6)])
}

fn names(shelf: &[Game]) -> Vec<&str> {
    shelf.iter().map(|g| g.name.as_str()).collect()
}

#[test]
fn every_opening_reads_again_and_only_the_latest_answer_counts() {
    let mut s = Games::default();
    assert_eq!(s.opened(), [Effect::Read(1)]);
    assert_eq!(s.update(Msg::Refresh), [Effect::Read(2)]);
    s.update(Msg::Loaded(1, Ok(found())));
    assert!(s.found.is_none(), "an answer that was overtaken");
    s.update(Msg::Loaded(2, Ok(found())));
    s.shelve(&[]);
    assert_eq!(names(&s.shelf), ["Sample Tale", "Sample Quest"], "biggest first");
    assert_eq!(s.opened(), [Effect::Read(3)]);
    assert_eq!(s.shelf.len(), 2, "what was read stays up while it is read again");
}

#[test]
fn the_order_is_chosen_and_uninstall_is_the_program_lists() {
    let mut s = Games::preview();
    assert!(s.shelf.len() >= 3 && s.order == Order::Size);
    let biggest = s.shelf[0].name.clone();
    s.update(Msg::Sort(Order::MostPlayed));
    assert_ne!(s.shelf[0].name, biggest);
    assert!(s.shelf.windows(2).all(|w| w[0].minutes >= w[1].minutes || w[1].minutes.is_none()));
    assert_eq!(s.update(Msg::Uninstall("entry".into())), [Effect::Uninstall("entry".into())]);
}

fn app() -> App {
    let mut settings = prune_core::settings::begin("en-US", false);
    settings.set_rest("moduleGames", true.into());
    App::new(Startup { settings, reduced_motion: true, ..Startup::default() })
}

fn said(a: &App) -> Vec<String> {
    let words = |n: &accesskit::Node| {
        let text = if n.role() == Role::Label { n.value() } else { n.label() };
        text.unwrap_or_default().to_owned()
    };
    a.access_snapshot().page.iter().map(|(_, n)| words(n)).collect()
}

fn press(a: &mut App, part: &str) {
    let snap = a.access_snapshot();
    let id = snap.page.iter().find(|(_, n)| n.label().is_some_and(|l| l.contains(part))).map(|(id, _)| *id);
    let id = id.unwrap_or_else(|| panic!("no {part:?} in {:?}", said(a)));
    let _ = a.update(Message::Access(prune_app::access::Command::Press(id)));
}

#[test]
fn each_game_offers_the_uninstall_its_entry_has() {
    let mut a = app();
    let _ = a.update(Message::Navigate(Screen::Games));
    let entry = Program {
        id: "a".into(),
        name: "Sample Quest".into(),
        uninstall_string: Some("\"C:\\Steam\\steam.exe\" steam://uninstall/10".into()),
        ..Program::default()
    };
    let list = Delivery::new(Stage::List(vec![entry]));
    let _ = a.update(Message::Applications(applications::Msg::Stage(list)));
    let _ = a.update(Message::Games(Msg::Loaded(1, Ok(found()))));
    assert!(said(&a).iter().any(|w| w.contains("Sample Quest") && w.contains("1.5")), "{:?}", said(&a));
    assert!(a.modal().is_none());
    press(&mut a, "Uninstall: Sample Quest");
    assert!(a.modal().is_some(), "the same review as in Applications");
}

#[test]
fn a_game_with_no_entry_says_where_to_remove_it() {
    let mut a = app();
    let _ = a.update(Message::Navigate(Screen::Games));
    let _ = a.update(Message::Games(Msg::Loaded(1, Ok(found()))));
    assert!(said(&a).iter().any(|w| w.contains("Remove it from Steam")), "{:?}", said(&a));
    assert!(!said(&a).iter().any(|w| w.starts_with("Uninstall:")));
}

#[test]
fn the_top_of_the_screen_adds_up_the_time_played() {
    let mut a = app();
    let _ = a.update(Message::Navigate(Screen::Games));
    let _ = a.update(Message::Games(Msg::Loaded(1, Ok(found()))));
    let all = said(&a).join("\n");
    assert!(all.contains("Total play time: 1 h 36 min"), "{all}");
    assert!(all.contains("Sample Quest 94%, Sample Tale 6%"), "{all}");
    // Both were last played years ago.
    assert!(all.contains("Not played in 6 months: 2"), "{all}");
}

#[test]
fn posters_are_asked_for_once_and_kept() {
    let mut s = Games::default();
    s.opened();
    let wanted = |ids: &[&str]| vec![Effect::Posters(ids.iter().map(|i| (*i).to_owned()).collect())];
    assert_eq!(s.update(Msg::Loaded(1, Ok(found()))), wanted(&["10", "20"]));
    let dot = Picture { width: 1, height: 1, rgba: vec![0; 4] };
    s.update(Msg::Posters(Arc::new(vec![("10".into(), dot)])));
    assert!(s.posters.contains_key("10"));
    s.opened();
    assert_eq!(s.update(Msg::Loaded(2, Ok(found()))), wanted(&["20"]));
}
