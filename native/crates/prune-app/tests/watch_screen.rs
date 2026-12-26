//! The Storage watch screen. Its effects are looked at, never carried out: no
//! folder is measured, nothing is written and no notification is shown.
use std::collections::BTreeMap;
use std::sync::Arc;

use prune_app::app::{App, Message, Startup};
use prune_app::screen::Screen;
use prune_app::watch::{Effect, Msg, Watch};
use prune_core::storage_watch::{Config, DriveSize, FolderSize, History, Sample, Watched};

fn day(day: i64, size: u64) -> Sample {
    Sample {
        day,
        drives: BTreeMap::from([("C:".to_owned(), DriveSize { total: 1 << 40, free: 1 << 38 })]),
        folders: BTreeMap::from([("X:/Downloads".to_owned(), FolderSize { size, parts: BTreeMap::new() })]),
    }
}

fn saved(effects: Vec<Effect>) -> Config {
    let [Effect::Save(value)] = <[Effect; 1]>::try_from(effects).expect("one save") else { panic!("not a save") };
    Config::read(Some(&value))
}

#[test]
fn a_folder_is_added_with_a_limit_changed_and_stopped() {
    let mut s = Watch::default();
    assert!(matches!(s.update(Msg::Add)[..], [Effect::Browse]));
    let config = saved(s.update(Msg::Picked(Some("X:/Downloads".into()))));
    assert_eq!(config.folders, [Watched { path: "X:/Downloads".into(), limit: 5 << 30 }]);
    // The same folder is not watched twice.
    assert!(s.update(Msg::Picked(Some("x:/downloads".into()))).is_empty());
    assert!(s.update(Msg::Picked(None)).is_empty());
    assert_eq!(saved(s.update(Msg::Limit("X:/Downloads".into(), 1 << 30))).folders[0].limit, 1 << 30);
    assert!(saved(s.update(Msg::Daily(true))).daily);
    assert!(saved(s.update(Msg::Alerts(true))).alerts);
    assert!(saved(s.update(Msg::Remove("X:/Downloads".into()))).folders.is_empty());
}

#[test]
fn a_check_measures_the_watched_folders_once_at_a_time() {
    let mut s = Watch::default();
    s.update(Msg::Picked(Some("X:/Downloads".into())));
    let effects = s.update(Msg::CheckNow);
    assert!(matches!(&effects[..], [Effect::Check(paths)] if paths == &["X:/Downloads".to_owned()]));
    assert!(s.busy && s.update(Msg::CheckNow).is_empty());
    s.update(Msg::Checked(Ok(Arc::new(History { samples: vec![day(1, 10)], ..History::default() }))));
    assert!(!s.busy && s.failed.is_none());
    s.update(Msg::Checked(Err("full".into())));
    assert_eq!(s.failed.as_deref(), Some("full"));
}

#[test]
fn two_days_are_picked_for_comparing_and_clearing_asks_first() {
    let mut s = Watch::default();
    let samples = vec![day(1, 10), day(20, 20), day(24, 30), day(25, 40)];
    s.update(Msg::Loaded(Arc::new(History { samples, ..History::default() })));
    // The latest, against the oldest within a week of it.
    assert_eq!(s.picked(), Some((20, 25)));
    s.update(Msg::From(1));
    assert_eq!(s.picked(), Some((1, 25)));
    assert!(s.update(Msg::AskClear).is_empty() && s.asking);
    assert!(s.update(Msg::Cancel).is_empty() && !s.asking);
    s.update(Msg::AskClear);
    assert!(matches!(s.update(Msg::Clear)[..], [Effect::Clear]));
    assert!(s.history.samples.is_empty());
}

#[test]
fn opening_it_reads_the_history_and_looks_at_nothing() {
    let mut settings = prune_core::settings::begin("en-US", false);
    settings.set_rest("moduleStorageWatch", true.into());
    let mut a = App::new(Startup { settings, reduced_motion: true, ..Startup::default() });
    let _ = a.update(Message::Navigate(Screen::StorageWatch));
    assert!(!a.watch().busy);
    let words: Vec<String> =
        a.access_snapshot().page.iter().filter_map(|(_, n)| n.label().map(str::to_owned)).collect();
    assert!(words.iter().any(|w| w == "Check now"), "{words:?}");
}

#[test]
fn an_estimate_stops_where_the_drive_is_already_full() {
    let mut settings = prune_core::settings::begin("en-US", false);
    settings.set_rest("moduleStorageWatch", true.into());
    let mut a = App::new(Startup { settings, reduced_motion: true, ..Startup::default() });
    let _ = a.update(Message::Navigate(Screen::StorageWatch));
    let _ = a.update(Message::StorageWatch(Msg::Loaded(Arc::clone(&Watch::preview().history))));
    let words: Vec<String> =
        a.access_snapshot().page.iter().filter_map(|(_, n)| n.value().or(n.label()).map(str::to_owned)).collect();
    // Full in about 26 days: 7 days ahead still says something, 30 and 90 do not.
    assert!(words.iter().any(|w| w.starts_with("Estimate of free space in 7 days")), "{words:?}");
    assert!(!words.iter().any(|w| w.ends_with(": 0 B")), "{words:?}");
}
