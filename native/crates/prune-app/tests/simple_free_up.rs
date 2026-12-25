//! Free up space in Simple mode: one short list of what is safe to clean, one
//! button, and the same question before anything moves as in Full mode.
use prune_app::app::{App, Message, Startup};
use prune_app::deep_clean::Msg;
use prune_app::deep_clean::biggest::Biggest;
use prune_app::deep_clean::fixture;
use prune_app::screen::Screen;
use prune_app::settings::Msg as Set;
use prune_core::disk::biggest::Folder;

fn app(mode: &str) -> App {
    let mut a = App::new(Startup { reduced_motion: true, ..Startup::default() });
    let _ = a.update(Message::Settings(Set::Set("interfaceMode", mode.into())));
    let _ = a.update(Message::Navigate(Screen::DeepClean));
    a
}

/// Simple mode with a finished scan of made-up sizes.
fn scanned() -> App {
    let mut a = app("simple");
    fixture::list(&mut a);
    fixture::scan(&mut a, false, false);
    a
}

fn send(a: &mut App, msg: Msg) {
    let _ = a.update(Message::DeepClean(msg));
}

fn words(a: &App) -> String {
    let snap = a.access_snapshot();
    let mut said = vec![snap.heading, snap.summary];
    for node in &snap.page {
        said.extend(format!("{node:?}").replace(r"\\", r"\").lines().map(str::to_owned));
    }
    said.join("\n")
}

/// The rules on the short list, and the ones the clean that just began takes.
fn listed(a: &App) -> Vec<String> {
    a.deep_clean().plan().ids
}

#[test]
fn the_list_is_only_what_loses_nothing() {
    let a = scanned();
    let ids = listed(&a);
    assert!(!ids.is_empty(), "the made-up scan found something safe");
    let s = a.deep_clean();
    for row in s.rows().filter(|r| ids.contains(&r.rule.id)) {
        assert!(row.rule.recommended && !row.rule.risky && !row.rule.confirm_every_time, "{}", row.rule.id);
        assert!(row.size().is_some_and(|b| b > 0), "{}", row.rule.id);
    }
}

#[test]
fn clean_recommended_asks_first_and_takes_the_list_not_the_ticks_of_full_mode() {
    let mut a = scanned();
    let ids = listed(&a);
    let ticks = a.deep_clean().selected.clone();
    send(&mut a, Msg::LeaveOut(ids[0].clone()));
    send(&mut a, Msg::AskRecommended);
    assert!(a.deep_clean().confirming, "nothing is removed before the question");
    assert!(!a.deep_clean().cleaning);
    send(&mut a, Msg::Clean);
    let taken = a.deep_clean().receipt.clone().expect("the clean began");
    assert_eq!(taken, ids[1..].iter().cloned().collect());
    assert_eq!(a.deep_clean().selected, ticks, "Full mode's ticks are left alone");
}

#[test]
fn leaving_everything_out_leaves_nothing_to_ask_about() {
    let mut a = scanned();
    for id in listed(&a) {
        send(&mut a, Msg::LeaveOut(id));
    }
    send(&mut a, Msg::AskRecommended);
    assert!(!a.deep_clean().confirming);
}

#[test]
fn a_finished_clean_keeps_full_modes_ticks() {
    let mut a = scanned();
    let ids = listed(&a);
    let ticks = a.deep_clean().selected.clone();
    send(&mut a, Msg::AskRecommended);
    send(&mut a, Msg::Clean);
    let taken: Vec<(String, u64)> = ids.iter().map(|id| (id.clone(), 1024)).collect();
    fixture::clean(&mut a, &taken, false, false);
    assert!(a.deep_clean().result.is_some() && !a.deep_clean().confirming);
    assert_eq!(a.deep_clean().selected, ticks);
}

#[test]
fn review_everything_shows_the_tree_and_can_be_left_again() {
    let mut a = scanned();
    assert!(words(&a).contains("Review everything"));
    assert!(!words(&a).contains("Select everything"), "the tree's bar is not there");
    send(&mut a, Msg::ReviewEverything(true));
    assert!(words(&a).contains("Select everything") && words(&a).contains("Show recommended only"));
    send(&mut a, Msg::ReviewEverything(false));
    assert!(!words(&a).contains("Select everything"));
}

#[test]
fn the_short_list_says_what_it_would_free_and_why_and_links_to_what_was_removed() {
    let a = scanned();
    let said = words(&a);
    for part in
        ["Free up space", "Can be cleaned:", "Clean recommended", "Recently removed", "never anything that loses data"]
    {
        assert!(said.contains(part), "{part}: {said}");
    }
}

#[test]
fn full_mode_is_the_tree_as_it_was() {
    let mut a = app("full");
    fixture::list(&mut a);
    fixture::scan(&mut a, false, false);
    let said = words(&a);
    assert!(said.contains("Select everything") && !said.contains("Show recommended only"));
}

// ------------------------------------------------------------- biggest folders

fn folder(path: &str, size: u64) -> Folder {
    Folder { path: path.into(), size }
}

fn looking(a: &App) -> Option<u64> {
    match a.deep_clean().biggest {
        Biggest::Looking { number, .. } => Some(number),
        _ => None,
    }
}

#[test]
fn the_drive_is_only_looked_through_when_asked() {
    let mut a = scanned();
    assert!(matches!(a.deep_clean().biggest, Biggest::Unasked));
    assert!(words(&a).contains("Biggest folders"));
    send(&mut a, Msg::FindBiggest);
    assert!(looking(&a).is_some());
    assert!(words(&a).contains("Scanning drive"));
}

#[test]
fn what_is_found_is_listed_with_its_size_and_can_be_opened() {
    let mut a = scanned();
    send(&mut a, Msg::FindBiggest);
    let number = looking(&a).expect("looking");
    let found = vec![folder(r"C:\Games\Starforge", 93 * 1024 * 1024 * 1024), folder(r"C:\Windows", 1024)];
    send(&mut a, Msg::BiggestFound(number, Ok(found)));
    let said = words(&a);
    for part in [r"C:\Games\Starforge", "93 GB", r"C:\Windows", "Open folder"] {
        assert!(said.contains(part), "{part}: {said}");
    }
}

#[test]
fn a_stopped_search_says_nothing_later() {
    let mut a = scanned();
    send(&mut a, Msg::FindBiggest);
    let number = looking(&a).expect("looking");
    send(&mut a, Msg::StopBiggest);
    send(&mut a, Msg::BiggestFound(number, Ok(vec![folder(r"C:\Late", 5)])));
    assert!(matches!(a.deep_clean().biggest, Biggest::Unasked));
    assert!(!words(&a).contains(r"C:\Late"));
}
