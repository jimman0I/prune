//! The Duplicates screen as the app runs it (3.x `Duplicates.test.jsx` and
//! friends): what opens, what each press does, what is said and offered back.
//! Every task the app hands back is dropped, so no folder is read and nothing moved.
use std::sync::Arc;

use accesskit::{Node, NodeId, Role};
use iced::Size;
use prune_app::access::{Command, tree};
use prune_app::app::{App, KeyInput, Message};
use prune_app::duplicates::fixture::{FOLDER, SHOTS, Shot, found};
use prune_app::duplicates::page::in_sight;
use prune_app::duplicates::state::Moved;
use prune_app::duplicates::{Duplicates, Effect, Msg, confirm};
use prune_app::modal::{Modal, ModalMsg};
use prune_app::render::{Options, draw_view, duplicates_app, narrow_client_px};
use prune_app::toast::{ToastAction, Tone};
use prune_core::disk::duplicates::{Copy, Found, Group, Keep};

mod support;
#[path = "support/tree.rs"]
mod trees;
use support::pressable_every;
use trees::assert_valid;

const CRETE: &str = r"C:\Users\you\Pictures\Holidays\Crete\panorama.tif";
const CRETE_COPY: &str = r"C:\Users\you\Pictures\Desktop copy\panorama.tif";

fn at(shot: Shot) -> App {
    duplicates_app(shot, &Options::default())
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Duplicates(msg));
}

fn searched(answer: Result<Found, String>) -> Duplicates {
    let mut d = Duplicates::default();
    d.update(Msg::FindIn(FOLDER.into()), 0);
    let n = d.run.as_ref().unwrap().number;
    assert!(d.update(Msg::Found(n, answer.map(Arc::new)), 0).is_empty());
    d
}

fn moved(paths: &[&str], failed: usize) -> Msg {
    let moved = paths.iter().enumerate().map(|(i, p)| ((*p).to_owned(), format!("batch-{i}"))).collect();
    Msg::Moved(Arc::new(Moved { moved, failed }))
}

// ------------------------------------------------------------------- searching

#[test]
fn a_search_needs_a_folder_and_remembers_it() {
    let mut d = Duplicates::default();
    assert!(d.update(Msg::Find, 0).is_empty(), "nothing is written");
    d.update(Msg::Folder("   ".into()), 0);
    assert!(d.update(Msg::Find, 0).is_empty(), "only spaces");
    d.update(Msg::Folder(r"  D:\Photos ".into()), 0);
    let effects = d.update(Msg::Find, 5_000);
    assert!(matches!(&effects[0], Effect::Remember(f) if f == r"D:\Photos"));
    assert!(matches!(&effects[1], Effect::Search { folder, .. } if folder == r"D:\Photos"));
    assert_eq!(d.folder, r"D:\Photos");
    assert!(d.update(Msg::Find, 6_000).is_empty(), "one search at a time");
    let n = d.run.as_ref().unwrap().number;
    assert!(matches!(d.update(Msg::Second(n), 12_000)[..], [Effect::SecondLater(_)]));
    assert_eq!(d.elapsed_ms(), 7_000);
}

#[test]
fn stop_ends_the_search_and_its_late_answer_changes_nothing() {
    let mut d = Duplicates::default();
    d.update(Msg::FindIn(FOLDER.into()), 0);
    let run = d.run.clone().unwrap();
    d.update(Msg::Stop, 0);
    assert!(run.cancel.is_cancelled() && d.stopped && !d.searching());
    d.update(Msg::Found(run.number, Ok(Arc::new(found(true)))), 0);
    assert!(d.groups().is_empty());
    assert!(d.update(Msg::Second(run.number), 0).is_empty(), "the clock stops too");
}

#[test]
fn a_folder_that_was_not_picked_is_left_as_it_was() {
    let mut d = Duplicates::default();
    d.update(Msg::Folder("D:".into()), 0);
    assert!(matches!(d.update(Msg::Browse, 0)[..], [Effect::Pick]));
    assert!(d.update(Msg::Browse, 0).is_empty(), "one dialog at a time");
    d.update(Msg::Picked(Ok(None)), 0);
    assert_eq!((d.folder.as_str(), d.picking), ("D:", false));
    d.update(Msg::Browse, 0);
    d.update(Msg::Picked(Err("no".into())), 0);
    assert_eq!(d.pick_error.as_deref(), Some("no"));
    d.update(Msg::Browse, 0);
    assert_eq!(d.pick_error, None);
    d.update(Msg::Picked(Ok(Some(r"E:\Music".into()))), 0);
    assert_eq!(d.folder, r"E:\Music");
}

