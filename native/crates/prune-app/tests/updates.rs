//! The App updates module: what each press asks for, what is ticked and what the
//! screen says. Nothing here starts winget; the work it asks for is looked at,
//! not done.
use prune_app::app::{App, Message, Startup};
use prune_app::installer::{Effect, Installer, Msg, Status};
use prune_app::screen::Screen;
use prune_core::winget::{Outcome, Package, Source};

fn newer(id: &str, from: &str, to: &str) -> (Package, String) {
    (Package { id: id.into(), name: id.into(), version: to.into(), source: Source::Winget }, from.into())
}

fn found() -> Vec<(Package, String)> {
    vec![newer("Sample.Editor", "2.0", "2.1"), newer("Sample.Player", "25.01", "26.06")]
}

fn checked() -> Installer {
    let mut s = Installer::updates();
    assert_eq!(s.opened(), [Effect::Look]);
    assert_eq!(s.update(Msg::Looked(true)), [Effect::Check(1)], "opening it is asking");
    assert!(s.searching);
    assert_eq!(s.update(Msg::Checked(1, Ok(found()))), [], "nothing more is asked about each");
    s
}

#[test]
fn what_is_newer_is_listed_with_what_is_installed_and_nothing_is_ticked() {
    let s = checked();
    assert_eq!(s.rows.len(), 2);
    assert_eq!((s.rows[0].from.as_deref(), s.rows[0].version()), (Some("2.0"), "2.1"));
    assert!(s.rows.iter().all(|r| r.tickable() && !r.ticked));
}

#[test]
fn without_winget_nothing_is_asked() {
    let mut s = Installer::updates();
    s.opened();
    assert_eq!(s.update(Msg::Looked(false)), []);
    assert_eq!(s.update(Msg::Check), []);
}

#[test]
fn checking_again_drops_the_answer_that_was_on_its_way() {
    let mut s = checked();
    assert_eq!(s.update(Msg::Check), [Effect::Check(2)]);
    assert_eq!(s.update(Msg::Checked(1, Ok(Vec::new()))), []);
    assert_eq!(s.rows.len(), 2);
    assert!(s.searching);
    s.update(Msg::Checked(2, Err("no network".into())));
    assert_eq!(s.problem.as_deref(), Some("no network"));
}

#[test]
fn the_ticked_ones_are_updated_one_at_a_time_after_being_asked() {
    let mut s = checked();
    assert_eq!(s.update(Msg::Install), [], "not before the question");
    s.update(Msg::TickAll);
    s.update(Msg::Ask);
    let first = found()[0].0.clone();
    assert_eq!(s.update(Msg::Install), [Effect::Upgrade(first.clone())]);
    assert_eq!(s.update(Msg::Check), [], "the list stays as it is while winget works");
    let next = found()[1].0.clone();
    assert_eq!(s.update(Msg::Installed(first, Outcome::Installed)), [Effect::Upgrade(next)]);
    assert_eq!(s.rows[0].status, Status::Installed);
}

#[test]
fn only_the_small_updates_are_ticked_for_the_person() {
    let mut s = checked();
    s.tick_small();
    let ticked: Vec<&str> = s.rows.iter().filter(|r| r.ticked).map(|r| r.package.id.as_str()).collect();
    assert_eq!(ticked, ["Sample.Editor"]);
}

fn app(mode: &str) -> App {
    let mut settings = prune_core::settings::begin("en-US", false);
    settings.set_rest("interfaceMode", mode.into());
    settings.set_rest("moduleUpdates", true.into());
    App::new(Startup { settings, reduced_motion: true, ..Startup::default() })
}

fn names(a: &App) -> Vec<String> {
    let words = |n: &accesskit::Node| {
        let text = if n.role() == accesskit::Role::Label { n.value() } else { n.label() };
        text.unwrap_or_default().to_owned()
    };
    a.access_snapshot().page.iter().map(|(_, n)| words(n)).collect()
}

fn answer(a: &mut App) {
    let _ = a.update(Message::Updates(Msg::Looked(true)));
    let _ = a.update(Message::Updates(Msg::Checked(1, Ok(found()))));
}

fn says(a: &App, words: &str) -> bool {
    names(a).iter().any(|n| n.contains(words))
}

#[test]
fn the_screen_says_what_would_be_updated_to_what() {
    let mut a = app("full");
    let _ = a.update(Message::Navigate(Screen::Updates));
    assert_eq!(a.screen(), Screen::Updates);
    answer(&mut a);
    assert!(says(&a, "Sample.Editor, 2.0 \u{2192} 2.1"), "{:?}", names(&a));
    assert!(says(&a, "Update (0)"), "{:?}", names(&a));
    assert!(a.updates().rows.iter().all(|r| !r.ticked), "Full ticks nothing by itself");
}

#[test]
fn simple_arrives_with_the_small_updates_ticked_and_an_untick_stays() {
    let mut a = app("simple");
    let _ = a.update(Message::Navigate(Screen::Updates));
    answer(&mut a);
    assert!(says(&a, "Update (1)"), "{:?}", names(&a));
    let editor = found()[0].0.clone();
    let _ = a.update(Message::Updates(Msg::Tick(editor)));
    assert!(says(&a, "Update (0)"), "an untick is not undone: {:?}", names(&a));
}

#[test]
fn a_look_at_it_is_made_up() {
    let s = Installer::preview_updates();
    assert!(s.rows.iter().all(|r| r.from.is_some() && r.package.id.starts_with("Sample.")));
}

#[test]
fn the_small_update_is_marked_and_the_big_one_is_not() {
    let mut a = app("full");
    let _ = a.update(Message::Navigate(Screen::Updates));
    answer(&mut a);
    let snap = a.access_snapshot();
    let marked: Vec<&str> = snap
        .page
        .iter()
        .filter(|(_, n)| n.description() == Some("Recommended"))
        .filter_map(|(_, n)| n.label())
        .collect();
    assert_eq!(marked.len(), 1, "{:?}", names(&a));
    assert!(marked[0].contains("2.0 \u{2192} 2.1"), "{marked:?}");
}

#[test]
fn recommended_ticks_the_marked_rows_and_no_others() {
    let mut s = checked();
    s.update(Msg::TickAll);
    s.update(Msg::Ask);
    s.update(Msg::Recommended);
    assert!(!s.asking, "a changed choice is asked about again");
    let ticked: Vec<&str> = s.rows.iter().filter(|r| r.ticked).map(|r| r.package.id.as_str()).collect();
    assert_eq!(ticked, ["Sample.Editor"]);
}

#[test]
fn recommended_is_a_button_on_the_screen() {
    let mut a = app("full");
    let _ = a.update(Message::Navigate(Screen::Updates));
    answer(&mut a);
    assert!(says(&a, "Recommended"), "{:?}", names(&a));
}
