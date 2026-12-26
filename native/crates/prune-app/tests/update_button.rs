//! The update button of the side bar (3.x `UpdateButton.render.test.jsx`).
//! Tasks are dropped: nothing is downloaded and no installer is started.
#![cfg(windows)]
use std::path::Path;
use std::sync::Arc;

use prune_app::app::{App, KeyInput, Message, Startup};
use prune_app::rail::Stop;
use prune_app::settings::Msg as Set;
use prune_app::update_button::{Effect, Msg, Phase, UpdateButton};
use prune_core::digest::{self, Hasher};
use prune_core::http::Part;
use prune_core::i18n::Catalog;
use prune_core::interface::Mode;
use prune_core::update_install::{Ready, prepare};
use prune_core::updates::Found;

fn found(latest: [u64; 3], newer: bool) -> Option<Found> {
    Some(Found { latest, newer, notes: Vec::new() })
}

fn offered(by_itself: bool) -> (UpdateButton, Vec<Effect>) {
    let mut b = UpdateButton::default();
    b.installed = true;
    let effects = b.offer(found([4, 1, 0], true), by_itself);
    (b, effects)
}

/// A checked download, made in `dir` from an answer that never left this PC.
fn ready(dir: &Path) -> Arc<Ready> {
    let sha = digest::base64(&digest::of(Hasher::sha512().unwrap(), &mut &b"MZ"[..]).unwrap());
    let yml = format!("version: 4.1.0\npath: Prune-Setup-4.1.0.exe\nsha512: {sha}\n");
    let fetch = |url: &str, _: u64, part: &mut Part| {
        part(if url.ends_with(".yml") { yml.as_bytes() } else { b"MZ" }, None).map(|()| 200)
    };
    Arc::new(prepare("4.1.0", dir, &fetch, &|_| {}).unwrap())
}