#[test]
fn the_last_folders_are_offered_and_one_press_searches() {
    let mut app = at(Shot::Recent);
    assert_eq!(app.recent_folders()[0], FOLDER);
    let downloads = named(&app, Role::Button, r"C:\Users\you\Downloads");
    let _ = app.update(Message::Access(Command::Press(downloads)));
    assert_eq!(app.duplicates().searched.as_deref(), Some(r"C:\Users\you\Downloads"));
    assert_eq!(app.recent_folders()[0], r"C:\Users\you\Downloads", "the latest comes first");
    assert_eq!(app.recent_folders().len(), 3);
}

// --------------------------------------------------------------------- ticking

#[test]
fn every_set_keeps_one_or_nothing_can_be_moved() {
    let mut d = searched(Ok(found(false)));
    assert!(!d.can_move(), "nothing is ticked");
    d.update(Msg::KeepOne(Keep::Oldest), 0);
    let copies: usize = d.groups().iter().map(|g| g.files.len()).sum();
    assert_eq!(d.selected.len(), copies - d.groups().len());
    assert_eq!(d.selected_bytes(), d.found.as_ref().unwrap().wasted());
    assert!(d.can_move() && !d.selected.contains(CRETE));
    d.update(Msg::Toggle(CRETE.into()), 0);
    assert_eq!(d.emptied_count(), 1);
    assert!(!d.can_move());
    assert!(d.update(Msg::Ask, 0).is_empty() && d.update(Msg::MoveThem, 0).is_empty(), "not even when asked to");
    d.update(Msg::KeepOne(Keep::Newest), 0);
    assert!(d.selected.contains(CRETE) && !d.selected.contains(CRETE_COPY) && d.can_move());
    d.update(Msg::Clear, 0);
    assert!(d.selected.is_empty());
}

#[test]
fn the_question_comes_before_the_move_and_nothing_is_ticked_meanwhile() {
    let mut app = at(Shot::Ticked);
    send(&mut app, Msg::Ask);
    let Some(Modal::Duplicates(question)) = app.modal() else { panic!("no question") };
    assert_eq!(question.count, 8);
    let _ = app.update(Message::Modal(ModalMsg::Duplicates(confirm::Msg::Close)));
    assert!(app.modal().is_none() && !app.duplicates().moving);
    send(&mut app, Msg::Ask);
    let _ = app.update(Message::Modal(ModalMsg::Duplicates(confirm::Msg::Confirm)));
    assert!(app.modal().is_none() && app.duplicates().moving);
    let before = app.duplicates().selected.clone();
    send(&mut app, Msg::Toggle(CRETE.into()));
    send(&mut app, Msg::Clear);
    send(&mut app, Msg::FindIn("D:".into()));
    assert_eq!(app.duplicates().selected, before);
    assert!(!app.duplicates().searching());
}

// ---------------------------------------------------------------------- moving

#[test]
fn what_was_moved_leaves_the_list_and_an_undo_brings_it_back() {
    let mut app = at(Shot::Ticked);
    let whole = app.duplicates().found.clone().unwrap();
    send(&mut app, Msg::MoveThem);
    send(&mut app, moved(&[CRETE_COPY], 2));
    let d = app.duplicates();
    assert!(!d.moving && d.selected.is_empty());
    assert_eq!(d.groups().len(), 4, "a file by itself is no duplicate");
    assert_eq!(d.found.as_ref().unwrap().wasted(), whole.wasted() - 48_234_496);
    let toasts = app.toasts().list();
    assert!(toasts.iter().any(|t| t.message == "Moved 1 copy to quarantine."), "{toasts:?}");
    let undo = toasts.iter().find_map(|t| t.action.as_ref()).expect("an Undo");
    assert!(matches!(&undo.1, ToastAction::Undo(b) if b == &["batch-0"]));
    assert!(toasts.iter().any(|t| t.tone == Tone::Danger && t.message.starts_with('2')));
    send(&mut app, Msg::Restored(vec!["batch-0".into()]));
    assert_eq!(app.duplicates().found.as_ref(), Some(&whole));
}

