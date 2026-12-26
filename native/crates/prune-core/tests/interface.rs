//! Simple or Full: which one is chosen, and which one is offered before that.
use prune_core::interface::{self, Mode, choose, chosen, mode, offered};
use prune_core::settings::{Settings, begin};
use serde_json::json;

#[test]
fn a_first_start_is_offered_simple_and_has_not_chosen() {
    let s = begin("en-US", false);
    assert_eq!((chosen(&s), offered(&s), mode(&s)), (None, Mode::Simple, Mode::Full));
}

/// Nothing may disappear from someone who is updating.
#[test]
fn a_file_of_an_earlier_version_is_offered_full() {
    let s = Settings::default();
    assert_eq!((chosen(&s), offered(&s), mode(&s)), (None, Mode::Full, Mode::Full));
}

#[test]
fn the_choice_is_kept_in_the_settings_file() {
    let mut s = begin("en-US", false);
    for picked in [Mode::Simple, Mode::Full] {
        choose(&mut s, picked);
        let read: Settings = serde_json::from_value(serde_json::to_value(&s).unwrap()).unwrap();
        assert_eq!((chosen(&read), mode(&read)), (Some(picked), picked));
    }
}

#[test]
fn a_value_that_is_neither_shows_everything() {
    let mut s = Settings::default();
    s.set_rest("interfaceMode", json!("tiny"));
    assert_eq!((chosen(&s), mode(&s)), (Some(Mode::Full), Mode::Full));
}

#[test]
fn a_new_module_is_off_until_someone_switches_it_on() {
    use prune_core::interface::{BROKEN_SHORTCUTS, modules};
    let mut s = Settings::default();
    assert!(!modules(&s).broken_shortcuts);
    s.set_rest(BROKEN_SHORTCUTS, serde_json::json!(true));
    assert!(modules(&s).broken_shortcuts);
}

#[test]
fn the_shortcuts_to_leave_alone_are_kept_in_the_settings() {
    use prune_core::shortcuts::{ignored, set_ignored};
    let mut s = Settings::default();
    assert!(ignored(&s).is_empty());
    set_ignored(&mut s, &[r"C:\Desk\A.lnk".to_owned()]);
    assert_eq!(ignored(&s), [r"C:\Desk\A.lnk"]);
    set_ignored(&mut s, &[]);
    assert!(ignored(&s).is_empty());
}

#[test]
fn a_screen_is_visited_for_the_first_time_once() {
    let mut s = Settings::default();
    assert!(interface::first_visit(&mut s, "startup"));
    assert!(!interface::first_visit(&mut s, "startup"));
    assert!(interface::first_visit(&mut s, "diskmap"));
}
