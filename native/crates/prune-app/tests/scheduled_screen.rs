//! The Scheduled clean module: off until the person turns it on, and what it
//! writes to the schedule. No clean is run and no notification shown.
use prune_app::app::{App, Message, Startup};
use prune_app::scheduled::{Effect, Msg, Scheduled};
use prune_app::screen::Screen;
use prune_core::i18n::Catalog;
use prune_core::settings::SizeUnits;
use serde_json::{Value, json};

fn asked(effects: Vec<Effect>) -> Value {
    let [Effect::Automation(value)] = <[Effect; 1]>::try_from(effects).expect("one change");
    value
}

#[test]
fn turning_it_on_asks_for_a_weekly_temporary_files_run() {
    let mut s = Scheduled::default();
    s.follow(None);
    assert!(!s.on() && !s.other());
    let value = asked(s.update(Msg::Turn(true)));
    assert_eq!(
        (&value["enabled"], &value["task"], &value["frequency"], &value["weekday"], &value["hour"]),
        (&json!(true), &json!("safe"), &json!("weekly"), &json!(0), &json!(12))
    );
    s.follow(Some(&value));
    assert!(s.on());
    let value = asked(s.update(Msg::Day(3)));
    assert_eq!((&value["weekday"], &value["enabled"]), (&json!(3), &json!(true)));
    assert_eq!(asked(s.update(Msg::Turn(false)))["enabled"], json!(false));
}

#[test]
fn a_schedule_from_settings_is_said_before_it_is_replaced() {
    let mut s = Scheduled::default();
    s.follow(Some(&json!({ "enabled": true, "task": "clean", "frequency": "daily", "hour": 2, "minute": 0 })));
    assert!(!s.on() && s.other());
    let value = asked(s.update(Msg::Turn(true)));
    assert_eq!((&value["hour"], &value["task"]), (&json!(12), &json!("safe")));
}

#[test]
fn only_a_temporary_files_run_that_cleared_something_is_told() {
    let c = Catalog::load("en-US");
    let told = |result: Value| prune_app::scheduled::notice(&result, &c, SizeUnits::default());
    let run = |task: &str, moved: u64| json!({ "ok": true, "task": task, "movedBytes": moved, "freedBytes": 0 });
    assert!(told(run("safe", 5 << 20)).is_some_and(|(_, body)| body.contains("5 MB")));
    assert_eq!(told(run("safe", 0)), None);
    assert_eq!(told(run("clean", 5 << 20)), None);
    assert_eq!(told(json!({ "ok": false, "task": "safe" })), None);
}

#[test]
fn opening_it_changes_nothing() {
    let mut settings = prune_core::settings::begin("en-US", false);
    settings.set_rest("moduleScheduledClean", true.into());
    let mut a = App::new(Startup { settings, reduced_motion: true, ..Startup::default() });
    assert_eq!(a.update(Message::Navigate(Screen::ScheduledClean)).units(), 0);
    let words: Vec<String> =
        a.access_snapshot().page.iter().filter_map(|(_, n)| n.label().map(str::to_owned)).collect();
    assert!(words.iter().any(|w| w == "Turn on"), "{words:?}");
}

#[test]
fn removing_it_stops_its_run_and_leaves_another_schedule_alone() {
    for (task, still_on) in [("safe", false), ("clean", true)] {
        let mut settings = prune_core::settings::begin("en-US", false);
        settings.set_rest("moduleScheduledClean", true.into());
        settings.set_rest("automation", json!({ "enabled": true, "task": task, "frequency": "weekly", "weekday": 0 }));
        let mut a = App::new(Startup { settings, reduced_motion: true, ..Startup::default() });
        let _ = a.update(Message::Features(prune_app::features::Msg::Remove(Screen::ScheduledClean)));
        // Looking again reads the schedule as it was kept.
        let _ = a.update(Message::Navigate(Screen::ScheduledClean));
        assert_eq!(a.scheduled().on() || a.scheduled().other(), still_on, "{task}");
    }
}
