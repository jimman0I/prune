//! A small "Recommended" mark sits on the choice Prune would take, wherever
//! there is one to make. No screen lists suggestions, and none speaks unasked.
use std::sync::Arc;

use accesskit::Role;
use prune_app::app::{App, Message, Startup};
use prune_app::modal::ModalMsg;
use prune_app::screen::Screen;
use prune_app::uninstall::dialog::Msg as Single;
use prune_app::{deep_clean, duplicates, render, settings, startup};
use prune_core::disk::duplicates::{Copy, Found, Group};
use prune_core::settings::Settings;
use prune_core::startup::model::{Item, Source};

const DOWNLOADS: &str = r"C:\Users\Pat\Downloads";

fn app(mode: &str) -> App {
    let mut settings = Settings::default();
    settings.set_rest("interfaceMode", mode.into());
    App::new(Startup { settings, reduced_motion: true, downloads: Some(DOWNLOADS.into()), ..Startup::default() })
}

fn go(a: &mut App, screen: Screen) {
    let _ = a.update(Message::Navigate(screen));
}

/// Every node's words, with what is said about it after a slash.
fn said(a: &App) -> Vec<String> {
    let words = |n: &accesskit::Node| {
        let text = if n.role() == Role::Label { n.value() } else { n.label() };
        let about = n.description().map(|d| format!(" / {d}")).unwrap_or_default();
        format!("{}{about}", text.unwrap_or_default())
    };
    a.access_snapshot().page.iter().map(|(_, n)| words(n)).collect()
}

/// The names of the controls that carry the mark.
fn marked(a: &App) -> Vec<String> {
    let snap = a.access_snapshot();
    let marked = |n: &accesskit::Node| n.description().is_some_and(|d| d.starts_with("Recommended"));
    snap.page.iter().filter(|(_, n)| marked(n)).filter_map(|(_, n)| n.label().map(str::to_owned)).collect()
}

#[test]
fn no_screen_has_a_recommended_button_or_speaks_unasked() {
    for mode in ["simple", "full"] {
        let mut a = app(mode);
        for screen in Screen::ORDER {
            go(&mut a, screen);
            let lines = said(&a);
            assert!(!lines.iter().any(|w| w == "Recommended"), "{mode} {screen:?}: {lines:?}");
        }
    }
}

const KEEP: &str = "Move to Quarantine (you can put it back)";

#[test]
fn settings_marks_where_removed_things_go() {
    let mut a = app("full");
    go(&mut a, Screen::Settings);
    let _ = a.update(Message::Settings(settings::Msg::Show(settings::Tab::Cleanup)));
    assert_eq!(marked(&a), [KEEP], "{:?}", said(&a));
    let _ = a.update(Message::Settings(settings::Msg::Set("overwriteBeforeDelete", true.into())));
    assert_eq!(marked(&a), [KEEP, "1 pass (zeros)"], "{:?}", said(&a));
    let _ = a.update(Message::Settings(settings::Msg::Show(settings::Tab::Uninstall)));
    assert_eq!(marked(&a), ["Quarantine"], "{:?}", said(&a));
}

#[test]
fn the_question_before_a_clean_marks_keeping_the_files() {
    let a = render::deep_clean_app(deep_clean::fixture::Shot::Confirm, &render::Options::default());
    let marks = marked(&a);
    let has = |name: &str| marks.iter().any(|m| m == name);
    assert!(has("Quarantine") && !has("Delete now"), "{marks:?}");
}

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

