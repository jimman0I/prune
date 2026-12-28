//! The Similar photos screen. Its effects are looked at, never carried out: no
//! folder is read and nothing is moved.
use std::sync::Arc;

use prune_app::app::{App, Message, Startup};
use prune_app::duplicates::state::Moved;
use prune_app::screen::Screen;
use prune_app::similar::{Effect, Msg, Similar};
use prune_core::similar_photos::{Found, Pair, Photo};

fn found() -> Arc<Found> {
    let photo = |name: &str| Photo { path: format!("X:\\p\\{name}.jpg"), bytes: 1 << 20, width: 800, height: 600 };
    Arc::new(Found {
        photos: ["a", "b", "c", "d"].map(photo).into(),
        pairs: vec![Pair { a: 0, b: 1, score: 99 }, Pair { a: 2, b: 3, score: 91 }],
        looked: 4,
        ..Found::default()
    })
}

fn with_pairs() -> Similar {
    let mut s = Similar::default();
    s.update(Msg::Picked(Some("X:\\p".into())));
    s.update(Msg::Find);
    let run = s.run();
    let effects = s.update(Msg::Found(run, Ok(found())));
    // The previews of the pairs on show are asked for, and no others.
    assert!(matches!(&effects[..], [Effect::Thumbs { photos, .. }] if photos.len() == 4), "{effects:?}");
    s
}

#[test]
fn a_folder_is_read_when_asked_and_a_cancelled_reading_is_dropped() {
    let mut s = Similar::default();
    assert!(s.update(Msg::Find).is_empty());
    s.update(Msg::Picked(Some("X:\\p".into())));
    let effects = s.update(Msg::Find);
    assert!(matches!(&effects[..], [Effect::Search { folder, .. }, Effect::Later(_)] if folder == "X:\\p"));
    assert!(s.busy && s.update(Msg::Find).is_empty());
    let old = s.run();
    s.update(Msg::Cancel);
    s.update(Msg::Found(old, Ok(found())));
    assert!(!s.busy && s.found.is_none());
}

#[test]
fn nothing_is_ticked_and_both_of_a_pair_cannot_be() {
    let mut s = with_pairs();
    assert!(s.ticked.is_empty());
    assert!(s.update(Msg::AskMove).is_empty() && !s.asking);
    s.update(Msg::Choose(0));
    s.update(Msg::Choose(2));
    assert_eq!(s.ticked.iter().copied().collect::<Vec<_>>(), [0, 2]);
    s.update(Msg::Choose(1));
    assert_eq!(s.ticked.iter().copied().collect::<Vec<_>>(), [1, 2]);
    s.update(Msg::Choose(1));
    assert_eq!(s.ticked.iter().copied().collect::<Vec<_>>(), [2]);
}

#[test]
fn moving_asks_first_and_takes_the_pair_off_the_list() {
    let mut s = with_pairs();
    s.update(Msg::Choose(0));
    s.update(Msg::AskMove);
    assert!(s.asking);
    s.update(Msg::Keep);
    assert!(!s.asking && s.ticked.contains(&0));
    s.update(Msg::AskMove);
    let effects = s.update(Msg::Move);
    assert!(matches!(&effects[..], [Effect::Move(paths)] if paths == &["X:\\p\\a.jpg".to_owned()]));
    let how = Moved { moved: vec![("X:\\p\\a.jpg".into(), "batch".into())], failed: 0 };
    let effects = s.update(Msg::Moved(Arc::new(how)));
    assert!(matches!(&effects[0], Effect::SayMoved(1, batches) if batches == &["batch".to_owned()]));
    assert!(s.ticked.is_empty());
    assert_eq!(s.found.as_ref().unwrap().pairs, [Pair { a: 2, b: 3, score: 91 }]);
}

#[test]
fn the_screen_reader_hears_both_of_a_pair() {
    let mut settings = prune_core::settings::begin("en-US", false);
    settings.set_rest("moduleSimilarPhotos", true.into());
    let mut a = App::new(Startup { settings, reduced_motion: true, ..Startup::default() });
    let _ = a.update(Message::Navigate(Screen::SimilarPhotos));
    let _ = a.update(Message::SimilarPhotos(Msg::Picked(Some("X:\\p".into()))));
    let _ = a.update(Message::SimilarPhotos(Msg::Find));
    let run = a.similar().run();
    let _ = a.update(Message::SimilarPhotos(Msg::Found(run, Ok(found()))));
    let words: Vec<String> =
        a.access_snapshot().page.iter().filter_map(|(_, n)| n.value().or(n.label()).map(str::to_owned)).collect();
    for name in ["a.jpg", "b.jpg"] {
        assert!(words.iter().any(|w| w.contains(name)), "{words:?}");
    }
}

#[test]
fn one_moved_photo_is_said_as_one() {
    let settings = prune_core::settings::begin("en-US", false);
    let mut a = App::new(Startup { settings, reduced_motion: true, ..Startup::default() });
    let how = Moved { moved: vec![("X:\\p\\a.jpg".into(), "batch".into())], failed: 0 };
    let _ = a.update(Message::SimilarPhotos(Msg::Moved(Arc::new(how))));
    let said: Vec<_> = a.toasts().list().iter().map(|t| t.message.as_str()).collect();
    assert_eq!(said, ["Moved 1 copy to quarantine."]);
}
