//! The side bar as arranged: the order of the tabs, which are hidden, the side
//! it is on and whether it says their names.

use prune_app::app::{App, KeyInput, Message, Startup as Launch};
use prune_app::bar::Bar;
use prune_app::rail::{COLLAPSED_WIDTH, EXPANDED_WIDTH};
use prune_app::screen::Screen;
use prune_core::settings::Settings;
use serde_json::{Value, json};

fn with(pairs: &[(&str, Value)]) -> Settings {
    let mut s = Settings::default();
    for (k, v) in pairs {
        s.set_rest(k, v.clone());
    }
    s
}

fn listed(pairs: &[(&str, Value)]) -> Vec<Screen> {
    Bar::of(&with(pairs)).listed()
}

use Screen::{Applications, Dashboard, DeepClean, DiskMap, Duplicates, Features, Quarantine, Settings as Set, Startup};

/// What someone who never touched it has.
const TODAY: [Screen; 9] =
    [Dashboard, DiskMap, Applications, Quarantine, Startup, Duplicates, DeepClean, Features, Set];

#[test]
fn nothing_changes_until_somebody_asks() {
    let bar = Bar::of(&Settings::default());
    assert_eq!(bar.listed(), TODAY);
    assert_eq!(bar.first(), Dashboard);
    assert!(!bar.right && !bar.names);
}

#[test]
fn the_saved_order_is_the_order_and_a_word_prune_does_not_know_is_passed_over() {
    let order = json!([
        "deepclean",
        "a-newer-tab",
        "dashboard",
        "diskmap",
        "applications",
        "quarantine",
        "startup",
        "duplicates",
        "features",
        "deepclean",
        "settings"
    ]);
    let got = listed(&[("tabOrder", order)]);
    assert_eq!(got[..3], [DeepClean, Dashboard, DiskMap]);
    assert_eq!(got.iter().filter(|s| **s == DeepClean).count(), 1);
    assert_eq!(*got.last().unwrap(), Set, "Settings stays at the foot");
}

#[test]
fn a_tab_the_saved_order_does_not_name_goes_after_the_one_it_follows() {
    // Saved before Disk Map and Startup were there.
    let order = json!(["applications", "dashboard", "quarantine", "duplicates", "deepclean", "features"]);
    let got = listed(&[("tabOrder", order)]);
    let want = [Applications, Dashboard, DiskMap, Quarantine, Startup, Duplicates, DeepClean, Features, Set];
    assert_eq!(got, want);
}

#[test]
fn hiding_takes_a_tab_out_and_settings_cannot_be_hidden() {
    let got = listed(&[("tabsHidden", json!(["diskmap", "settings", "nonsense"]))]);
    assert!(!got.contains(&DiskMap) && got.contains(&Set));
    // An added feature has one switch, on More features; the list of hidden
    // ones does not speak of it.
    let got = listed(&[("tabsHidden", json!(["duplicates"]))]);
    assert!(got.contains(&Duplicates));
    assert!(!listed(&[("moduleDuplicates", json!(false))]).contains(&Duplicates));
}

#[test]
fn prune_opens_on_the_first_tab_and_on_settings_when_every_one_is_hidden() {
    let first = |pairs: &[(&str, Value)]| Bar::of(&with(pairs)).first();
    assert_eq!(first(&[("tabsHidden", json!(["dashboard"]))]), DiskMap);
    assert_eq!(first(&[("tabOrder", json!(["startup", "dashboard"]))]), Startup);
    let none = [
        ("tabsHidden", json!(["dashboard", "diskmap", "applications", "startup", "deepclean", "features"])),
        ("moduleDuplicates", json!(false)),
        ("moduleQuarantine", json!(false)),
    ];
    assert_eq!(first(&none), Set);
}

#[test]
fn moving_goes_past_the_tabs_that_are_shown() {
    let s = with(&[("tabsHidden", json!(["diskmap"]))]);
    let moved = Bar::of(&s).moved(Applications, -1);
    let got = listed(&[("tabsHidden", json!(["diskmap"])), ("tabOrder", moved)]);
    assert_eq!(got[..2], [Applications, Dashboard]);
    // Past the top is where it was.
    let same = Bar::of(&Settings::default()).moved(Dashboard, -1);
    assert_eq!(listed(&[("tabOrder", same)]), TODAY);
}

#[test]
fn a_dragged_tab_takes_the_place_of_the_one_it_is_over() {
    let moved = Bar::of(&Settings::default()).placed(DeepClean, DiskMap);
    assert_eq!(listed(&[("tabOrder", moved)])[..3], [Dashboard, DeepClean, DiskMap]);
    let moved = Bar::of(&Settings::default()).placed(Dashboard, Applications);
    assert_eq!(listed(&[("tabOrder", moved)])[..3], [DiskMap, Applications, Dashboard]);
}

// ---------------------------------------------------------------- in the app

fn app(pairs: &[(&str, Value)]) -> App {
    App::new(Launch { settings: with(pairs), reduced_motion: true, ..Launch::default() })
}

fn names(a: &App) -> Vec<String> {
    a.access_snapshot().nav.into_iter().map(|(name, _)| name).collect()
}

fn ctrl(a: &mut App, n: usize) {
    let _ = a.update(Message::Key(KeyInput::ctrl(&n.to_string(), &format!("Digit{n}"))));
}

#[test]
fn the_app_opens_on_the_first_tab_with_the_mark_on_it() {
    let a = app(&[("tabsHidden", json!(["dashboard"]))]);
    assert_eq!(a.screen(), DiskMap);
    assert_eq!(a.mark(), prune_app::rail::mark_anchor(DiskMap, a.bar()));
    assert_eq!(app(&[]).screen(), Dashboard);
}

#[test]
fn the_side_bar_and_ctrl_digits_follow_the_order_and_what_is_hidden() {
    // Saved the way the app saves it: every tab named.
    let order = Bar::of(&Settings::default()).placed(DeepClean, Dashboard);
    let mut a = app(&[("tabOrder", order), ("tabsHidden", json!(["diskmap"]))]);
    let got = names(&a);
    assert_eq!(got[..2], ["Deep Clean", "Dashboard"], "{got:?}");
    assert!(!got.iter().any(|n| n == "Disk Map"), "{got:?}");
    assert_eq!(got.last().unwrap(), "Settings");
    ctrl(&mut a, 2);
    assert_eq!(a.screen(), Dashboard);
    ctrl(&mut a, 1);
    assert_eq!(a.screen(), DeepClean);
}

#[test]
fn with_names_the_bar_stays_wide_until_the_window_is_too_narrow() {
    let mut a = app(&[]);
    assert_eq!(a.rail_room(), COLLAPSED_WIDTH);
    let _ = a.update(Message::Settings(prune_app::settings::Msg::Set("tabNames", json!(true))));
    assert_eq!(a.rail_room(), EXPANDED_WIDTH);
    let _ = a.update(Message::WindowResized(1000.0));
    assert_eq!(a.rail_room(), COLLAPSED_WIDTH);
    let _ = a.update(Message::WindowResized(1400.0));
    assert_eq!(a.rail_room(), EXPANDED_WIDTH);
}
