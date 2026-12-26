//! The Game analyzer screen. Its effects are looked at, never carried out: no
//! trace is started and nothing is written to the registry.
use std::sync::Arc;

use prune_app::analyzer::{Analyzer, Effect, Msg};
use prune_app::app::{App, Message, Startup};
use prune_app::screen::Screen;
use prune_core::game_analyzer::record::{Capture, Seen};
use prune_core::game_analyzer::tweaks::{Journal, Tweak};
use prune_core::game_analyzer::{Load, Verdict};

fn capture(frame_ms: f32) -> Arc<Capture> {
    let seen = |name: &str, frames: usize, ms: f32| Seen {
        name: name.into(),
        exe: Some(format!("X:\\g\\{name}")),
        frame_ms: vec![ms; frames],
    };
    Arc::new(Capture {
        seen: vec![seen("game.exe", 600, frame_ms), seen("browser.exe", 90, 33.0)],
        load: Load { gpu: Some(99.0), core: Some(50.0), memory_free: Some(40.0) },
        refresh: Some(144),
    })
}

/// One whole recording, with `on` answered as the tweaks then on.
fn record(a: &mut Analyzer, frame_ms: f32, on: &[Tweak]) {
    a.update(Msg::Record);
    let run = a.run();
    let effects = a.update(Msg::Recorded(run, Ok(capture(frame_ms))));
    assert!(matches!(&effects[..], [Effect::Look { exe: Some(exe) }] if exe == "X:\\g\\game.exe"), "{effects:?}");
    let effects = a.update(Msg::Looked { on: on.to_vec(), cards: 1 });
    assert!(matches!(&effects[..], [Effect::Save]), "{effects:?}");
}

#[test]
fn a_recording_counts_down_and_a_cancelled_one_is_dropped() {
    let mut a = Analyzer::default();
    let effects = a.update(Msg::Record);
    assert!(matches!(&effects[..], [Effect::Record { .. }, Effect::Later(_)]), "{effects:?}");
    assert!(a.busy && a.update(Msg::Record).is_empty());
    let run = a.run();
    a.update(Msg::Tick(run));
    assert_eq!(a.passed, 1);
    a.update(Msg::Cancel);
    assert!(a.update(Msg::Tick(run)).is_empty());
    assert!(a.update(Msg::Recorded(run, Ok(capture(10.0)))).is_empty());
    assert!(!a.busy && a.capture.is_none());
}

#[test]
fn a_tweak_is_measured_by_the_run_before_it_and_the_run_after() {
    let mut a = Analyzer::default();
    record(&mut a, 20.0, &[]);
    let tweak = Tweak::BackgroundRecording;
    assert_eq!(a.measured("game.exe", tweak), None);
    let effects = a.update(Msg::Apply(tweak));
    assert!(matches!(&effects[..], [Effect::Apply { exe, .. }] if exe == "X:\\g\\game.exe"), "{effects:?}");
    a.update(Msg::Changed(Ok(Journal::default())));
    record(&mut a, 16.0, &[tweak]);
    let (before, after) = a.measured("game.exe", tweak).unwrap();
    assert_eq!((before.average_fps.round(), after.average_fps.round()), (50.0, 63.0));
    assert_eq!(prune_core::game_analyzer::compare(&before, &after), Verdict::Better(25));
}

#[test]
fn another_program_can_be_chosen_and_is_noted_once() {
    let mut a = Analyzer::default();
    record(&mut a, 10.0, &[]);
    let effects = a.update(Msg::Choose(1));
    assert!(matches!(&effects[..], [Effect::Look { .. }]), "{effects:?}");
    a.update(Msg::Looked { on: Vec::new(), cards: 1 });
    a.update(Msg::Choose(0));
    a.update(Msg::Looked { on: Vec::new(), cards: 1 });
    assert_eq!(a.runs.len(), 2);
}

fn said(a: &App) -> Vec<String> {
    let snap = a.access_snapshot();
    snap.page.iter().filter_map(|(_, n)| n.value().or(n.label()).map(str::to_owned)).collect()
}

fn app(elevated: bool) -> App {
    let mut settings = prune_core::settings::begin("en-US", false);
    settings.set_rest("moduleGameAnalyzer", true.into());
    let mut a = App::new(Startup { settings, elevated, reduced_motion: true, ..Startup::default() });
    let _ = a.update(Message::Navigate(Screen::GameAnalyzer));
    a
}

#[test]
fn without_administrator_rights_it_says_so_and_offers_to_restart() {
    let words = said(&app(false)).join("\n");
    assert!(words.contains("Restart Prune as administrator"), "{words}");
    let words = said(&app(true)).join("\n");
    assert!(!words.contains("Restart Prune as administrator"), "{words}");
}

#[test]
fn the_screen_says_what_was_measured_and_what_limits_it() {
    let mut a = app(true);
    let _ = a.update(Message::GameAnalyzer(Msg::Record));
    let run = a.analyzer().run();
    let _ = a.update(Message::GameAnalyzer(Msg::Recorded(run, Ok(capture(20.0)))));
    let _ = a.update(Message::GameAnalyzer(Msg::Looked { on: Vec::new(), cards: 1 }));
    let words = said(&a).join("\n");
    for needle in ["game.exe", "50 fps", "graphics card is the limit", "Game Mode"] {
        assert!(words.contains(needle), "{needle}: {words}");
    }
    // One graphics card: nothing to choose between.
    assert!(!words.contains("Use the fast graphics card"), "{words}");
}