#[test]
fn a_press_downloads_then_installs_and_a_second_press_does_nothing() {
    let dir = std::env::temp_dir().join(format!("PruneTest-button-{}", std::process::id()));
    let (mut b, effects) = offered(false);
    assert!(effects.is_empty(), "nothing is downloaded until it is asked for");
    let [Effect::Download(run, version, true)] = &b.update(Msg::Press)[..] else { panic!() };
    let run = *run;
    assert_eq!(version, "4.1.0");
    assert!(b.update(Msg::Press).is_empty(), "one download at a time");
    b.update(Msg::Progress(run, 42));
    assert_eq!(b.phase, Phase::Downloading(42));
    let old = Msg::Downloaded(run - 1, true, Err("an old one".into()));
    assert!(b.update(old).is_empty() && b.phase == Phase::Downloading(42));
    assert_eq!(b.update(Msg::Downloaded(run, true, Ok(ready(&dir)))), [Effect::Install]);
    assert_eq!(b.phase, Phase::Installing);
    assert!(b.update(Msg::Press).is_empty());
    b.stuck("The installer could not be started: gone".into());
    assert!(matches!(b.phase, Phase::Failed(_)));
    drop(b);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn by_itself_it_downloads_and_waits_for_prune_to_close() {
    let dir = std::env::temp_dir().join(format!("PruneTest-button-auto-{}", std::process::id()));
    let (mut b, effects) = offered(true);
    let [Effect::Download(run, _, false)] = effects[..] else { panic!("{effects:?}") };
    assert!(b.offer(found([4, 1, 0], true), true).is_empty(), "it is on its way already");
    assert!(b.update(Msg::Downloaded(run, false, Ok(ready(&dir)))).is_empty());
    assert_eq!(b.phase, Phase::Ready);
    assert!(b.offer(found([4, 1, 0], true), true).is_empty(), "it is here already");
    assert_eq!(b.update(Msg::Press), [Effect::Install], "or now, for who does not want to wait");
    // A newer one than that came out: it is the one offered now.
    let next = b.offer(found([4, 2, 0], true), true);
    assert!(matches!(&next[..], [Effect::Download(_, version, false)] if version == "4.2.0"));
    assert!(b.ready.is_none());
    drop(b);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
fn a_copy_no_installer_made_opens_the_page_and_never_downloads() {
    let mut b = UpdateButton::default();
    assert!(b.offer(found([4, 1, 0], true), true).is_empty());
    assert_eq!(b.update(Msg::Press), [Effect::OpenPage(found([4, 1, 0], true).unwrap())]);
    b.update(Msg::PageOpened(Err("explorer.exe not found".into())));
    assert_eq!(b.phase, Phase::Failed("explorer.exe not found".into()));
}

#[test]
fn it_says_what_it_is_doing_in_every_language() {
    for (code, offer, ready) in [
        ("en", "Update to 4.1.0", "Restart to update to 4.1.0"),
        ("de", "Auf 4.1.0 aktualisieren", "Auf 4.1.0 aktualisieren"),
    ] {
        let c = Catalog::load(code);
        let (mut b, _) = offered(false);
        assert_eq!(b.word(&c), offer);
        b.phase = Phase::Ready;
        assert_eq!(b.word(&c), ready);
        b.phase = Phase::Failed("no network".into());
        assert!(b.said(&c).contains("no network") && b.said(&c).contains("4.1.0"));
    }
    for code in prune_core::i18n::LANGUAGES {
        let c = Catalog::load(code);
        let (mut b, _) = offered(false);
        for phase in [Phase::Idle, Phase::Ready, Phase::Installing, Phase::Downloading(7), Phase::Failed("x".into())] {
            b.phase = phase;
            assert!(b.word(&c).chars().count() <= 30, "{code}: too long for the row");
            for words in [b.word(&c), b.said(&c)] {
                assert!(!words.is_empty() && !words.contains("updateButton"), "{code}: {words}");
            }
        }
    }
}

fn app() -> App {
    App::new(Startup { reduced_motion: true, ..Startup::default() })
}

fn check(app: &mut App, on: bool, latest: [u64; 3], newer: bool) {
    let _ = app.update(Message::Settings(Set::Set("updateCheck", on.into())));
    let _ = app.update(Message::Settings(Set::Checked(Ok(Found { latest, newer, notes: Vec::new() }))));
}

#[test]
fn the_row_is_there_only_while_the_check_is_on_and_found_something() {
    let mut a = app();
    let usual = Stop::order(Mode::Full, false, a.modules());
    assert_eq!(a.stops(), usual);
    check(&mut a, true, [4, 0, 0], false);
    assert_eq!(a.stops(), usual, "this is the latest");
    check(&mut a, true, [4, 1, 0], true);
    assert_eq!(a.stops(), Stop::order(Mode::Full, true, a.modules()));
    let names: Vec<String> = a.access_snapshot().nav.into_iter().map(|(name, _)| name).collect();
    assert_eq!(names[7..], ["Update to Prune 4.1.0", "Report a bug", "Settings"]);
    // A check that fails, or runs, takes nothing back; switching it off does.
    let _ = a.update(Message::Settings(Set::Checked(Err("Couldn't reach GitHub: no network".into()))));
    assert_eq!(a.stops().len(), 10);
    let _ = a.update(Message::Settings(Set::Set("updateCheck", false.into())));
    assert_eq!(a.stops(), usual);
}

#[test]
fn the_keyboard_reaches_it_and_starts_it() {
    let mut a = app();
    a.set_installed(true);
    check(&mut a, true, [4, 1, 0], true);
    for _ in 0..8 {
        let _ = a.update(Message::Key(KeyInput::named("Tab")));
    }
    // Enter opens the screen; Enter again presses its main button.
    let _ = a.update(Message::Key(KeyInput::named("Enter")));
    assert!(a.update_is_open());
    assert_eq!(a.offered_update().unwrap().phase, Phase::Idle);
    let _ = a.update(Message::Key(KeyInput::named("Enter")));
    assert_eq!(a.offered_update().unwrap().phase, Phase::Downloading(0));
    let _ = a.update(Message::Key(KeyInput::named("Escape")));
    assert!(!a.update_is_open());
    // The row goes away under the focus: the next Tab starts again at the top.
    let _ = a.update(Message::Settings(Set::Set("updateCheck", false.into())));
    let _ = a.update(Message::Key(KeyInput::named("Tab")));
    let _ = a.view();
}
