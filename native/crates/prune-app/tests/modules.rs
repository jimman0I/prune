//! The optional features: one card each on the More features tab, which adds
//! the screen to the side bar or takes it out, and shows it with made-up data
//! first. Nothing about how files are removed changes.
use accesskit::Role;
use prune_app::app::{App, KeyInput, Message, Startup};
use prune_app::screen::Screen;
use prune_app::settings::Msg as Set;
use prune_core::settings::{Settings, begin};
use serde_json::json;

fn app(settings: Settings) -> App {
    App::new(Startup { settings, reduced_motion: true, ..Startup::default() })
}

fn set(a: &mut App, key: &'static str, on: bool) {
    let _ = a.update(Message::Settings(Set::Set(key, json!(on))));
}

fn names(a: &App) -> Vec<String> {
    a.access_snapshot().nav.into_iter().map(|(name, _)| name).collect()
}

fn has(a: &App, name: &str) -> bool {
    names(a).iter().any(|n| n == name)
}

fn ctrl(a: &mut App, n: usize) {
    let _ = a.update(Message::Key(KeyInput::ctrl(&n.to_string(), &format!("Digit{n}"))));
}

#[test]
fn someone_who_updates_keeps_both_and_a_new_install_starts_without_them() {
    let old = app(Settings::default());
    assert!(has(&old, "Duplicates") && has(&old, "Quarantine"), "{:?}", names(&old));
    let new = app(begin("en-US", false));
    assert!(!has(&new, "Duplicates") && !has(&new, "Quarantine"), "{:?}", names(&new));
}

#[test]
fn each_switch_puts_its_screen_in_the_side_bar_or_takes_it_out() {
    let mut a = app(Settings::default());
    set(&mut a, "moduleDuplicates", false);
    assert!(!has(&a, "Duplicates") && has(&a, "Quarantine"));
    set(&mut a, "moduleQuarantine", false);
    assert!(!has(&a, "Quarantine"));
    set(&mut a, "moduleDuplicates", true);
    assert!(has(&a, "Duplicates") && !has(&a, "Quarantine"));
}

#[test]
fn ctrl_and_a_number_counts_what_is_listed() {
    let mut a = app(Settings::default());
    set(&mut a, "moduleQuarantine", false);
    ctrl(&mut a, 4);
    assert_eq!(a.screen(), Screen::Startup);
}

#[test]
fn a_screen_that_is_switched_off_still_opens_by_a_link() {
    let mut a = app(begin("en-US", false));
    let _ = a.update(Message::Navigate(Screen::Quarantine));
    assert_eq!(a.screen(), Screen::Quarantine);
    assert!(a.access_snapshot().nav.iter().all(|(_, open)| !open), "no row claims to be it");
}

// The way back to what was removed does not depend on the module.
#[test]
fn past_cleanups_are_one_press_away_from_deep_clean_and_applications() {
    for screen in [Screen::DeepClean, Screen::Applications] {
        let mut a = app(begin("en-US", false));
        let _ = a.update(Message::Settings(Set::Set("interfaceMode", "full".into())));
        let _ = a.update(Message::Navigate(screen));
        let page: String = a.access_snapshot().page.iter().map(|n| format!("{n:?}\n")).collect();
        assert!(page.contains("Recently removed"), "{screen:?}: {page}");
    }
}

/* ------------------------------------------------------- the tab's cards */

const FEATURES: [(&str, Screen); 4] = [
    ("Duplicates", Screen::Duplicates),
    ("Quarantine", Screen::Quarantine),
    ("Broken shortcuts", Screen::BrokenShortcuts),
    ("Installer", Screen::Installer),
];

fn new_install(mode: &str) -> App {
    let mut a = app(begin("en-US", false));
    let _ = a.update(Message::Settings(Set::Set("interfaceMode", mode.into())));
    let _ = a.update(Message::Navigate(Screen::Features));
    a
}

fn said(a: &App) -> Vec<String> {
    let words = |n: &accesskit::Node| {
        let text = if n.role() == Role::Label { n.value() } else { n.label() };
        text.unwrap_or_default().to_owned()
    };
    a.access_snapshot().page.iter().map(|(_, n)| words(n)).collect()
}

fn page(a: &App) -> String {
    said(a).join("\n")
}

