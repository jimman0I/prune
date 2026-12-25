//! "Recommended" for startup programs: one list with reasons, which the person
//! confirms. Nothing is switched before that, and it goes through the same
//! switch as a single entry, so each can be turned back on.
use std::sync::Arc;

use prune_app::app::{App, Message, Startup};
use prune_app::dashboard::state::Msg as Board;
use prune_app::modal::{Modal, ModalMsg};
use prune_app::screen::Screen;
use prune_app::settings::Msg as Set;
use prune_app::startup::picks;
use prune_app::startup::state::Msg;
use prune_core::startup::model::{Item, Source};

fn entry(name: &str, file: &str, publisher: &str) -> Item {
    let path = format!(r"C:\made-up\{name}\{file}");
    Item {
        id: name.into(),
        name: name.into(),
        approved_name: name.into(),
        command: path.clone(),
        executable: Some(path),
        publisher: Some(publisher.into()),
        source: Source::Registry,
        location: "Run".into(),
        exists: Some(true),
        enabled: true,
        ..Item::default()
    }
}

fn items() -> Vec<Item> {
    vec![
        entry("Steam", "steam.exe", "Valve Corporation"),
        entry("Discord", "Discord.exe", "Discord Inc."),
        entry("Audio driver", "RtkAudUService64.exe", "Realtek Semiconductor"),
    ]
}

fn app(mode: &str) -> App {
    let mut a = App::new(Startup { reduced_motion: true, ..Startup::default() });
    let _ = a.update(Message::Settings(Set::Set("interfaceMode", mode.into())));
    a
}

/// On `screen`, with the list read.
fn read(mode: &str, screen: Screen, list: Vec<Item>) -> App {
    let mut a = app(mode);
    // Away and back, so that the screen is opened and not only already there.
    let _ = a.update(Message::Navigate(Screen::Settings));
    let _ = a.update(Message::Navigate(screen));
    let _ = a.update(Message::Startup(Msg::Loaded(1, Ok(Arc::new(list)))));
    a
}

fn names(a: &App) -> String {
    let snap = a.access_snapshot();
    snap.page.iter().map(|n| format!("{n:?}\n")).collect()
}

fn ask(a: &mut App, msg: picks::Msg) {
    let _ = a.update(Message::Modal(ModalMsg::StartupPicks(msg)));
}

fn on(a: &App) -> Vec<&str> {
    a.startup().list().iter().filter(|i| i.enabled).map(|i| i.name.as_str()).collect()
}

#[test]
fn the_button_is_there_only_when_something_can_wait() {
    assert!(names(&read("full", Screen::Startup, items())).contains("Recommended"));
    let only_driver = vec![items().remove(2)];
    assert!(!names(&read("full", Screen::Startup, only_driver)).contains("Recommended"));
}

#[test]
fn the_list_says_why_and_changes_nothing_until_confirmed() {
    let mut a = read("full", Screen::Startup, items());
    let _ = a.update(Message::Startup(Msg::Recommended));
    let Some(Modal::StartupPicks(d)) = a.modal() else { panic!("no list") };
    let listed: Vec<(&str, bool)> = d.lines.iter().map(|l| (l.name.as_str(), l.ticked)).collect();
    assert_eq!(listed, [("Steam", true), ("Discord", true)], "the driver is never offered");
    assert_eq!(on(&a).len(), 3);
    ask(&mut a, picks::Msg::Close);
    assert!(a.modal().is_none());
    assert_eq!(on(&a).len(), 3);
}

#[test]
fn only_the_ticked_ones_are_turned_off() {
    let mut a = read("full", Screen::Startup, items());
    let _ = a.update(Message::Startup(Msg::Recommended));
    ask(&mut a, picks::Msg::Tick("Discord".into()));
    ask(&mut a, picks::Msg::TurnOff);
    assert!(a.modal().is_none());
    assert_eq!(on(&a), ["Discord", "Audio driver"]);
}

#[test]
fn simple_mode_offers_it_on_the_dashboard() {
    let mut a = read("simple", Screen::Dashboard, items());
    assert!(names(&a).contains("Startup programs that can wait: 2"), "{}", names(&a));
    let _ = a.update(Message::Dashboard(Board::ReviewStartup));
    assert!(matches!(a.modal(), Some(Modal::StartupPicks(_))));
    let mut full = read("full", Screen::Startup, items());
    let _ = full.update(Message::Navigate(Screen::Dashboard));
    assert!(!names(&full).contains("can wait"));
}
