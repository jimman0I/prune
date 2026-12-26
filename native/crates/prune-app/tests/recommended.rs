//! "Recommended" in the help strip: what this PC's own numbers suggest, each
//! with its reason. Simple shows it on arrival and ticks what can be ticked;
//! Full waits to be asked. Ticked is only chosen.
use std::sync::Arc;

use accesskit::Role;
use prune_app::app::{App, Message, Startup};
use prune_app::screen::Screen;
use prune_app::{duplicates, quarantine, startup};
use prune_core::disk::duplicates::{Copy, Found, Group};
use prune_core::programs::loader::Stage;
use prune_core::programs::model::{Health, Program, Source};
use prune_core::removal::quarantine::Manifest;
use prune_core::settings::Settings;
use prune_core::startup::model::{Item, Source as From};

const DOWNLOADS: &str = r"C:\Users\Pat\Downloads";
const DAY: u64 = 86_400_000;

fn unix_ms() -> u64 {
    std::time::UNIX_EPOCH.elapsed().expect("a clock").as_millis() as u64
}

fn app(mode: &str) -> App {
    let mut settings = Settings::default();
    settings.set_rest("interfaceMode", mode.into());
    let start = Startup {
        settings,
        reduced_motion: true,
        downloads: Some(DOWNLOADS.into()),
        opened: Some(vec![(r"c:\program files\dusty\dusty.exe".into(), unix_ms() - 400 * DAY)]),
        ..Startup::default()
    };
    App::new(start)
}

fn go(a: &mut App, screen: Screen) {
    let _ = a.update(Message::Navigate(screen));
}

fn said(a: &App) -> Vec<String> {
    let words = |n: &accesskit::Node| {
        let text = if n.role() == Role::Label { n.value() } else { n.label() };
        let about = n.description().map(|d| format!(" / {d}")).unwrap_or_default();
        format!("{}{about}", text.unwrap_or_default())
    };
    a.access_snapshot().page.iter().map(|(_, n)| words(n)).collect()
}

fn says(a: &App, part: &str) -> bool {
    said(a).iter().any(|w| w.contains(part))
}

fn press(a: &mut App, name: &str) {
    let snap = a.access_snapshot();
    let id = snap.page.iter().find(|(_, n)| n.label() == Some(name)).map(|(id, _)| *id);
    let id = id.unwrap_or_else(|| panic!("no {name:?} in {:?}", said(a)));
    let _ = a.update(Message::Access(prune_app::access::Command::Press(id)));
}

#[test]
fn every_screen_with_something_to_recommend_offers_it_and_full_waits_to_be_asked() {
    let mut a = app("full");
    for screen in Screen::ORDER {
        go(&mut a, screen);
        let offered = says(&a, "Recommended");
        let nothing = [Screen::Settings, Screen::Features];
        assert_eq!(offered, !nothing.contains(&screen), "{screen:?}: {:?}", said(&a));
        assert!(!a.recommending(), "{screen:?} speaks unasked");
    }
}

#[test]
fn simple_shows_it_on_arrival_and_it_can_be_put_away() {
    let mut a = app("simple");
    go(&mut a, Screen::DiskMap);
    assert!(a.recommending() && says(&a, "Scan a drive to see its biggest folders."), "{:?}", said(&a));
    press(&mut a, "Recommended");
    assert!(!a.recommending() && !says(&a, "Scan a drive to see its biggest folders."));
    go(&mut a, Screen::Settings);
    assert!(!a.recommending());
}

fn copies(paths: &[&str]) -> Group {
    let files = paths.iter().map(|p| Copy { path: (*p).into(), size: 2048, modified: None }).collect();
    Group { digest: paths[0].into(), size: 2048, files }
}

fn search(a: &mut App, groups: Vec<Group>) {
    use duplicates::Msg;
    let _ = a.update(Message::Duplicates(Msg::FindIn(r"C:\Users\Pat".into())));
    let number = a.duplicates().run.as_ref().expect("a search").number;
    let found = Found { groups, scanned: 100, truncated: false };
    let _ = a.update(Message::Duplicates(Msg::Found(number, Ok(Arc::new(found)))));
}

fn two_of_each() -> Vec<Group> {
    vec![copies(&[r"C:\Users\Pat\Pictures\a.jpg", r"C:\Users\Pat\Downloads\a.jpg"])]
}

#[test]
fn duplicates_ticks_the_copy_in_downloads_and_an_untick_stays_unticked() {
    let mut a = app("simple");
    go(&mut a, Screen::Duplicates);
    search(&mut a, two_of_each());
    let ticked = r"C:\Users\Pat\Downloads\a.jpg";
    assert_eq!(a.duplicates().selected.iter().collect::<Vec<_>>(), [ticked]);
    assert!(says(&a, "Extra copies ticked in Downloads: 1"), "{:?}", said(&a));
    let _ = a.update(Message::Duplicates(duplicates::Msg::Toggle(ticked.into())));
    assert!(a.duplicates().selected.is_empty(), "it is not ticked again behind the person's back");
}

