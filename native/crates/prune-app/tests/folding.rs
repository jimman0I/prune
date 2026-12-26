//! "More options": Simple keeps each screen's advanced controls folded until it
//! is pressed; Full shows everything and has no such button.
use std::sync::Arc;

use accesskit::Role;
use prune_app::app::{App, Message, Startup};
use prune_app::screen::Screen;
use prune_app::{broken_links, dashboard, deep_clean, disk_map, installer, quarantine, startup};
use prune_core::programs::loader::Stage;
use prune_core::programs::model::{Program, Source};
use prune_core::removal::quarantine::Manifest;
use prune_core::settings::Settings;
use prune_core::shortcuts::Broken;
use prune_core::startup::model::{Item, Source as From};

fn app(mode: &str) -> App {
    let mut settings = Settings::default();
    settings.set_rest("interfaceMode", mode.into());
    App::new(Startup { settings, reduced_motion: true, ..Startup::default() })
}

/// Everything the page says, name and description.
fn said(a: &App) -> String {
    let words = |n: &accesskit::Node| {
        let text = if n.role() == Role::Label { n.value() } else { n.label() };
        format!("{} / {}", text.unwrap_or_default(), n.description().unwrap_or_default())
    };
    a.access_snapshot().page.iter().map(|(_, n)| words(n)).collect::<Vec<_>>().join("\n")
}

fn named(a: &App, name: &str) -> bool {
    a.access_snapshot().page.iter().any(|(_, n)| n.label() == Some(name))
}

fn press(a: &mut App, name: &str) {
    let snap = a.access_snapshot();
    let id = snap.page.iter().find(|(_, n)| n.label() == Some(name)).map(|(id, _)| *id);
    let id = id.unwrap_or_else(|| panic!("no {name:?} in {}", said(a)));
    let _ = a.update(Message::Access(prune_app::access::Command::Press(id)));
}

/// `shows` is folded away in Simple until "More options", and always there in
/// Full, which has no such button.
fn folds(screen: Screen, fill: impl Fn(&mut App), shows: &[&str], stays: &[&str]) {
    let open = |mode: &str| {
        let mut a = app(mode);
        let _ = a.update(Message::Navigate(screen));
        fill(&mut a);
        a
    };
    let mut simple = open("simple");
    for part in shows {
        assert!(!said(&simple).contains(part), "Simple shows {part:?} unasked:\n{}", said(&simple));
    }
    for part in stays {
        assert!(said(&simple).contains(part), "Simple lost {part:?}:\n{}", said(&simple));
    }
    press(&mut simple, "More options");
    for part in shows {
        assert!(said(&simple).contains(part), "More options did not bring {part:?}:\n{}", said(&simple));
    }
    press(&mut simple, "Fewer options");
    assert!(!said(&simple).contains(shows[0]), "it did not fold again");
    let full = open("full");
    assert!(!named(&full, "More options"));
    for part in shows {
        assert!(said(&full).contains(part), "Full lacks {part:?}:\n{}", said(&full));
    }
}

#[test]
fn applications_folds_the_extra_filters() {
    use prune_app::applications::{Delivery, Msg};
    let fill = |a: &mut App| {
        let list = vec![Program {
            id: "Ghost".into(),
            name: "Ghost".into(),
            source: Source::Registry,
            health: Some(prune_core::programs::model::Health {
                orphaned: true,
                uninstaller_missing: Some(true),
                install_location_missing: Some(false),
                reason: None,
            }),
            ..Program::default()
        }];
        let load = a.applications().load_number();
        let _ = a.update(Message::Applications(Msg::Stage(Delivery::from_load(load, Stage::List(list)))));
    };
    folds(Screen::Applications, fill, &["All /", "Left behind (1)"], &["Search", "Ghost"]);
}

fn entry(name: &str, location: &str, source: From) -> Item {
    Item {
        id: name.into(),
        name: name.into(),
        approved_name: name.into(),
        command: format!(r"C:\made-up\{name}.exe"),
        source,
        location: location.into(),
        exists: Some(true),
        enabled: true,
        ..Item::default()
    }
}

#[test]
fn startup_folds_services_tasks_adding_and_export() {
    let fill = |a: &mut App| {
        let list = vec![
            entry("Plain entry", "Run", From::Registry),
            entry("A scheduled one", "Task", From::Task),
            entry("A service one", "Service", From::Service),
        ];
        let _ = a.update(Message::Startup(startup::state::Msg::Loaded(1, Ok(Arc::new(list)))));
    };
    let hidden = ["A scheduled one", "A service one", "Add entry", "Export"];
    folds(Screen::Startup, fill, &hidden, &["Plain entry"]);
}

