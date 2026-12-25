//! Duplicates and Quarantine are modules: each has a switch in Settings, which
//! puts its screen in the side bar or takes it out. A screen that is out can
//! still be opened by a link, and nothing about how files are removed changes.
use prune_app::app::{App, KeyInput, Message, Startup};
use prune_app::screen::Screen;
use prune_app::settings::{Msg as Set, Tab};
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

fn settings_text(mode: &str, show: Tab) -> String {
    let mut a = app(Settings::default());
    let _ = a.update(Message::Settings(Set::Set("interfaceMode", mode.into())));
    let _ = a.update(Message::Navigate(Screen::Settings));
    let _ = a.update(Message::Settings(Set::Show(show)));
    a.access_snapshot().page.iter().map(|n| format!("{n:?}\n")).collect()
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

#[test]
fn full_has_a_modules_tab_and_simple_does_not() {
    let shown = settings_text("full", Tab::Modules);
    assert!(shown.contains("Modules") && shown.contains("exact copies") && shown.contains("set aside"), "{shown}");
    assert!(!settings_text("simple", Tab::General).contains("Modules"));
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

#[test]
fn broken_shortcuts_is_off_for_everyone_until_switched_on() {
    let mut a = app(Settings::default());
    assert!(!has(&a, "Broken shortcuts"));
    set(&mut a, "moduleBrokenShortcuts", true);
    assert!(has(&a, "Broken shortcuts"), "{:?}", names(&a));
    let tab = settings_text("full", Tab::Modules);
    assert!(tab.contains("Broken shortcuts") && tab.contains("Preview"), "{tab}");
}

#[test]
fn a_preview_shows_sample_data_and_can_switch_the_module_on() {
    use prune_app::broken_links::Msg;
    let mut a = app(Settings::default());
    let _ = a.update(Message::Navigate(Screen::Settings));
    let _ = a.update(Message::Settings(Set::PreviewModule(Screen::BrokenShortcuts)));
    assert_eq!(a.screen(), Screen::BrokenShortcuts);
    let page = |a: &App| a.access_snapshot().page.iter().map(|n| format!("{n:?}\n")).collect::<String>();
    assert!(page(&a).contains("Sample data") && page(&a).contains("Old Photo Editor"), "{}", page(&a));
    assert!(!has(&a, "Broken shortcuts"), "looking does not switch it on");
    let _ = a.update(Message::BrokenLinks(Msg::SwitchOn));
    assert!(has(&a, "Broken shortcuts") && !page(&a).contains("Sample data"), "{}", page(&a));
}

#[test]
fn the_installer_is_off_until_switched_on_and_can_be_looked_at_first() {
    use prune_app::installer::Msg;
    let mut a = app(Settings::default());
    assert!(!has(&a, "Installer"));
    let tab = settings_text("full", Tab::Modules);
    assert!(tab.contains("Installer") && tab.contains("winget"), "{tab}");

    let _ = a.update(Message::Settings(Set::PreviewModule(Screen::Installer)));
    assert_eq!(a.screen(), Screen::Installer);
    let page = |a: &App| a.access_snapshot().page.iter().map(|n| format!("{n:?}\n")).collect::<String>();
    assert!(page(&a).contains("Sample Editor") && page(&a).contains("made-up"), "{}", page(&a));
    assert!(!has(&a, "Installer"), "looking does not switch it on");

    let _ = a.update(Message::Installer(Msg::SwitchOn));
    assert!(has(&a, "Installer") && !page(&a).contains("Sample Editor"), "{}", page(&a));
}

#[test]
fn switching_a_module_on_from_its_preview_moves_the_side_bars_mark_to_it() {
    for (screen, on) in [
        (Screen::BrokenShortcuts, Message::BrokenLinks(prune_app::broken_links::Msg::SwitchOn)),
        (Screen::Installer, Message::Installer(prune_app::installer::Msg::SwitchOn)),
    ] {
        let mut a = app(Settings::default());
        let _ = a.update(Message::Navigate(Screen::Settings));
        let _ = a.update(Message::Settings(Set::PreviewModule(screen)));
        let _ = a.update(on);
        assert_eq!(a.mark(), prune_app::rail::mark_anchor(screen, a.mode(), a.modules()), "{screen:?}");
    }
}
