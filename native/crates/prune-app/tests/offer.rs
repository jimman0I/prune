//! The Games shelf and the Game analyzer each offer the other once.
use prune_app::app::{App, Message, Startup};
use prune_app::features;
use prune_app::modal::{Modal, ModalMsg};
use prune_app::offer::Msg;
use prune_app::screen::Screen;

fn app() -> App {
    let settings = prune_core::settings::begin("en-US", false);
    let mut a = App::new(Startup { settings, reduced_motion: true, ..Startup::default() });
    let _ = a.update(Message::Navigate(Screen::Features));
    a
}

fn add(a: &mut App, screen: Screen) {
    let _ = a.update(Message::Features(features::Msg::Add(screen)));
}

fn offered(a: &App) -> Option<Screen> {
    match a.modal() {
        Some(Modal::Offer(offer)) => Some(offer.screen),
        _ => None,
    }
}

#[test]
fn the_shelf_offers_the_analyzer_once_whatever_the_answer() {
    let mut a = app();
    add(&mut a, Screen::Games);
    assert_eq!(offered(&a), Some(Screen::GameAnalyzer));
    let _ = a.update(Message::Modal(ModalMsg::Offer(Msg::Close)));
    assert!(offered(&a).is_none() && !a.modules().game_analyzer);
    let _ = a.update(Message::Features(features::Msg::Remove(Screen::Games)));
    add(&mut a, Screen::Games);
    assert_eq!(offered(&a), None);
}

#[test]
fn saying_yes_adds_the_other_and_it_does_not_offer_back() {
    let mut a = app();
    add(&mut a, Screen::GameAnalyzer);
    assert_eq!(offered(&a), Some(Screen::Games));
    let _ = a.update(Message::Modal(ModalMsg::Offer(Msg::Add)));
    assert!(a.modules().games);
    assert_eq!(offered(&a), None);
}

#[test]
fn nothing_is_offered_when_both_are_there() {
    let mut a = app();
    add(&mut a, Screen::Games);
    let _ = a.update(Message::Modal(ModalMsg::Offer(Msg::Add)));
    let _ = a.update(Message::Features(features::Msg::Remove(Screen::GameAnalyzer)));
    add(&mut a, Screen::GameAnalyzer);
    assert_eq!(offered(&a), None);
}