#[test]
fn a_set_that_lost_one_of_three_has_two_left() {
    let mut d = searched(Ok(found(false)));
    let film = d.groups()[0].files[1].path.clone();
    d.update(moved(&[&film], 0), 0);
    assert_eq!(d.groups().iter().map(|g| g.files.len()).max(), Some(4));
    let wedding = d.groups().iter().find(|g| g.digest == "wedding").unwrap();
    assert_eq!(wedding.files.len(), 2);
    // A new search starts from nothing.
    d.update(Msg::FindIn("D:".into()), 0);
    let n = d.run.as_ref().unwrap().number;
    d.update(Msg::Found(n, Ok(Arc::new(found(false)))), 0);
    assert_eq!(d.groups()[0].files.len(), 3);
}

// -------------------------------------------------------------- keys and a reader

#[test]
fn ctrl_f_goes_to_the_folder_and_its_letters_are_no_shortcuts() {
    let mut app = at(Shot::Fresh);
    let _ = app.update(Message::Key(KeyInput { ctrl: true, ..KeyInput::named("f") }));
    send(&mut app, Msg::Folder("D".into()));
    let _ = app.update(Message::Key(KeyInput::named("Escape")));
    assert_eq!(app.duplicates().folder, "D", "Escape lets go of the box and clears nothing");
}

fn nodes(app: &App) -> Vec<(NodeId, Node)> {
    let update = tree(&app.access_snapshot());
    assert_valid(&update);
    update.nodes
}

fn named(app: &App, role: Role, name: &str) -> NodeId {
    let all = nodes(app);
    let found = all.iter().find(|(_, n)| n.role() == role && n.label().is_some_and(|l| l.contains(name)));
    found.unwrap_or_else(|| panic!("no {role:?} {name}: {:?}", all.iter().map(|n| n.1.label()).collect::<Vec<_>>())).0
}

#[test]
fn every_state_is_a_sound_tree_in_every_kind_of_script() {
    for lang in ["en", "ar", "ja"] {
        for shot in SHOTS {
            let app = duplicates_app(shot, &Options { lang: lang.into(), ..Options::default() });
            assert!(nodes(&app).len() > 5, "{lang} {}", shot.name());
        }
    }
}

#[test]
fn a_screen_reader_writes_a_folder_ticks_and_asks() {
    let mut app = at(Shot::Found);
    let copy = named(&app, Role::CheckBox, CRETE_COPY);
    let _ = app.update(Message::Access(Command::Press(copy)));
    assert!(app.duplicates().selected.contains(CRETE_COPY));
    let go = named(&app, Role::Button, "Move selected");
    let _ = app.update(Message::Access(Command::Press(go)));
    assert!(matches!(app.modal(), Some(Modal::Duplicates(_))));
    let cancel = named(&app, Role::Button, "Cancel");
    let _ = app.update(Message::Access(Command::Press(cancel)));
    let field = nodes(&app).into_iter().find(|(_, n)| n.role() == Role::SearchInput).expect("the folder").0;
    let _ = app.update(Message::Access(Command::Write(field, r"D:\Music".into())));
    assert_eq!(app.duplicates().folder, r"D:\Music");
}

// ------------------------------------------------------------------ the picture

const LANGS: [&str; 5] = ["en", "el", "ar", "ja", "de"];

#[test]
fn nothing_is_drawn_past_the_page_and_no_message_shows_its_own_code() {
    let size = narrow_client_px(1.0);
    for lang in LANGS {
        for shot in [Shot::Recent, Shot::Searching, Shot::Found, Shot::Emptied] {
            let app = duplicates_app(shot, &Options { lang: lang.into(), ..Options::default() });
            for (_, n) in nodes(&app) {
                assert!(!n.label().is_some_and(|l| l.contains('{')), "{lang}: {:?}", n.label());
            }
            let img = draw_view(app.view(), app.palette(), true, size, 1.0, &[], None);
            let pixel = |x: u32, y: u32| {
                let i = ((y * size.width + x) * 4) as usize;
                img.rgba[i..i + 3].iter().map(|c| i32::from(*c)).sum::<i32>()
            };
            for y in 60..size.height {
                for x in size.width - 44..size.width - 14 {
                    let jump = (pixel(x, y) - pixel(x + 1, y)).abs();
                    assert!(jump < 60, "{lang} {}: something at {x},{y}", shot.name());
                }
            }
        }
    }
}

fn count(node: &iced::advanced::layout::Node) -> usize {
    1 + node.children().iter().map(count).sum::<usize>()
}