#[test]
fn full_ticks_duplicates_only_when_asked() {
    let mut a = app("full");
    go(&mut a, Screen::Duplicates);
    search(&mut a, two_of_each());
    assert!(a.duplicates().selected.is_empty());
    press(&mut a, "Recommended");
    assert_eq!(a.duplicates().selected.len(), 1);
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
        source: From::Registry,
        location: "Run".into(),
        exists: Some(true),
        enabled: true,
        ..Item::default()
    }
}

#[test]
fn startup_lists_what_can_wait_with_reasons_and_turns_off_only_the_ticked() {
    let mut a = app("simple");
    go(&mut a, Screen::Startup);
    let list = vec![entry("Steam", "steam.exe", "Valve Corporation"), entry("Discord", "Discord.exe", "Discord Inc.")];
    let _ = a.update(Message::Startup(startup::state::Msg::Loaded(1, Ok(Arc::new(list)))));
    let lines = said(&a);
    let steam = lines.iter().find(|w| w.starts_with("Steam / ")).unwrap_or_else(|| panic!("{lines:?}"));
    assert!(steam.len() > "Steam / ".len(), "a reason is given");
    press(&mut a, "Discord");
    press(&mut a, "Turn off");
    let on = |name: &str| a.startup().list().iter().find(|i| i.name == name).map(|i| i.enabled);
    assert!(!a.startup().pending.contains_key("Discord"), "unticked is left alone");
    assert_eq!(on("Discord"), Some(true));
    assert!(a.startup().pending.contains_key("Steam"), "ticked is being switched");
}

fn program(id: &str, folder: &str) -> Program {
    Program {
        id: id.into(),
        name: id.into(),
        install_location: Some(folder.into()),
        source: Source::Registry,
        ..Program::default()
    }
}

#[test]
fn startup_says_when_nothing_needs_doing() {
    let mut a = app("simple");
    go(&mut a, Screen::Startup);
    let list = vec![entry("Audio driver", "RtkAudUService64.exe", "Realtek Semiconductor")];
    let _ = a.update(Message::Startup(startup::state::Msg::Loaded(1, Ok(Arc::new(list)))));
    assert!(says(&a, "Nothing needs doing here.") && !says(&a, "Turn off"), "{:?}", said(&a));
}

#[test]
fn applications_names_leftovers_with_a_reason_and_the_long_unopened() {
    use prune_app::applications::{Delivery, Msg};
    let mut a = app("simple");
    go(&mut a, Screen::Applications);
    let mut gone = program("Ghost", r"C:\Program Files\Ghost");
    gone.health = Some(Health {
        orphaned: true,
        uninstaller_missing: Some(true),
        install_location_missing: Some(false),
        reason: None,
    });
    let list = vec![gone, program("Dusty", r"C:\Program Files\Dusty")];
    let load = a.applications().load_number();
    let _ = a.update(Message::Applications(Msg::Stage(Delivery::from_load(load, Stage::List(list)))));
    assert!(says(&a, "Ghost / Its uninstaller is missing."), "{:?}", said(&a));
    assert!(says(&a, "Dusty / Not opened from Start or the desktop since"), "{:?}", said(&a));
    assert!(a.applications().selected.is_empty(), "nothing is ticked for an uninstall");
}

#[test]
fn quarantine_says_what_is_old_and_ticks_nothing() {
    let mut a = app("simple");
    go(&mut a, Screen::Quarantine);
    let batch = |days: u64, size: u64| Manifest {
        program_name: format!("{days} days"),
        created_at: Some(unix_ms() - days * DAY),
        batch_dir: format!(r"C:\q\{days}"),
        total_size_bytes: Some(size),
        ..Manifest::default()
    };
    let rows = vec![batch(45, 1024 * 1024), batch(2, 5)];
    quarantine::fixture::list_batches(&mut a, Ok(rows));
    assert!(says(&a, "Older than 30 days: 1 (1 MB)"), "{:?}", said(&a));
}

#[test]
fn the_installer_suggests_free_apps_and_searches_only_when_pressed() {
    let mut a = app("simple");
    go(&mut a, Screen::Installer);
    for name in ["7-Zip", "VLC", "Notepad++"] {
        assert!(says(&a, &format!("{name} / ")), "{:?}", said(&a));
    }
    assert!(a.installer().query.is_empty());
    press(&mut a, "Search: 7-Zip");
    assert_eq!(a.installer().query, "7-Zip");
}

#[test]
fn the_startup_list_is_read_once_not_after_every_message() {
    let mut a = app("simple");
    go(&mut a, Screen::Dashboard);
    go(&mut a, Screen::Dashboard);
    let list = vec![entry("Steam", "steam.exe", "Valve Corporation")];
    let _ = a.update(Message::Startup(startup::state::Msg::Loaded(1, Ok(Arc::new(list)))));
    assert!(says(&a, "can wait: 1"), "{:?}", said(&a));
}

#[test]
fn the_dashboard_links_to_what_to_do_first() {
    let mut a = app("simple");
    assert!(says(&a, "Measure what can be cleaned."), "{:?}", said(&a));
    press(&mut a, "Open Free up space");
    assert_eq!(a.screen(), Screen::DeepClean);
}
