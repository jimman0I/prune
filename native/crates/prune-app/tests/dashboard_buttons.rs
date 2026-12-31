//! The Dashboard's four buttons: each opens a screen and does its first step.

use accesskit::Role;
use prune_app::app::{App, Message};
use prune_app::dashboard::state::{Msg, Want};
use prune_app::modal::Modal;
use prune_app::render::{Options, dashboard_app, deep_clean_app, disk_map_app};
use prune_app::screen::Screen;

/// `app` on the Dashboard, having pressed the button for `want`.
fn press(mut app: App, want: Want) -> App {
    let _ = app.update(Message::Navigate(Screen::Dashboard));
    let _ = app.update(Message::Dashboard(Msg::Do(want)));
    app
}

fn buttons(app: &App) -> Vec<String> {
    let nodes = prune_app::access::tree(&app.access_snapshot()).nodes;
    nodes.iter().filter(|(_, n)| n.role() == Role::Button).filter_map(|(_, n)| n.label()).map(str::to_owned).collect()
}

#[test]
fn the_dashboard_says_the_four_things_a_person_wants() {
    let app = dashboard_app(prune_app::dashboard::fixture::Shot::Found, &Options::default());
    let said = buttons(&app);
    for wanted in ["Free up space", "Uninstall a program", "Make my PC start faster", "See what\u{2019}s taking space"]
    {
        assert!(said.contains(&wanted.to_owned()), "{wanted} in {said:?}");
    }
}

#[test]
fn free_up_space_ticks_the_recommended_things_and_scans() {
    let shot = prune_app::deep_clean::fixture::Shot::Rules;
    let app = press(deep_clean_app(shot, &Options::default()), Want::FreeSpace);
    assert_eq!(app.screen(), Screen::DeepClean);
    let clean = app.deep_clean();
    assert!(clean.scanning);
    let recommended: Vec<_> = clean.groups.iter().flatten().flat_map(|g| &g.rows).filter(|r| r.recommended()).collect();
    assert!(!recommended.is_empty());
    assert_eq!(clean.selected.len(), recommended.len());
}

#[test]
fn uninstall_a_program_opens_applications() {
    let app = dashboard_app(prune_app::dashboard::fixture::Shot::Found, &Options::default());
    assert_eq!(press(app, Want::Uninstall).screen(), Screen::Applications);
}

#[test]
fn start_faster_opens_startup_and_its_recommended_list_once_the_list_is_read() {
    let mut settings = prune_core::settings::Settings::default();
    settings.set_rest("interfaceMode", "full".into());
    let app = App::new(prune_app::app::Startup { settings, ..prune_app::app::Startup::default() });
    let mut app = press(app, Want::StartFaster);
    assert_eq!(app.screen(), Screen::Startup);
    assert!(app.modal().is_none(), "nothing to list yet");
    let path = r"C:\made-up\Steam\steam.exe".to_owned();
    let steam = prune_core::startup::model::Item {
        id: "Steam".into(),
        name: "Steam".into(),
        command: path.clone(),
        executable: Some(path),
        publisher: Some("Valve Corporation".into()),
        source: prune_core::startup::model::Source::Registry,
        location: "Run".into(),
        exists: Some(true),
        enabled: true,
        ..Default::default()
    };
    let read = prune_app::startup::state::Msg::Loaded(1, Ok(std::sync::Arc::new(vec![steam])));
    let _ = app.update(Message::Startup(read));
    assert!(matches!(app.modal(), Some(Modal::StartupPicks(_))));
}

#[test]
fn what_is_taking_space_opens_the_disk_map_and_scans() {
    let shot = prune_app::disk_map::fixture::Shot::Chooser;
    let app = press(disk_map_app(shot, &Options::default()), Want::SeeSpace);
    assert_eq!(app.screen(), Screen::DiskMap);
    assert!(app.disk_map().scanning.is_some());
}

#[test]
fn a_press_on_one_of_the_largest_programs_asks_to_uninstall_it() {
    let mut app = dashboard_app(prune_app::dashboard::fixture::Shot::Found, &Options::default());
    let id = app.applications().programs().iter().find(|p| p.name == "Wave Quest").expect("in the fixture").id.clone();
    let _ = app.update(Message::Dashboard(Msg::Uninstall(id)));
    assert!(matches!(app.modal(), Some(Modal::Uninstall(_))));
}
