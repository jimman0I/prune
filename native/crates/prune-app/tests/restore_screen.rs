//! The Restore points module: nothing is asked of Windows unasked, and nothing
//! is deleted without a tick and a second press. Nothing here reads or changes
//! System Restore; the work asked for is looked at, not done.
use std::sync::Arc;

use accesskit::Role;
use prune_app::app::{App, Message, Startup};
use prune_app::restore::{Effect, Msg, Problem, Restore};
use prune_app::screen::Screen;
use prune_core::restore_points::{Answer, Point, Storage};

fn answer() -> Arc<Answer> {
    let point =
        |sequence, description: &str| Point { sequence, description: description.into(), created: Some(1_767_268_800) };
    Arc::new(Answer {
        points: vec![point(9, "Sample Setup"), point(4, "Sample Driver")],
        storage: vec![Storage { drive: "C:".into(), used: 8 << 30, allocated: 9 << 30, max: Some(20 << 30) }],
        failed: Vec::new(),
    })
}

fn read() -> Restore {
    let mut s = Restore::default();
    assert_eq!(s.update(Msg::Show), [Effect::Run(Vec::new())]);
    assert_eq!(s.update(Msg::Show), [], "one prompt at a time");
    s.update(Msg::Done(Ok(answer())));
    s
}

#[test]
fn nothing_is_ticked_and_nothing_goes_without_a_second_press() {
    let mut s = read();
    assert!(s.ticked.is_empty());
    assert_eq!(s.update(Msg::Ask), [], "nothing to ask about");
    assert!(!s.asking);
    s.update(Msg::Tick(4));
    assert_eq!(s.update(Msg::Delete), [], "not before the question");
    s.update(Msg::Ask);
    assert!(s.asking);
    s.update(Msg::Tick(9));
    assert!(!s.asking, "a changed choice is asked about again");
    s.update(Msg::Ask);
    assert_eq!(s.update(Msg::Delete), [Effect::Run(vec![4, 9])]);
    assert!(s.busy);
    assert_eq!(s.update(Msg::Tick(9)), [], "the list stands still meanwhile");
    assert_eq!(s.ticked.len(), 2);
}

#[test]
fn what_could_not_be_deleted_is_said() {
    let mut s = read();
    s.update(Msg::Tick(4));
    s.update(Msg::Ask);
    s.update(Msg::Delete);
    let mut after = (*answer()).clone();
    after.failed = vec![4];
    s.update(Msg::Done(Ok(Arc::new(after))));
    assert!(!s.busy && !s.asking && s.ticked.is_empty());
    assert_eq!(s.deleted, Some((0, 1)));
}

#[test]
fn a_declined_prompt_changes_nothing() {
    let mut s = Restore::default();
    s.update(Msg::Show);
    s.update(Msg::Done(Err(Problem::Declined)));
    assert!(!s.busy && s.found.is_none());
    assert_eq!(s.problem, Some(Problem::Declined));
    assert_eq!(s.update(Msg::Show), [Effect::Run(Vec::new())], "it can be asked again");
}

fn app(elevated: bool) -> App {
    let mut settings = prune_core::settings::begin("en-US", false);
    settings.set_rest("moduleRestorePoints", true.into());
    App::new(Startup { settings, elevated, reduced_motion: true, ..Startup::default() })
}

fn said(a: &App) -> Vec<String> {
    let words = |n: &accesskit::Node| {
        let text = if n.role() == Role::Label { n.value() } else { n.label() };
        text.unwrap_or_default().to_owned()
    };
    a.access_snapshot().page.iter().map(|(_, n)| words(n)).collect()
}

#[test]
fn without_administrator_rights_opening_asks_nothing_of_windows() {
    let mut a = app(false);
    assert_eq!(a.update(Message::Navigate(Screen::RestorePoints)).units(), 0);
    assert!(!a.restore_points().busy);
    assert!(said(&a).iter().any(|w| w == "Show restore points"), "{:?}", said(&a));
}

#[test]
fn with_them_the_list_is_read_on_opening() {
    let mut a = app(true);
    let _ = a.update(Message::Navigate(Screen::RestorePoints));
    assert!(a.restore_points().busy);
    let _ = a.update(Message::RestorePoints(Msg::Done(Ok(answer()))));
    assert!(said(&a).iter().any(|w| w.contains("Sample Setup")), "{:?}", said(&a));
}
