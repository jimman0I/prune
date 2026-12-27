//! The Dashboard's drive picker: C:, D:, E: each with its own space, programs
//! and health. Made-up drives only; nothing here reads the machine's.
use std::sync::Arc;

use accesskit::Role;
use prune_app::access::Command;
use prune_app::app::{App, Message};
use prune_app::dashboard::fixture::{Shot, disk, look};
use prune_app::dashboard::state::{Look, Note, Space, Volume, on_drive};
use prune_app::dashboard::{Dashboard, Effect, Msg};
use prune_app::deep_clean::DeepClean;
use prune_app::render::{Options, dashboard_app};
use prune_core::health::Disk;
use prune_core::programs::model::Program;

const GB: u64 = 1 << 30;

fn volume(letter: char, label: &str, free: u64, total: u64, disk: Option<u32>) -> Volume {
    Volume {
        space: Space { letter, free: free * GB, total: total * GB },
        label: label.into(),
        disk,
        system: letter == 'C',
    }
}

fn two_drives() -> Look {
    let drives = vec![volume('C', "Windows", 212, 931, Some(0)), volume('D', "Games", 1500, 1863, Some(1))];
    Look { drives, ..look() }
}

fn other_disk() -> Disk {
    Disk { id: "1".into(), model: "Example SATA 2TB".into(), life_left: Some(80), smart: None, ..disk() }
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Dashboard(msg));
}

fn two() -> App {
    let mut app = dashboard_app(Shot::Found, &Options::default());
    send(&mut app, Msg::Looked(Arc::new(two_drives())));
    send(&mut app, Msg::Health(Ok(vec![disk(), other_disk()])));
    app
}

fn said(app: &App) -> String {
    let page = app.access_snapshot().page;
    page.iter().flat_map(|(_, n)| [n.label(), n.value()]).flatten().collect::<Vec<_>>().join("\n")
}

fn choose(app: &mut App, name: &str) {
    let page = app.access_snapshot().page;
    let found = page.iter().find(|(_, n)| n.role() == Role::RadioButton && n.label() == Some(name));
    let id = found.unwrap_or_else(|| panic!("no drive {name:?} in {}", said(app))).0;
    let _ = app.update(Message::Access(Command::Press(id)));
}

#[test]
fn windows_drive_is_shown_first_and_the_others_can_be_chosen() {
    let mut app = two();
    let first = said(&app);
    for part in ["C: Windows", "D: Games", "719 GB used of 931 GB", "96 of 100", "Example NVMe 1TB", "Wave Quest"] {
        assert!(first.contains(part), "{part}: {first}");
    }
    assert!(!first.contains("Example SATA 2TB"), "{first}");

    choose(&mut app, "D: Games");
    let then = said(&app);
    for part in ["363 GB used of 1.8 TB", "80 of 100", "Example SATA 2TB", "No installed program is on this drive."] {
        assert!(then.contains(part), "{part}: {then}");
    }
    assert!(!then.contains("Wave Quest") && !then.contains("Example NVMe 1TB"), "{then}");

    choose(&mut app, "C: Windows");
    assert!(said(&app).contains("96 of 100"));
}

#[test]
fn one_drive_is_still_named_at_the_top() {
    let app = dashboard_app(Shot::Found, &Options::default());
    assert!(said(&app).contains("C:"), "{}", said(&app));
    assert!(app.access_snapshot().page.iter().any(|(_, n)| n.role() == Role::RadioButton));
}

#[test]
fn a_drive_whose_disk_cannot_be_told_shows_no_other_disk_s_health() {
    let mut app = two();
    let mut look = two_drives();
    look.drives[1].disk = None;
    send(&mut app, Msg::Looked(Arc::new(look)));
    choose(&mut app, "D: Games");
    let then = said(&app);
    assert!(then.contains("Disk health is unavailable") && !then.contains("of 100"), "{then}");
}

#[test]
fn a_drive_that_is_unplugged_gives_way_to_windows_drive() {
    let mut app = two();
    choose(&mut app, "D: Games");
    send(&mut app, Msg::Looked(Arc::new(look())));
    assert!(said(&app).contains("719 GB used of 931 GB"), "{}", said(&app));
}

