//! Toasts (`toastQueue.test.js`, and `ToastHost.render.test.jsx`'s behaviour
//! cases as state). Times are milliseconds handed in, never the clock.
use std::time::Duration;

use prune_app::toast::{
    ARM, DEFAULT_TTL, ERROR_TTL, MAX_TOASTS, NewToast, ToastAction, Toasts, Tone, UNDO_TTL, WARNING_TTL,
};

const NOW: u64 = 1_000_000;

fn plain(text: &str) -> NewToast {
    NewToast::new(text)
}
fn undo(text: &str) -> NewToast {
    NewToast { action: Some(("Undo".into(), ToastAction::Undo(vec![r"C:\q\1-a".into()]))), ..NewToast::new(text) }
}

#[test]
fn adds_a_toast_with_an_id_and_a_created_time_newest_first() {
    let mut t = Toasts::default();
    t.add(plain("first"), NOW);
    t.add(plain("Freed 2.4 GB"), NOW);
    let top = &t.list()[0];
    assert_eq!((top.message.as_str(), top.created_at, top.count), ("Freed 2.4 GB", NOW, 1));
    assert!(!top.id.is_empty() && top.id != t.list()[1].id);
    assert_eq!(t.list()[1].message, "first");
}

#[test]
fn counts_a_repeat_refreshing_its_timer_but_not_across_tones() {
    let mut t = Toasts::default();
    t.add(plain("Skipped a locked file"), NOW);
    t.add(plain("other"), NOW + 1000);
    t.add(plain("Skipped a locked file"), NOW + 3000);
    assert_eq!(t.list().len(), 2);
    assert_eq!((t.list()[0].count, t.list()[0].created_at), (2, NOW + 3000), "moved to the top, timer refreshed");
    t.add(NewToast { tone: Tone::Warning, ..plain("Skipped a locked file") }, NOW + 3100);
    assert_eq!(t.list().len(), 3);
    let mut late = Toasts::default();
    late.add(plain("x"), NOW);
    late.add(plain("x"), NOW + 8001);
    assert_eq!(late.list().len(), 2, "outside the 8 s window it is news again");
}

#[test]
fn caps_the_stack_and_ignores_a_toast_with_nothing_to_say() {
    let mut t = Toasts::default();
    for i in 0..MAX_TOASTS + 3 {
        t.add(plain(&format!("m{i}")), NOW);
    }
    assert_eq!(t.list().len(), MAX_TOASTS);
    assert_eq!(t.list()[0].message, format!("m{}", MAX_TOASTS + 2));
    assert!(!t.list().iter().any(|x| x.message == "m0"));
    t.add(plain(""), NOW);
    assert_eq!(t.list().len(), MAX_TOASTS);
}

#[test]
fn lives_by_its_tone_unless_told_otherwise() {
    let ttl = |n: NewToast| {
        let mut t = Toasts::default();
        t.add(n, NOW);
        t.list()[0].ttl
    };
    assert_eq!(ttl(plain("a")), DEFAULT_TTL);
    assert_eq!(ttl(NewToast { tone: Tone::Success, ..plain("a") }), DEFAULT_TTL);
    assert_eq!(ttl(NewToast { tone: Tone::Warning, ..plain("a") }), WARNING_TTL);
    assert_eq!(ttl(NewToast { tone: Tone::Danger, ..plain("a") }), ERROR_TTL);
    const { assert!(DEFAULT_TTL < WARNING_TTL && WARNING_TTL < ERROR_TTL && ERROR_TTL <= 30_000) };
    assert_eq!(ttl(NewToast { tone: Tone::Warning, ttl: Some(3000), ..plain("a") }), 3000);
    assert_eq!(ttl(NewToast { ttl: Some(0), ..plain("a") }), 0);
    assert_eq!(ttl(undo("Moved to Quarantine")), UNDO_TTL);
    const { assert!(UNDO_TTL >= DEFAULT_TTL * 3) };
    assert_eq!(ttl(NewToast { ttl: Some(20000), ..undo("x") }), 20000);
}

