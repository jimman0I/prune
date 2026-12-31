//! What Edit layout keeps.

use prune_app::layout::{self, Part};
use prune_app::screen::Screen;
use prune_core::settings::Settings;
use serde_json::{Value, json};

const DASH: Screen = Screen::Dashboard;

fn with(layout: Value) -> Settings {
    let mut s = Settings::default();
    s.set_rest(layout::KEY, layout);
    s
}

fn ids(s: &Settings) -> Vec<&'static str> {
    layout::arranged(s, DASH, Part::Cards).iter().map(|p| p.piece.id).collect()
}

const OWN: [&str; 7] = ["actions", "space", "largest", "clean", "waiting", "checks", "activity"];

#[test]
fn untouched_it_is_prunes_own_with_nothing_hidden_or_halved() {
    let s = Settings::default();
    assert_eq!(ids(&s), OWN);
    assert!(layout::arranged(&s, DASH, Part::Cards).iter().all(|p| !p.hidden && !p.half));
    assert!(!layout::changed(&s, DASH));
    assert!(layout::pieces(Screen::Settings, Part::Cards).is_empty());
}

#[test]
fn a_move_is_kept_and_the_ends_do_not_go_further() {
    let s = with(layout::moved(&Settings::default(), DASH, Part::Cards, "clean", -1));
    assert_eq!(ids(&s), ["actions", "space", "clean", "largest", "waiting", "checks", "activity"]);
    let s = with(layout::moved(&s, DASH, Part::Cards, "actions", -1));
    assert_eq!(ids(&s)[0], "actions");
    let s = with(layout::moved(&s, DASH, Part::Cards, "activity", 1));
    assert_eq!(ids(&s)[6], "activity");
}

#[test]
fn hiding_and_halving_are_switched_back_the_same_way() {
    let s = with(layout::hiding(&Settings::default(), DASH, Part::Cards, "largest"));
    assert!(!layout::shown(&s, DASH, Part::Cards).contains(&"largest"));
    let s = with(layout::halved(&s, DASH, "clean"));
    assert!(layout::arranged(&s, DASH, Part::Cards).iter().any(|p| p.piece.id == "clean" && p.half));
    assert!(layout::changed(&s, DASH));
    let s = with(layout::hiding(&s, DASH, Part::Cards, "largest"));
    let s = with(layout::halved(&s, DASH, "clean"));
    assert!(!layout::changed(&s, DASH));
}

#[test]
fn reset_takes_one_screens_away_and_leaves_the_others() {
    let s = with(json!({"dashboard": {"cards": {"hidden": ["space"]}}, "startup": {"columns": {"hidden": ["x"]}}}));
    let after = layout::reset(&s, DASH);
    assert_eq!(after, json!({"startup": {"columns": {"hidden": ["x"]}}}));
}

#[test]
fn a_saved_order_from_another_version_still_shows_everything() {
    // "actions", "waiting" and "checks" are new to it, and one it names is gone.
    let s = with(json!({"dashboard": {"cards": {"order": ["activity", "gone", "clean", "space", "largest"]}}}));
    assert_eq!(ids(&s), ["actions", "activity", "clean", "waiting", "checks", "space", "largest"]);
    // Nonsense is Prune's own.
    assert_eq!(ids(&with(json!("nonsense"))), OWN);
}
