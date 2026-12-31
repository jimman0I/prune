//! The Fresh PC setup screen. Its effects are looked at, never carried out: no
//! restore point, no registry write and no app removed.
use prune_app::app::{App, Message, Startup};
use prune_app::fresh::{Effect, Fresh, Msg, Step};
use prune_app::screen::Screen;
use prune_core::fresh_setup::Extra;
use prune_core::uninstall::restore_point::Guard;

fn looked(a: &mut Fresh) {
    let extras = vec![Extra { full_name: "Sol_1".into(), name: "Solitaire".into() }];
    a.update(Msg::Looked { done: vec!["hidden".into()], extras });
}

fn chosen(elevated: bool) -> Fresh {
    let mut a = Fresh::default();
    looked(&mut a);
    a.update(Msg::Tick("extensions"));
    a.update(Msg::TickApp("Sol_1".into()));
    a.update(Msg::Review);
    a.update(Msg::Apply { elevated });
    a
}

#[test]
fn nothing_is_ticked_and_what_is_already_so_cannot_be() {
    let mut a = Fresh::default();
    looked(&mut a);
    assert!(a.ticked.is_empty() && a.apps.is_empty());
    a.update(Msg::Tick("hidden"));
    a.update(Msg::Review);
    assert!(a.ticked.is_empty() && a.step == Step::Choose);
}

#[test]
fn a_restore_point_is_made_before_anything_is_changed() {
    let mut a = Fresh::default();
    looked(&mut a);
    a.update(Msg::Tick("extensions"));
    a.update(Msg::Review);
    assert!(a.step == Step::Review);
    let effects = a.update(Msg::Apply { elevated: true });
    assert!(matches!(&effects[..], [Effect::Point]), "{effects:?}");
    let effects = a.update(Msg::Point(Guard { created: true, ..Guard::default() }));
    assert!(matches!(&effects[..], [Effect::Apply { tweaks, .. }] if tweaks == &["extensions"]), "{effects:?}");
}

#[test]
fn without_a_restore_point_it_waits_to_be_told() {
    let mut a = chosen(true);
    let failed = Guard { reason: "off".into(), ..Guard::default() };
    assert!(a.update(Msg::Point(failed)).is_empty());
    assert!(a.step == Step::NoPoint("off".into()));
    let effects = a.update(Msg::ApplyAnyway);
    assert!(matches!(&effects[..], [Effect::Apply { apps, .. }] if apps == &["Sol_1"]), "{effects:?}");
}

#[test]
fn when_done_the_ticks_are_cleared_and_it_looks_again() {
    let mut a = chosen(true);
    a.update(Msg::Point(Guard { recent: true, ..Guard::default() }));
    let effects = a.update(Msg::Done { journal: Default::default(), failed: vec!["Solitaire: no".into()] });
    assert!(matches!(&effects[..], [Effect::Save, Effect::Look]), "{effects:?}");
    assert!(a.ticked.is_empty() && a.apps.is_empty() && a.step == Step::Choose);
    assert_eq!(a.failed, ["Solitaire: no"]);
}

fn said(elevated: bool) -> String {
    let mut settings = prune_core::settings::begin("en-US", false);
    settings.set_rest("moduleFreshSetup", true.into());
    let mut a = App::new(Startup { settings, elevated, reduced_motion: true, ..Startup::default() });
    let _ = a.update(Message::Navigate(Screen::FreshSetup));
    let extras = vec![Extra { full_name: "Sol_1".into(), name: "Solitaire".into() }];
    let _ = a.update(Message::FreshSetup(Msg::Looked { done: Vec::new(), extras }));
    let _ = a.update(Message::FreshSetup(Msg::Tick("extensions")));
    let _ = a.update(Message::FreshSetup(Msg::Review));
    let snap = a.access_snapshot();
    let words = snap.page.iter().filter_map(|(_, n)| n.value().or(n.label()).map(str::to_owned));
    words.collect::<Vec<_>>().join("\n")
}

#[test]
fn the_review_says_what_will_happen_and_what_a_restore_point_needs() {
    let words = said(false);
    for needle in ["Show file name extensions", "Apply without a restore point", "Restart Prune as administrator"] {
        assert!(words.contains(needle), "{needle}: {words}");
    }
    let words = said(true);
    assert!(words.contains("A restore point is made first"), "{words}");
    assert!(!words.contains("Restart Prune as administrator"), "{words}");
}