/// Thousands of sets, and one of thousands: only what is near the window is built.
#[test]
fn a_huge_list_builds_only_what_is_in_sight() {
    let copies = |g: usize, n: usize| {
        let copy = |i| Copy { path: format!(r"D:\{g}\{i}.jpg"), size: 1000 + g as u64, modified: Some(1) };
        Group { digest: format!("{g:06}"), size: 1000 + g as u64, files: (0..n).map(copy).collect() }
    };
    let mut groups = vec![copies(90_000, 20_000)];
    groups.extend((0..20_000).rev().map(|g| copies(g, 2)));
    let mut app = at(Shot::Fresh);
    send(&mut app, Msg::FindIn("D:".into()));
    let number = app.duplicates().run.as_ref().unwrap().number;
    send(&mut app, Msg::Found(number, Ok(Arc::new(Found { groups, scanned: 60_000, truncated: false }))));
    for y in [0.0, 500_000.0, 960_000.0, 2_000_000.0, 9.0e9] {
        send(&mut app, Msg::Scrolled(y));
        let (_, node) = support::laid_out(&mut app.view(), Size::new(1264.0, 852.0));
        assert!(count(&node) < 6_000, "{} widgets at {y}", count(&node));
    }
}

#[test]
fn rows_in_sight_are_never_past_the_ends() {
    assert_eq!(in_sight(10, 0.0, -500.0, 48.0 * 3.0), (0, 3));
    assert_eq!(in_sight(10, 0.0, 48.0 * 4.5, 1e9), (4, 10));
    assert_eq!(in_sight(10, 0.0, 1e9, 2e9), (10, 10));
    assert_eq!(in_sight(10, 5000.0, 0.0, 100.0), (0, 0));
}

/// Each button on the page answers a press somewhere.
#[test]
fn the_buttons_answer_a_press() {
    let app = at(Shot::Ticked);
    let pressed = pressable_every(app.view(), Size::new(1264.0, 852.0), 12);
    for what in ["Browse", "Find", "KeepOne(Oldest)", "KeepOne(Newest)", "Clear", "Ask", "Toggle("] {
        assert!(pressed.contains(&format!("Duplicates({what}")), "{what}: {pressed}");
    }
    assert!(pressed.contains("Wedding"), "a row ticks its box");
}

/// Real files in a temp folder, found, moved to a Quarantine beside them and
/// put back: the list follows each step.
#[test]
fn real_copies_are_found_moved_and_put_back() {
    use prune_app::duplicates::effects::move_files;
    use prune_core::clean::{cancel::Cancel, path_guard::PathGuard};
    use prune_core::disk::{duplicates::find_duplicates, exclude::Exclusions};
    use prune_core::removal::quarantine::Store;

    let root = std::env::temp_dir().join(format!("prune-dup-app-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let here = root.join("files");
    std::fs::create_dir_all(here.join("sub")).unwrap();
    for (name, bytes) in [("a.bin", [1u8; 5000]), (r"sub\a copy.bin", [1; 5000]), ("other.bin", [2; 5000])] {
        std::fs::write(here.join(name), bytes).unwrap();
    }
    let store = Store { root: root.join("quarantine"), stats: root.join("stats.json") };
    let (guard, folder) = (PathGuard::for_tests(), here.display().to_string());
    let look =
        || find_duplicates(&folder, &guard, &Exclusions::default(), 1000, &Cancel::never(), &mut |_| {}).unwrap();
    let mut d = searched(Ok(look()));
    d.update(Msg::KeepOne(Keep::Oldest), 0);
    let effects = d.update(Msg::MoveThem, 0);
    let [Effect::Move(paths)] = &effects[..] else { panic!("{effects:?}") };
    let mut paths = paths.clone();
    assert_eq!(paths.len(), 1);
    paths.push(here.join("gone.bin").display().to_string());
    let how = move_files(&store, &guard, paths.clone());
    assert_eq!((how.moved.len(), how.failed), (1, 1));
    assert!(!std::path::Path::new(&paths[0]).exists() && look().groups.is_empty());
    let batch = how.moved[0].1.clone();
    d.update(Msg::Moved(Arc::new(how)), 0);
    assert!(d.groups().is_empty());
    store.restore(std::path::Path::new(&batch)).unwrap();
    d.update(Msg::Restored(vec![batch]), 0);
    assert_eq!(d.groups(), look().groups);
    std::fs::remove_dir_all(&root).unwrap();
}
