//! The Broken shortcuts module: what each press asks for. Nothing here reads or
//! changes a shortcut; the work it asks for is looked at, not done.
use std::sync::Arc;

use prune_app::broken_links::{BrokenLinks, Effect, Gone, Msg, Said};
use prune_core::shortcuts::{Broken, Place};

fn link(name: &str) -> Broken {
    Broken {
        path: format!(r"C:\Desk\{name}.lnk"),
        name: name.into(),
        place: Place::Desktop,
        target: format!(r"C:\Apps\{name}.exe"),
        sure: false,
    }
}

fn path(name: &str) -> String {
    link(name).path
}

fn read(names: &[&str]) -> BrokenLinks {
    let mut s = BrokenLinks::default();
    let effects = s.opened();
    let [Effect::Read(n)] = effects[..] else { panic!("{effects:?}") };
    s.update(Msg::Loaded(n, Ok(Arc::new(names.iter().map(|n| link(n)).collect()))));
    s
}

fn shown(s: &BrokenLinks) -> Vec<&str> {
    s.shown().iter().map(|b| b.name.as_str()).collect()
}

#[test]
fn it_reads_when_first_opened_and_an_older_answer_is_dropped() {
    let mut s = BrokenLinks::default();
    let first = s.opened();
    assert_eq!(first, [Effect::Read(1)]);
    assert_eq!(s.opened(), [], "once is enough");
    assert_eq!(s.update(Msg::Refresh), [Effect::Read(2)]);
    s.update(Msg::Loaded(1, Ok(Arc::new(vec![link("Old")]))));
    assert!(s.found.is_none());
}

#[test]
fn an_ignored_shortcut_is_set_aside_and_can_be_brought_back() {
    let mut s = read(&["A", "B"]);
    assert_eq!(s.update(Msg::Ignore(path("A"))), [Effect::SaveIgnored(vec![path("A")])]);
    assert_eq!(shown(&s), ["B"]);
    assert_eq!(s.ignored_found().len(), 1);
    assert_eq!(s.update(Msg::Unignore(path("A"))), [Effect::SaveIgnored(vec![])]);
    assert_eq!(shown(&s), ["A", "B"]);
}

#[test]
fn remove_all_leaves_the_ignored_ones_alone() {
    let mut s = read(&["A", "B", "C"]);
    s.update(Msg::Ignore(path("B")));
    let asked = s.update(Msg::RemoveAll);
    assert_eq!(asked, [Effect::Remove(vec![path("A"), path("C")])]);
    // Nothing can be asked for twice while it is being done.
    assert_eq!(s.update(Msg::RemoveAll), []);
    assert_eq!(s.update(Msg::Remove(path("A"))), []);
    assert_eq!(s.update(Msg::Change(path("A"))), []);
}

#[test]
fn what_went_leaves_the_list_and_what_stayed_says_why() {
    let mut s = read(&["A", "B"]);
    s.update(Msg::RemoveAll);
    let gone = Gone { batch: "batch-1".into(), went: vec![path("A")], kept: Some("Access is denied.".into()) };
    let effects = s.update(Msg::Removed(vec![path("A"), path("B")], Ok(gone)));
    assert_eq!(shown(&s), ["B"]);
    let said = Said::Removed { count: 1, batch: "batch-1".into(), kept: Some("Access is denied.".into()) };
    assert_eq!(effects, [Effect::Say(said)]);
    assert_eq!(s.update(Msg::Remove(path("B"))), [Effect::Remove(vec![path("B")])], "not busy any more");
}

#[test]
fn choosing_no_file_changes_nothing() {
    let mut s = read(&["A"]);
    assert_eq!(s.update(Msg::Change(path("A"))), [Effect::Pick(path("A"))]);
    assert_eq!(s.update(Msg::Changed(path("A"), Ok(None))), []);
    assert_eq!(shown(&s), ["A"]);
    assert_eq!(s.update(Msg::Change(path("A"))), [Effect::Pick(path("A"))]);
}

#[test]
fn a_shortcut_given_a_new_target_leaves_the_list() {
    let mut s = read(&["A"]);
    s.update(Msg::Change(path("A")));
    let effects = s.update(Msg::Changed(path("A"), Ok(Some("batch-2".into()))));
    assert_eq!(effects, [Effect::Say(Said::Changed { name: "A".into(), batch: "batch-2".into() })]);
    assert!(shown(&s).is_empty());
}

#[test]
fn the_preview_is_made_up() {
    let s = BrokenLinks::preview();
    assert!(!s.shown().is_empty());
}

#[test]
fn recommended_ticks_only_what_is_surely_gone_and_the_ticked_are_removed() {
    let mut s = BrokenLinks::default();
    let effects = s.opened();
    let [Effect::Read(n)] = effects[..] else { panic!("{effects:?}") };
    let links = ["A", "B", "C"].map(|n| Broken { sure: n != "B", ..link(n) });
    s.update(Msg::Loaded(n, Ok(Arc::new(links.to_vec()))));
    assert_eq!(s.chosen(), 0, "nothing is ticked for you");
    assert_eq!(s.update(Msg::RemoveTicked), []);
    s.update(Msg::Tick(path("B")));
    s.update(Msg::Ignore(path("C")));
    s.update(Msg::Recommended);
    assert_eq!(s.chosen(), 1, "B is not sure, C is ignored");
    s.update(Msg::Tick(path("B")));
    assert_eq!(s.update(Msg::RemoveTicked), [Effect::Remove(vec![path("A"), path("B")])]);
    let gone = Gone { batch: "batch-1".into(), went: vec![path("A"), path("B")], kept: None };
    s.update(Msg::Removed(vec![path("A"), path("B")], Ok(gone)));
    assert_eq!(s.chosen(), 0);
}