#[test]
fn expires_on_time_never_one_that_asked_to_stay_and_says_when_nothing_changed() {
    let mut t = Toasts::default();
    t.add(NewToast { ttl: Some(4000), ..plain("a") }, NOW);
    assert!(!t.expire(NOW + 3999));
    assert!(t.expire(NOW + 4001));
    assert!(t.list().is_empty());
    t.add(NewToast { ttl: Some(0), ..plain("stay") }, NOW);
    assert!(!t.expire(NOW + 10_000_000));
    assert_eq!(t.list().len(), 1);
}

#[test]
fn dismisses_just_the_one() {
    let mut t = Toasts::default();
    t.add(plain("a"), NOW);
    t.add(plain("b"), NOW);
    let id = t.list()[0].id.clone();
    assert!(t.dismiss(&id));
    assert_eq!(t.list().iter().map(|x| x.message.as_str()).collect::<Vec<_>>(), ["a"]);
    assert!(!t.dismiss("nope"));
}

#[test]
fn pausing_holds_it_and_the_paused_time_is_not_counted() {
    let mut t = Toasts::default();
    t.add(plain("a"), NOW);
    let id = t.list()[0].id.clone();
    assert!(t.pause(&id, NOW));
    assert!(!t.expire(NOW + 60_000));
    assert!(!t.pause(&id, NOW + 2000), "the first pause moment is kept");
    assert!(t.resume(&id, NOW + 10_000));
    assert!(!t.expire(NOW + 14_000 + 999));
    assert!(t.expire(NOW + 14_000 + 1001));
    assert!(!t.pause("nope", NOW));
    assert!(!t.resume("nope", NOW));
}

#[test]
fn a_repeat_on_a_held_toast_gets_a_full_life_from_when_it_is_let_go() {
    let mut t = Toasts::default();
    t.add(plain("a"), NOW);
    let id = t.list()[0].id.clone();
    t.pause(&id, NOW + 1000);
    t.add(plain("a"), NOW + 4000);
    assert_eq!(t.list()[0].count, 2);
    t.resume(&id, NOW + 9000);
    assert!(!t.expire(NOW + 9000 + 4999));
    assert!(t.expire(NOW + 9000 + 5001));
}

#[test]
fn an_undo_is_never_merged() {
    let mut t = Toasts::default();
    t.add(undo("Moved to Quarantine"), NOW);
    t.add(undo("Moved to Quarantine"), NOW + 10);
    t.add(plain("Moved to Quarantine"), NOW + 20);
    assert_eq!(t.list().len(), 3);
    assert!(t.list().iter().all(|x| x.count == 1));
    assert!(matches!(t.list()[2].action, Some((_, ToastAction::Undo(_)))));
}

// ------------------------------------------------------------- the host

#[test]
fn is_held_while_hovered_or_keyboard_focused_and_let_go_only_when_neither() {
    let mut t = Toasts::default();
    t.add(plain("a"), NOW);
    let id = t.list()[0].id.clone();
    t.hover(&id, true, NOW + 100);
    t.focus(&id, true, NOW + 200);
    t.hover(&id, false, NOW + 300);
    assert!(!t.expire(NOW + 60_000), "focus still inside");
    t.focus(&id, false, NOW + 60_000);
    assert!(!t.expire(NOW + 60_000 + 4800));
    assert!(t.expire(NOW + 60_000 + 5001));
}

#[test]
fn ignores_the_pointer_and_its_button_for_its_first_moments() {
    let mut t = Toasts::default();
    t.add(undo("Moved"), NOW);
    let id = t.list()[0].id.clone();
    assert!(!t.is_armed(&id, NOW + 349, false));
    assert!(t.is_armed(&id, NOW + ARM.as_millis() as u64, false));
    assert!(t.is_armed(&id, NOW, true), "at once under reduced motion");
}

