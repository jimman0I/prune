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
use prune_core::riot_hours::{Hours, Riot};
use prune_core::similar_photos::Picture;

fn game(id: &str, name: &str, size: u64, minutes: u64) -> Game {
    Game {
        launcher: Launcher::Steam,
        id: id.into(),
        name: name.into(),
        folder: None,
        size: Some(size),
        minutes: Some(minutes),
        recent: None,
        last_played: Some(1_700_000_000),
        program: None,
        riot: None,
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

#[test]
fn a_game_opens_to_its_own_page_and_back() {
    let mut a = app();
    let _ = a.update(Message::Navigate(Screen::Games));
    let _ = a.update(Message::Games(Msg::Loaded(1, Ok(found()))));
    press(&mut a, "Details: Sample Quest");
    let all = said(&a).join("\n");
    for part in ["Sample Quest", "Steam", "Total play time: 1 h 30 min", "Of all your play time: 94%", "Last played: "]
    {
        assert!(all.contains(part), "{part}: {all}");
    }
    assert!(!all.contains("Sample Tale"), "one game at a time: {all}");
    press(&mut a, "Back");
    assert!(said(&a).join("\n").contains("Sample Tale"));
    // The rail's own press is a way back too.
    press(&mut a, "Details: Sample Quest");
    let _ = a.update(Message::Navigate(Screen::Games));
    assert!(said(&a).join("\n").contains("Details: Sample Tale"), "{:?}", said(&a));
}

#[test]
fn a_game_with_no_record_of_time_says_so() {
    let mut a = app();
    let _ = a.update(Message::Navigate(Screen::Games));
    let mut riot = game("league", "Sample League", 1_000, 0);
    (riot.launcher, riot.minutes, riot.last_played) = (Launcher::Riot, None, None);
    let _ = a.update(Message::Games(Msg::Loaded(1, Ok(Arc::new(vec![riot])))));
    press(&mut a, "Details: Sample League");
    let all = said(&a).join("\n");
    assert!(all.contains("Riot keeps no record of play time on this PC."), "{all}");
    assert!(!all.contains("Total play time"), "no time is not a time of nothing: {all}");
}

#[test]
fn the_last_two_weeks_are_shown_only_while_they_still_are_the_last_two_weeks() {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    for (last, shown) in [(now - 86_400, true), (now - 40 * 86_400, false)] {
        let mut a = app();
        let _ = a.update(Message::Navigate(Screen::Games));
        let mut one = game("10", "Sample Quest", 5_000, 600);
        (one.recent, one.last_played) = (Some(120), Some(last));
        let _ = a.update(Message::Games(Msg::Loaded(1, Ok(Arc::new(vec![one])))));
        press(&mut a, "Details: Sample Quest");
        let all = said(&a).join("\n");
        assert_eq!(all.contains("Last two weeks: 2 h 0 min"), shown, "{all}");
    }
}

fn league() -> Game {
    Game {
        riot: Some(Riot::League),
        launcher: Launcher::Riot,
        minutes: None,
        last_played: None,
        ..game("lol", "League of Legends", 1, 0)
    }
}

#[test]
fn a_riot_games_time_comes_from_prunes_own_record() {
    let mut s = Games::default();
    s.opened();
    s.update(Msg::Loaded(1, Ok(Arc::new(vec![league()]))));
    s.shelve(&[]);
    assert_eq!(s.shelf[0].minutes, None);
    let mut hours = Hours::default();
    hours.type_in(Riot::League, 1_250 * 60, 1_800_000_000);
    s.update(Msg::Hours(Arc::new(hours)));
    s.shelve(&[]);
    assert_eq!(s.shelf[0].minutes, Some(75_000));
}

#[test]
fn a_typed_total_is_saved_once_it_reads_as_hours() {
    let mut s = Games::default();
    s.update(Msg::TypeHours(" 1,234 ".into()));
    assert_eq!(s.update(Msg::SaveHours(Riot::Tft)), [Effect::SaveHours(Riot::Tft, 1_234 * 60)]);
    assert!(s.typed.is_empty(), "the box is cleared for what is saved");
    s.update(Msg::TypeHours("lots".into()));
    assert_eq!(s.update(Msg::SaveHours(Riot::Tft)), []);
    for (text, minutes) in [
        ("840.5", Some(840 * 60)),
        ("1.234", Some(1_234 * 60)),
        ("12,5", Some(12 * 60)),
        ("2 000", Some(120_000)),
        ("", None),
        ("999999999", None),
    ] {
        assert_eq!(prune_app::games::minutes_typed(text), minutes, "{text}");
    }
}

#[test]
fn leagues_own_page_asks_for_the_total_from_before() {
    let mut a = app();
    let _ = a.update(Message::Navigate(Screen::Games));
    let _ = a.update(Message::Games(Msg::Loaded(1, Ok(Arc::new(vec![league()])))));
    let _ = a.update(Message::Games(Msg::Open(Launcher::Riot, "lol".into())));
    let page = said(&a).join("\n");
    assert!(page.contains("Hours from before Prune"), "{page}");
    assert!(page.contains("Save"), "{page}");
}