#[test]
fn free_up_space_folds_the_full_list() {
    let fill = |a: &mut App| deep_clean::fixture::show(a, deep_clean::fixture::Shot::Short);
    let mut a = app("simple");
    let _ = a.update(Message::Navigate(Screen::DeepClean));
    fill(&mut a);
    assert!(!named(&a, "Review everything"), "one button for it, in the strip");
    assert!(!named(&a, "Junk files"), "{}", said(&a));
    press(&mut a, "More options");
    assert!(named(&a, "Junk files") && !named(&a, "Show recommended only"), "{}", said(&a));
    press(&mut a, "Fewer options");
    assert!(!named(&a, "Junk files"));
    let _ = a.update(Message::Navigate(Screen::DiskMap));
    let _ = a.update(Message::Navigate(Screen::DeepClean));
    assert!(!a.unfolded() && !named(&a, "Junk files"), "it starts folded each time");
}

#[test]
fn leaving_free_up_space_folds_the_list_again() {
    let mut a = app("simple");
    let _ = a.update(Message::Navigate(Screen::DeepClean));
    press(&mut a, "More options");
    let _ = a.update(Message::Navigate(Screen::Startup));
    let _ = a.update(Message::Navigate(Screen::DeepClean));
    assert!(!a.unfolded() && !named(&a, "Junk files"), "{}", said(&a));
}

#[test]
fn disk_map_folds_file_types_and_extra_columns() {
    let fill = |a: &mut App| disk_map::fixture::show(a, disk_map::fixture::Shot::Scanned);
    folds(Screen::DiskMap, fill, &["By file type", "Allocated", "Modified"], &["Size", "Export CSV"]);
}

#[test]
fn quarantine_folds_deleting_single_batches() {
    let fill = |a: &mut App| {
        let batch = Manifest {
            program_name: "Old thing".into(),
            created_at: Some(1),
            batch_dir: r"C:\q\1".into(),
            total_size_bytes: Some(5),
            ..Manifest::default()
        };
        quarantine::fixture::list_batches(a, Ok(vec![batch]));
    };
    folds(Screen::Quarantine, fill, &["Delete permanently"], &["Old thing", "Restore"]);
}

#[test]
fn quarantine_says_how_to_reach_an_old_batch() {
    let mut a = app("simple");
    let _ = a.update(Message::Navigate(Screen::Quarantine));
    let batch = Manifest {
        program_name: "Old thing".into(),
        created_at: Some(1),
        batch_dir: r"C:\q\1".into(),
        total_size_bytes: Some(5),
        ..Manifest::default()
    };
    quarantine::fixture::list_batches(&mut a, Ok(vec![batch]));
    press(&mut a, "Show one at a time");
    assert!(a.unfolded() && named(&a, "Delete permanently"), "{}", said(&a));
    assert!(!named(&a, "Show one at a time"));
}

#[test]
fn broken_shortcuts_folds_full_paths() {
    let fill = |a: &mut App| {
        let link = Broken {
            path: r"C:\made-up\Desktop\Gone.lnk".into(),
            name: "Gone".into(),
            target: r"C:\made-up\deep\folder\gone.exe".into(),
            place: prune_core::shortcuts::Place::Desktop,
        };
        let _ = a.update(Message::BrokenLinks(broken_links::state::Msg::Loaded(1, Ok(Arc::new(vec![link])))));
    };
    folds(Screen::BrokenShortcuts, fill, &[r"deep\folder"], &["gone.exe", "Gone"]);
}

#[test]
fn the_installer_folds_ids_and_saving_the_list() {
    use installer::state::Msg;
    let fill = |a: &mut App| {
        let found = prune_core::winget::Package {
            name: "Seven".into(),
            id: "made.up.Seven".into(),
            version: String::new(),
            source: prune_core::winget::Source::Winget,
        };
        let _ = a.update(Message::Installer(Msg::Looked(true)));
        let _ = a.update(Message::Installer(Msg::Query("seven".into())));
        let _ = a.update(Message::Installer(Msg::Search));
        let _ = a.update(Message::Installer(Msg::Found(1, Ok(vec![found]))));
    };
    folds(Screen::Installer, fill, &["made.up.Seven", "Save my apps"], &["Seven", "Open a saved list"]);
}

#[test]
fn the_dashboard_folds_the_drive_numbers_once_they_are_open() {
    let fill = |a: &mut App| dashboard::fixture::show(a, dashboard::fixture::Shot::Found);
    folds(Screen::Dashboard, fill, &["Power-on hours"], &["Drive"]);
}

#[test]
fn screens_with_nothing_to_fold_have_no_button() {
    let mut a = app("simple");
    for screen in [Screen::Duplicates, Screen::Settings, Screen::Dashboard] {
        let _ = a.update(Message::Navigate(screen));
        assert!(!named(&a, "More options"), "{screen:?}: {}", said(&a));
    }
}