#[test]
fn runs_the_action_once_and_takes_the_toast_away_first() {
    let mut t = Toasts::default();
    t.add(undo("Moved"), NOW);
    let id = t.list()[0].id.clone();
    assert!(t.press(&id, NOW + 100).is_none(), "not armed yet");
    assert_eq!(t.press(&id, NOW + 400), Some(ToastAction::Undo(vec![r"C:\q\1-a".into()])));
    assert!(t.list().is_empty());
    assert!(t.press(&id, NOW + 500).is_none(), "a second press cannot fire it again");
}

#[test]
fn wakes_only_while_something_is_shown() {
    let mut t = Toasts::default();
    assert_eq!(t.next_wake(NOW), None, "no timer without toasts");
    t.add(NewToast { ttl: Some(4000), ..plain("a") }, NOW);
    assert_eq!(t.next_wake(NOW + 1000), Some(Duration::from_millis(3000)));
    let id = t.list()[0].id.clone();
    t.pause(&id, NOW + 1000);
    assert_eq!(t.next_wake(NOW + 1000), None, "a held toast waits for its release");
    t.add(NewToast { ttl: Some(0), ..plain("stay") }, NOW);
    assert_eq!(t.next_wake(NOW + 1000), None, "nor one that stays");
}

// -------------------------------------------------------------- the app

#[test]
fn the_app_says_how_an_undo_went() {
    use prune_app::app::{App, Message, Startup};
    use prune_app::uninstall::flow::Restored;
    let cases = [
        (Restored { restored: vec!["a".into()], ..Restored::default() }, 1, "Restored from Quarantine.", Tone::Success),
        (
            Restored { restored: vec!["a".into()], gone: vec!["b".into()], ..Restored::default() },
            2,
            "Put back 1 of 2.",
            Tone::Warning,
        ),
        (
            Restored { failed: vec![("a".into(), "EPERM".into())], ..Restored::default() },
            1,
            "Couldn't restore: EPERM",
            Tone::Danger,
        ),
        (
            Restored { gone: vec!["a".into()], ..Restored::default() },
            1,
            "This is no longer in Quarantine",
            Tone::Warning,
        ),
    ];
    for (outcome, total, words, tone) in cases {
        let mut app = App::new(Startup::default());
        let _ = app.update(Message::Undone(outcome, total));
        let shown = &app.toasts().list()[0];
        assert!(shown.message.contains(words), "{:?}", shown.message);
        assert_eq!(shown.tone, tone);
    }
}

#[test]
fn the_app_shows_nothing_and_schedules_nothing_without_toasts() {
    use prune_app::app::{App, Startup};
    let app = App::new(Startup::default());
    assert!(app.toasts().is_empty());
    assert_eq!(app.toasts().next_wake(0), None);
}

/// The paths of locked files ran out of the side of the card (seen on the
/// owner's PC, 4.0.2): whatever their length, nothing is drawn past the words.
#[test]
fn long_paths_stay_inside_the_card() {
    use prune_app::render::{draw_view, register_fonts};
    register_fonts();
    let p = prune_app::theme::palette(true);
    let look = |path: &str| {
        let mut t = Toasts::with_reduced_motion(true);
        t.add(NewToast { tone: Tone::Warning, paths: vec![path.into(); 5], ..plain("Skipped 38 locked files.") }, NOW);
        let view = prune_app::toast::view(&t, NOW, p, prune_app::rail::glass(p, true));
        draw_view(view, p, true, iced::Size::new(1000, 400), 1.0, &[], None)
    };
    let (short, long) = (look("C:"), look(&format!(r"C:\Users\someone\AppData\{}\data_0", r"Cache\".repeat(20))));
    // 24 to the window's edge, 16 of padding and the 24 px close button.
    let words_end = 1000 - (prune_app::toast::RIGHT as usize + 16 + 24);
    let past = (0..400 * 1000)
        .filter(|i| i % 1000 >= words_end && short.rgba[i * 4..i * 4 + 4] != long.rgba[i * 4..i * 4 + 4])
        .count();
    assert_eq!(past, 0, "{past} pixels of a path are drawn past the card's words");
}
