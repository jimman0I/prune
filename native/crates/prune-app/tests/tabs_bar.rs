//! The side bar as arranged: the order of the tabs, which are hidden, the side
//! it is on and whether it says their names.

use prune_app::bar::Bar;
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