#[test]
fn startup_marks_what_can_be_turned_off_and_only_while_it_is_on() {
    let mut a = app("full");
    go(&mut a, Screen::Startup);
    let steam = entry("Steam", "steam.exe", "Valve Corporation");
    let driver = entry("Audio driver", "RtkAudUService64.exe", "Realtek Semiconductor");
    let read = |a: &mut App, list: Vec<Item>| {
        let _ = a.update(Message::Startup(startup::state::Msg::Loaded(1, Ok(Arc::new(list)))));
    };
    read(&mut a, vec![steam.clone(), driver.clone()]);
    let lines = said(&a);
    let with = |a: &[String], name: &str| a.iter().any(|w| w.contains(name) && w.contains("Recommended: Turn off"));
    assert!(with(&lines, "Steam"), "{lines:?}");
    assert!(!with(&lines, "Audio driver"), "{lines:?}");
    let off = Item { enabled: false, ..steam };
    let mut b = app("full");
    go(&mut b, Screen::Startup);
    read(&mut b, vec![off, driver]);
    assert!(!said(&b).iter().any(|w| w.contains("Recommended")), "{:?}", said(&b));
}

fn copies(paths: &[&str]) -> Group {
    let files = paths.iter().map(|p| Copy { path: (*p).into(), size: 2048, modified: None }).collect();
    Group { digest: paths[0].into(), size: 2048, files }
}

fn search(a: &mut App) {
    use duplicates::Msg;
    let _ = a.update(Message::Duplicates(Msg::FindIn(r"C:\Users\Pat".into())));
    let number = a.duplicates().run.as_ref().expect("a search").number;
    let groups = vec![copies(&[r"C:\Users\Pat\Pictures\a.jpg", r"C:\Users\Pat\Downloads\a.jpg"])];
    let found = Found { groups, scanned: 100, truncated: false };
    let _ = a.update(Message::Duplicates(Msg::Found(number, Ok(Arc::new(found)))));
}

/// Simple arrives with the recommended one already chosen; Full only marks it.
#[test]
fn the_copy_in_downloads_is_marked_and_simple_has_it_ticked() {
    let ticked = r"C:\Users\Pat\Downloads\a.jpg";
    for (mode, chosen) in [("simple", vec![ticked]), ("full", vec![])] {
        let mut a = app(mode);
        go(&mut a, Screen::Duplicates);
        search(&mut a);
        assert_eq!(a.duplicates().selected.iter().collect::<Vec<_>>(), chosen, "{mode}");
        let marks = marked(&a);
        assert!(marks.len() == 1 && marks[0].contains("a.jpg"), "{mode}: {marks:?} {:?}", said(&a));
    }
    let mut a = app("simple");
    go(&mut a, Screen::Duplicates);
    search(&mut a);
    let _ = a.update(Message::Duplicates(duplicates::Msg::Toggle(ticked.into())));
    assert!(a.duplicates().selected.is_empty(), "it is not ticked again behind the person's back");
}

#[test]
fn the_uninstall_dialog_marks_the_restore_point_and_the_middle_depth() {
    use prune_app::applications::{Msg, fixture::Fixture};
    let mut a = app("full");
    go(&mut a, Screen::Applications);
    a.load_applications_fixture(Fixture::Loaded);
    let _ = a.update(Message::Applications(Msg::Uninstall("steam".into())));
    assert_eq!(marked(&a), ["Make a restore point first"], "{:?}", said(&a));
    let _ = a.update(Message::Modal(ModalMsg::Uninstall(Single::Close)));
    let _ = a.update(Message::Applications(Msg::ForceRemove("gone".into())));
    assert_eq!(marked(&a), ["Moderate"], "{:?}", said(&a));
}

/// Simple's Dashboard counts the startup programs that can wait, so it has the
/// list read; Full's does not ask for it.
#[test]
fn simple_s_dashboard_has_the_startup_list_read_for_its_card() {
    for (mode, read) in [("simple", true), ("full", false)] {
        let mut a = app(mode);
        go(&mut a, Screen::Dashboard);
        assert_eq!(a.startup().asked(), read, "{mode}");
    }
}

#[test]
fn free_up_space_marks_the_rules_that_lose_nothing() {
    let a = render::deep_clean_app(deep_clean::fixture::Shot::Scanned, &render::Options::default());
    let marks = marked(&a);
    let has = |name: &str| marks.iter().any(|m| m == name);
    assert!(has("Cache") && !has("Cookies") && !has("Browsing history"), "{marks:?}");
}
