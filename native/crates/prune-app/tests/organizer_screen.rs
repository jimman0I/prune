//! The Organizer screen: every move is shown first and nothing moves without a
//! second press. No folder is read or changed here; the work asked for is
//! looked at, not done.
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use accesskit::Role;
use prune_app::app::{App, Message, Startup};
use prune_app::organizer::{Effect, Msg, Organizer, Problem, Seen};
use prune_app::screen::Screen;
use prune_core::organizer::{By, Done, Folder, Found, Move, Refusal};

fn names(folder: Folder) -> String {
    format!("{folder:?}")
}

fn seen() -> Arc<Seen> {
    let found = |name: &str| Found { name: name.into(), size: 1, modified: 1_772_700_000 };
    Arc::new(Seen { files: vec![found("a.pdf"), found("b.png")], can_undo: false })
}

fn open() -> Organizer {
    let mut s = Organizer::default();
    s.names_from(&names, BTreeMap::new());
    assert_eq!(s.show(PathBuf::from("X:/Downloads")), [Effect::Scan(PathBuf::from("X:/Downloads"))]);
    s.update(Msg::Seen(Ok(seen())));
    s
}

fn moves(list: &[(&str, &str)]) -> Vec<Move> {
    list.iter().map(|(name, folder)| Move { name: (*name).into(), folder: (*folder).into() }).collect()
}

#[test]
fn nothing_is_ticked_and_nothing_moves_without_a_second_press() {
    let mut s = open();
    assert_eq!(s.rows.len(), 2);
    assert_eq!(s.chosen(), 0);
    assert_eq!(s.update(Msg::Ask), [], "nothing to ask about");
    s.update(Msg::Tick("a.pdf".into()));
    assert_eq!(s.update(Msg::Apply), [], "not before the question");
    s.update(Msg::Ask);
    assert!(s.asking);
    s.update(Msg::TickAll);
    assert!(!s.asking, "a changed choice is asked about again");
    s.update(Msg::Ask);
    let want = moves(&[("a.pdf", "Documents"), ("b.png", "Pictures")]);
    assert_eq!(s.update(Msg::Apply), [Effect::Move(PathBuf::from("X:/Downloads"), want)]);
    assert!(s.busy);
    assert_eq!(s.update(Msg::Tick("a.pdf".into())), [], "the list stands still meanwhile");
}

#[test]
fn a_changed_folder_is_remembered_when_the_move_is_made() {
    let mut s = open();
    s.update(Msg::Change("a.pdf".into()));
    assert_eq!(s.changing.as_deref(), Some("a.pdf"));
    s.update(Msg::To("a.pdf".into(), "Invoices".into()));
    assert!(s.changing.is_none());
    assert_eq!(s.chosen(), 1, "choosing a folder for a file ticks it");
    s.update(Msg::Ask);
    let effects = s.update(Msg::Apply);
    assert_eq!(effects[0], Effect::Learn("pdf".into(), "Invoices".into()));
    assert_eq!(s.learned.get("pdf").map(String::as_str), Some("Invoices"));
    assert_eq!(s.update(Msg::Forget("pdf".into())), [], "not while files are moving");
    s.update(Msg::Done(Ok((Done { moved: 1, failed: Vec::new() }, seen()))));
    assert_eq!(s.rows[0].folder, "Invoices", "offered next time");
    assert_eq!(s.update(Msg::Forget("pdf".into())), [Effect::Forget("pdf".into())]);
    assert_eq!(s.rows[0].folder, "Documents");
}

#[test]
fn by_month_and_a_chosen_folder() {
    let mut s = open();
    s.update(Msg::Group(By::Month));
    assert_eq!(s.rows[0].folder, "2026-03");
    assert_eq!(s.update(Msg::Browse), [Effect::Browse]);
    assert_eq!(s.update(Msg::Picked(None)), [], "cancelled");
    s.update(Msg::Browse);
    assert_eq!(s.update(Msg::Picked(Some("X:/Other".into()))), [Effect::Scan(PathBuf::from("X:/Other"))]);
}

#[test]
fn a_refused_folder_shows_nothing_to_move() {
    let mut s = open();
    s.update(Msg::Picked(Some("X:/Windows".into())));
    s.update(Msg::Seen(Err(Problem::Refused(Refusal::System))));
    assert!(s.rows.is_empty() && !s.busy);
    assert_eq!(s.problem, Some(Problem::Refused(Refusal::System)));
}

fn said(a: &App) -> Vec<String> {
    let words = |n: &accesskit::Node| {
        let text = if n.role() == Role::Label { n.value() } else { n.label() };
        text.unwrap_or_default().to_owned()
    };
    a.access_snapshot().page.iter().map(|(_, n)| words(n)).collect()
}

#[test]
fn opening_it_looks_at_downloads_and_shows_each_move() {
    let mut settings = prune_core::settings::begin("en-US", false);
    settings.set_rest("moduleOrganizer", true.into());
    let downloads = Some("X:/Downloads".to_string());
    let mut a = App::new(Startup { settings, downloads, reduced_motion: true, ..Startup::default() });
    let _ = a.update(Message::Navigate(Screen::Organizer));
    assert!(a.organizer().busy);
    let _ = a.update(Message::Organizer(Msg::Seen(Ok(seen()))));
    assert!(said(&a).iter().any(|w| w.contains("a.pdf") && w.contains("Documents")), "{:?}", said(&a));
}
