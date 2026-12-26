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