const NEWS: &str = "Microsoft.BingNews_1_x64__a";
const CALC: &str = "Microsoft.WindowsCalculator_1_x64__a";

fn with_apps(a: &mut Fresh) {
    let extras = [(NEWS, "News"), (CALC, "Calculator")];
    let extras = extras.map(|(full_name, name)| Extra { full_name: full_name.into(), name: name.into() });
    a.update(Msg::Looked { done: vec!["extensions".into()], extras: extras.into() });
}

#[test]
fn recommended_ticks_the_short_list_and_nothing_else() {
    let mut a = Fresh::default();
    with_apps(&mut a);
    a.update(Msg::Tick("hidden"));
    assert!(a.update(Msg::Recommended).is_empty(), "nothing is changed by ticking");
    assert_eq!(a.apps, [NEWS]);
    assert!(a.ticked.iter().any(|t| t == "diagnostics") && a.ticked.len() == 9, "{:?}", a.ticked);
    assert!(!a.ticked.iter().any(|t| t == "extensions" || t == "hidden"), "done already, or not its choice");
    a.update(Msg::Clear);
    assert!(a.ticked.is_empty() && a.apps.is_empty());
}

#[test]
fn the_one_button_of_simple_mode_still_shows_the_list_first() {
    let mut a = Fresh::default();
    with_apps(&mut a);
    assert!(a.update(Msg::Quick).is_empty());
    assert!(a.step == Step::Review && !a.ticked.is_empty());
}

#[test]
fn what_needs_administrator_rights_is_not_tried_without_them() {
    let mut a = Fresh::default();
    looked(&mut a);
    a.update(Msg::Tick("ipv6"));
    a.update(Msg::Review);
    assert!(a.update(Msg::Apply { elevated: false }).is_empty());
    assert!(a.step == Step::Review);
    assert!(matches!(&a.update(Msg::Apply { elevated: true })[..], [Effect::Point]));
}

#[test]
fn windows_10_is_offered_what_4_0_had() {
    let mut a = Fresh { older: true, ..Fresh::default() };
    with_apps(&mut a);
    assert_eq!(a.extras.as_deref().map(<[Extra]>::len), Some(1), "Calculator is new to the list");
    a.update(Msg::Recommended);
    assert_eq!(a.ticked, ["suggestions", "silentApps", "advertising", "lockTips"]);
}

fn page(mode: Option<prune_core::interface::Mode>, msgs: &[Msg]) -> String {
    let mut settings = prune_core::settings::begin("en-US", false);
    settings.set_rest("moduleFreshSetup", true.into());
    if let Some(mode) = mode {
        prune_core::interface::choose(&mut settings, mode);
    }
    let mut a = App::new(Startup { settings, elevated: true, reduced_motion: true, ..Startup::default() });
    let _ = a.update(Message::Navigate(Screen::FreshSetup));
    let _ = a.update(Message::FreshSetup(Msg::Looked { done: Vec::new(), extras: Vec::new() }));
    for msg in msgs {
        let _ = a.update(Message::FreshSetup(msg.clone()));
    }
    let snap = a.access_snapshot();
    let words = snap.page.iter().filter_map(|(_, n)| n.value().or(n.label()).map(str::to_owned));
    words.collect::<Vec<_>>().join("\n")
}

#[test]
fn the_deep_changes_are_folded_and_each_says_to_be_careful() {
    let words = page(None, &[]);
    assert!(words.contains("Deep changes") && words.contains("Show deep changes"), "{words}");
    assert!(!words.contains("Turn off IPv6"), "{words}");
    let words = page(None, &[Msg::Deep]);
    assert!(words.contains("Careful: Turn off IPv6"), "{words}");
    let words = page(None, &[Msg::Filter("ipv6".into())]);
    assert!(words.contains("Turn off IPv6") && !words.contains("Show hidden files"), "{words}");
}

#[test]
fn simple_mode_is_one_card_and_one_button() {
    let words = page(Some(prune_core::interface::Mode::Simple), &[]);
    assert!(words.contains("Recommended turns off adverts"), "{words}");
    assert!(!words.contains("Show hidden files") && !words.contains("Turn off IPv6"), "{words}");
}