#[test]
fn a_program_is_counted_on_the_drive_it_is_installed_on() {
    let at = |name: &str, place: Option<&str>, icon: Option<&str>| Program {
        name: name.into(),
        install_location: place.map(str::to_owned),
        display_icon: icon.map(str::to_owned),
        ..Program::default()
    };
    let all = [
        at("here", Some(r"C:\Program Files\here"), None),
        at("there", Some(r#""d:\Games\there""#), None),
        at("by its icon", None, Some(r"D:\Apps\x\x.exe,0")),
        at("says nothing", None, None),
    ];
    let names = |letter| on_drive(&all, letter, 'C').iter().map(|p| p.name.as_str()).collect::<Vec<_>>();
    assert_eq!(names('C'), ["here", "says nothing"]);
    assert_eq!(names('D'), ["there", "by its icon"]);
}

#[test]
fn the_disk_map_link_opens_the_chosen_drive() {
    let (mut d, clean) = (Dashboard::default(), DeepClean::default());
    d.update(Msg::Looked(Arc::new(two_drives())), &clean, 0);
    d.update(Msg::Pick('D'), &clean, 0);
    let effects = d.update(Msg::SeeMap, &clean, 0);
    assert!(matches!(effects.as_slice(), [Effect::Map('D')]), "{effects:?}");
}

#[test]
fn a_drive_plugged_in_later_has_its_health_asked_for() {
    let (mut d, clean) = (Dashboard::default(), DeepClean::default());
    assert!(d.update(Msg::Looked(Arc::new(look())), &clean, 0).is_empty(), "the first look asks nothing more");
    let effects = d.update(Msg::Looked(Arc::new(two_drives())), &clean, 0);
    assert!(matches!(effects.as_slice(), [Effect::ReadHealth]), "{effects:?}");
    assert!(d.update(Msg::Looked(Arc::new(two_drives())), &clean, 0).is_empty());
}

fn hard_disk(temperature_c: Option<i32>, power_on_hours: Option<u64>) -> Disk {
    let media = Some("HDD".into());
    Disk { media, life_left: None, temperature_c, power_on_hours, smart: None, ..other_disk() }
}

/// The page on a hard disk, with its details open.
fn on_hard_disk(disk_read: Disk) -> App {
    let mut app = two();
    send(&mut app, Msg::Health(Ok(vec![disk(), disk_read])));
    choose(&mut app, "D: Games");
    app
}

#[test]
fn a_hard_disk_is_told_by_its_status_and_temperature_not_by_wear() {
    let app = on_hard_disk(hard_disk(Some(34), Some(9_000)));
    let then = said(&app);
    assert!(then.contains("34 °C · Windows reports this drive Healthy."), "{then}");
    assert!(then.contains("9,000 h powered on"), "{then}");
    for part in ["wear", "Wear", "life remaining", "administrator"] {
        assert!(!then.contains(part), "{part}: {then}");
    }
}

#[test]
fn a_hard_disk_that_has_not_given_its_temperature_offers_to_read_it() {
    let app = on_hard_disk(hard_disk(None, None));
    let then = said(&app);
    for part in ["Read temperature (admin)", "Temperature and power-on hours need administrator access."] {
        assert!(then.contains(part), "{part}: {then}");
    }
    assert!(!then.contains("wear") && !then.contains("Wear"), "{then}");
}

#[test]
fn a_hard_disk_that_says_nothing_even_to_an_administrator_is_said_so() {
    let (mut d, clean) = (Dashboard::default(), DeepClean::default());
    d.update(Msg::Looked(Arc::new(two_drives())), &clean, 0);
    d.update(Msg::Pick('D'), &clean, 0);
    d.update(Msg::Wear(Ok(vec![disk(), hard_disk(None, None)])), &clean, 0);
    assert!(matches!(d.note, Some(Note::NoTemperature)), "{:?}", d.note);
    d.update(Msg::Wear(Ok(vec![disk(), hard_disk(Some(31), None)])), &clean, 0);
    assert!(d.note.is_none(), "{:?}", d.note);
}