fn press(a: &mut App, name: &str) {
    let snap = a.access_snapshot();
    let id = snap.page.iter().find(|(_, n)| n.label() == Some(name)).map(|(id, _)| *id);
    let id = id.unwrap_or_else(|| panic!("no {name:?} in {:?}", said(a)));
    let _ = a.update(Message::Access(prune_app::access::Command::Press(id)));
}

#[test]
fn more_features_is_listed_in_both_modes_and_has_a_card_for_each() {
    for mode in ["simple", "full"] {
        let a = new_install(mode);
        assert!(has(&a, "More features"), "{mode}: {:?}", names(&a));
        let page = page(&a);
        for (name, _) in FEATURES {
            assert!(page.contains(&format!("Preview: {name}")), "{mode}: {page}");
            assert!(page.contains(&format!("Add: {name}")), "{mode}: {page}");
        }
        assert!(page.contains("More features are coming"), "{mode}: {page}");
    }
}

#[test]
fn settings_has_no_modules_tab() {
    let mut a = app(Settings::default());
    let _ = a.update(Message::Navigate(Screen::Settings));
    assert!(!page(&a).contains("Modules"), "{}", page(&a));
}

#[test]
fn add_puts_the_tab_in_the_side_bar_and_remove_takes_it_out_again() {
    for (name, screen) in FEATURES {
        let mut a = new_install("full");
        press(&mut a, &format!("Add: {name}"));
        assert_eq!(a.screen(), Screen::Features, "adding stays where one was");
        assert!(has(&a, name), "{:?}", names(&a));
        assert_eq!(a.mark(), prune_app::rail::mark_anchor(Screen::Features, a.modules()), "{screen:?}");
        press(&mut a, &format!("Remove: {name}"));
        assert!(!has(&a, name), "{:?}", names(&a));
    }
}

#[test]
fn a_preview_shows_made_up_data_without_adding_or_reading_anything() {
    for (name, expected) in [
        ("Duplicates", "film.mp4"),
        ("Quarantine", "Old Printer Monitor"),
        ("Broken shortcuts", "Old Photo Editor"),
        ("Installer", "Sample Editor"),
    ] {
        let mut a = new_install("full");
        press(&mut a, &format!("Preview: {name}"));
        assert_eq!(a.screen(), Screen::Features, "a preview is not the screen itself");
        let shown = page(&a);
        assert!(shown.contains("Sample data") && shown.contains(expected), "{name}: {shown}");
        assert!(!has(&a, name), "looking does not add it");
        assert!(
            a.duplicates().found.is_none() && a.broken_links().found.is_none(),
            "{name}: the real screens are untouched"
        );
    }
}

#[test]
fn nothing_in_a_preview_does_anything() {
    let mut a = new_install("full");
    press(&mut a, "Preview: Broken shortcuts");
    let before = page(&a);
    press(&mut a, "Remove all");
    assert_eq!(page(&a), before);
}

#[test]
fn add_from_a_preview_opens_the_real_screen() {
    for (name, screen) in FEATURES {
        let mut a = new_install("full");
        press(&mut a, &format!("Preview: {name}"));
        press(&mut a, &format!("Add: {name}"));
        assert_eq!(a.screen(), screen);
        assert!(has(&a, name) && !page(&a).contains("Sample data"), "{name}: {}", page(&a));
        assert_eq!(a.mark(), prune_app::rail::mark_anchor(screen, a.modules()), "{screen:?}");
    }
}

#[test]
fn back_and_leaving_both_put_a_preview_away() {
    let mut a = new_install("full");
    press(&mut a, "Preview: Installer");
    press(&mut a, "Back");
    assert!(page(&a).contains("Preview: Installer") && !page(&a).contains("Sample data"), "{}", page(&a));
    press(&mut a, "Preview: Installer");
    let _ = a.update(Message::Navigate(Screen::Features));
    assert!(page(&a).contains("Preview: Installer"), "pressing the tab again shows the cards");
    press(&mut a, "Preview: Installer");
    let _ = a.update(Message::Navigate(Screen::Dashboard));
    let _ = a.update(Message::Navigate(Screen::Features));
    assert!(!page(&a).contains("Sample data"), "{}", page(&a));
}
