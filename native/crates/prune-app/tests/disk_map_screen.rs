//! The Disk Map as the app runs it (3.x `DiskMap.test.jsx` and friends): what
//! opens, what each press and key does, what is said and offered back. Every
//! task the app hands back is dropped, so no drive is read and nothing moved.
use std::sync::Arc;

use accesskit::{Node, NodeId, Role};
use iced::{Point, Size, keyboard};
use prune_app::access::{Command, tree};
use prune_app::app::{App, KeyInput, Message};
use prune_app::applications::RowMove;
use prune_app::disk_map::dialogs::{self, Dialog, Saved};
use prune_app::disk_map::effects::what_grew;
use prune_app::disk_map::fixture::{SHOTS, Shot, drive_tree, drives};
use prune_app::disk_map::menu::Action;
use prune_app::disk_map::state::{DiskMap, Effect, Env, FastAnswer, Step, View};
use prune_app::disk_map::{Msg, map, page};
use prune_app::into_view;
use prune_app::modal::Modal;
use prune_app::render::{Options, disk_map_app, draw_view, narrow_client_px};
use prune_app::toast::Tone;
use prune_core::disk::compare::Comparison;
use prune_core::disk::ntfs::volume::Stats;
use prune_core::disk::paths::MoveError;
use prune_core::disk::saved::{Meta, Source};
use prune_core::disk::view::Column;
use prune_core::disk::{Node as DiskNode, Tree};
use prune_core::i18n::Catalog;
use prune_core::settings::{Settings, SizeUnits};
use serde_json::{Value, json};

mod support;
#[path = "support/tree.rs"]
mod trees;
use support::pressable_every;
use trees::assert_valid;

/// The screen by itself, with settings and a clock of its own.
struct Alone {
    map: DiskMap,
    settings: Settings,
    now_ms: u64,
}

impl Alone {
    fn new(settings: Value) -> Alone {
        let mut own = Settings::default();
        for (key, value) in settings.as_object().unwrap() {
            own.set_rest(key, value.clone());
        }
        Alone { map: DiskMap::default(), settings: own, now_ms: 1_000 }
    }

    /// Opened, the drives read, and no scan remembered.
    fn opened() -> Alone {
        let mut s = Alone::new(json!({}));
        s.map.opened();
        s.send(Msg::Drives(Arc::new(drives())));
        s.send(Msg::Last('C', None));
        s
    }

    fn scanned() -> Alone {
        let mut s = Alone::opened();
        s.send(Msg::Fast);
        let n = s.map.scanning.as_ref().unwrap().number;
        s.send(Msg::FastDone(n, Arc::new(FastAnswer::Drives(vec![fast('C')]))));
        s
    }

    fn send(&mut self, msg: Msg) -> Vec<Effect> {
        let env = Env {
            settings: &self.settings,
            catalog: Catalog::load("en"),
            units: SizeUnits::default(),
            now_ms: self.now_ms,
        };
        self.map.update(msg, &env)
    }

    fn names(&self) -> Vec<&str> {
        self.map.table().into_iter().map(|r| r.name.as_str()).collect()
    }

    fn size_of(&self, name: &str) -> u64 {
        self.map.rows.iter().find(|r| r.name == name).unwrap().size
    }

    fn total(&self) -> u64 {
        self.map.shown().unwrap().node.size
    }
}

fn fast(letter: char) -> prune_app::disk_map::state::DriveScan {
    (letter, Ok((Arc::new(drive_tree(false)), Stats { complete: true, ..Stats::default() })))
}

fn kinds(effects: &[Effect]) -> Vec<String> {
    let name = |e: &Effect| format!("{e:?}").split([' ', '(', '{']).next().unwrap().to_owned();
    effects.iter().map(name).collect()
}

fn walk_number(s: &Alone) -> u64 {
    s.map.walk.as_ref().expect("a walk is running").number
}

fn walked(tree: Tree) -> Step {
    Step { files: 9, bytes: 900, picture: Some(Arc::new(tree)) }
}

// ------------------------------------------------------------- opening a drive

#[test]
fn a_drive_never_scans_by_itself() {
    let mut s = Alone::new(json!({}));
    assert_eq!(kinds(&s.map.opened()), ["LoadMemory", "LoadDrives"]);
    assert!(s.map.looking(), "the drives are not known yet");
    let effects = s.send(Msg::Drives(Arc::new(drives())));
    assert_eq!((s.map.path.as_str(), kinds(&effects)), (r"C:\", vec!["LoadLast".to_owned()]));
    assert!(s.map.looking() && !s.map.choosing());
    let effects = s.send(Msg::Last('C', None));
    assert!(effects.is_empty() && s.map.choosing(), "it asks how to scan: {effects:?}");
    // Opened again: the drives are read again, the page stays where it was.
    assert_eq!(kinds(&s.map.opened()), ["LoadDrives"]);
}

#[test]
fn a_remembered_scan_opens_and_nothing_can_be_moved_from_it() {
    let mut s = Alone::opened();
    let meta = Meta { root: r"C:\".into(), source: Source::Fast, saved_at: 5, ..Meta::default() };
    let effects = s.send(Msg::Last('C', Some(Arc::new((meta, drive_tree(false))))));
    assert!(kinds(&effects).contains(&"LoadGrowth".to_owned()));
    assert!(s.map.is_last_scan() && !s.map.choosing());
    assert_eq!(s.names()[0], "Games");
    s.send(Msg::Menu(r"C:\Games".into()));
    let menu = s.map.menu.as_ref().unwrap();
    assert!(!menu.items.contains(&Action::Quarantine), "an old scan");
    // Leaving for a folder it lists walks nothing.
    s.send(Msg::CloseMenu);
    assert!(!kinds(&s.send(Msg::Go(r"C:\Users".into()))).contains(&"StartWalk".to_owned()));
    // The nearest folder it has, for one it does not list.
    s.send(Msg::Go(r"C:\Users\Nobody\deep".into()));
    assert_eq!(s.map.path, r"C:\Users");
}

#[test]
fn with_scans_not_remembered_the_chooser_comes_at_once() {
    let mut s = Alone::new(json!({"rememberDiskMapScans": false}));
    s.map.opened();
    let effects = s.send(Msg::Drives(Arc::new(drives())));
    assert!(effects.is_empty() && s.map.choosing(), "{effects:?}");
    s.send(Msg::Fast);
    let n = s.map.scanning.as_ref().unwrap().number;
    let effects = s.send(Msg::FastDone(n, Arc::new(FastAnswer::Drives(vec![fast('C')]))));
    assert!(!kinds(&effects).contains(&"SaveAuto".to_owned()), "and none is kept");
}

// --------------------------------------------------------------- the fast scan

#[test]
fn a_fast_scan_reads_the_ticked_drives_with_one_question() {
    let mut s = Alone::opened();
    s.send(Msg::Also('D'));
    let effects = s.send(Msg::Fast);
    assert_eq!(kinds(&effects), ["Remember", "StartFast", "SecondLater"]);
    assert!(matches!(&effects[1], Effect::StartFast { letters, .. } if letters == &['C', 'D']));
    assert!(s.send(Msg::Fast).is_empty(), "one at a time");
    let n = s.map.scanning.as_ref().unwrap().number;
    assert_eq!(kinds(&s.send(Msg::Second(n))), ["SecondLater"]);
    s.now_ms = 6_000;
    // D could not be read: C is shown, and the page says why.
    let answer = FastAnswer::Drives(vec![fast('C'), ('D', Err("no such volume".into()))]);
    let effects = s.send(Msg::FastDone(n, Arc::new(answer)));
    assert!(kinds(&effects).contains(&"SaveAuto".to_owned()));
    assert!(s.map.note.as_ref().unwrap().contains("no such volume"));
    assert_eq!((s.map.memory.fast_scan_ms, s.map.also.len()), (Some(5_000), 0));
    assert_eq!(s.names()[..2], ["Games", "Users"]);
    assert!(s.send(Msg::Second(n)).is_empty(), "the clock stops with it");
}

#[test]
fn a_declined_question_leaves_the_page_as_it_was() {
    let mut s = Alone::opened();
    s.send(Msg::Fast);
    let n = s.map.scanning.as_ref().unwrap().number;
    let late = s.send(Msg::FastDone(n + 7, Arc::new(FastAnswer::Declined)));
    assert!(late.is_empty() && s.map.scanning.is_some(), "an answer to something else");
    s.send(Msg::FastDone(n, Arc::new(FastAnswer::Declined)));
    assert!(s.map.choosing() && s.map.note.is_some());
}

#[test]
fn a_scan_that_missed_part_of_the_index_is_not_kept_as_the_last_one() {
    let mut s = Alone::opened();
    s.send(Msg::Fast);
    let n = s.map.scanning.as_ref().unwrap().number;
    let partial = ('C', Ok((Arc::new(drive_tree(false)), Stats { complete: false, ..Stats::default() })));
    let effects = s.send(Msg::FastDone(n, Arc::new(FastAnswer::Drives(vec![partial]))));
    assert!(!kinds(&effects).contains(&"SaveAuto".to_owned()));
}

/// A comparison of the drive's last two scans, the newer one of `at`.
fn grown(at: u64) -> Msg {
    let of = |saved_at| Meta { root: r"C:\".into(), saved_at, ..Meta::default() };
    Msg::Grown('C', Some(Arc::new(what_grew(of(at - 1), of(at), &Comparison::default()))))
}

/// Opened on the scan Prune kept, with what grew before it.
fn remembered() -> Alone {
    let mut s = Alone::new(json!({}));
    s.map.opened();
    s.send(Msg::Drives(Arc::new(drives())));
    let meta = Meta { root: r"C:\".into(), saved_at: 5, ..Meta::default() };
    s.send(Msg::Last('C', Some(Arc::new((meta, drive_tree(false))))));
    s.send(grown(5));
    assert!(s.map.grown().is_some());
    s
}

fn scan(s: &mut Alone) -> Vec<Effect> {
    s.send(Msg::Fast);
    let n = s.map.scanning.as_ref().unwrap().number;
    s.send(Msg::FastDone(n, Arc::new(FastAnswer::Drives(vec![fast('C')]))))
}

#[test]
fn what_grew_stays_on_the_page_while_a_finished_scan_is_saved_and_compared() {
    let mut s = remembered();
    // Twice: the second scan of a sitting is no different.
    for at in [10, 20] {
        assert!(kinds(&scan(&mut s)).contains(&"SaveAuto".to_owned()));
        assert!(s.map.comparing() && s.map.grown().is_none(), "the figures are of the scan before");
        // The answer about the scan before, late.
        s.send(grown(at - 1));
        assert!(s.map.comparing(), "the new scan is not saved yet");
        assert_eq!(kinds(&s.send(Msg::AutoSaved('C', true))), ["LoadGrowth"]);
        assert!(s.map.comparing());
        s.send(grown(at));
        assert!(!s.map.comparing());
        assert_eq!(s.map.grown().unwrap().newer.saved_at, at);
    }
}

#[test]
fn a_scan_that_could_not_be_saved_is_not_compared_for_ever() {
    let mut s = remembered();
    scan(&mut s);
    assert!(s.send(Msg::AutoSaved('C', false)).is_empty());
    assert!(!s.map.comparing() && s.map.grown().is_none());
}

#[test]
fn the_first_scan_of_a_drive_has_nothing_to_be_compared_with() {
    let s = Alone::scanned();
    assert!(!s.map.comparing() && s.map.grown().is_none());
}

// --------------------------------------------------------------- walking folders

#[test]
fn folders_under_a_finished_walk_open_from_it() {
    let mut s = Alone::opened();
    let effects = s.send(Msg::Crawl);
    assert!(kinds(&effects).contains(&"StartWalk".to_owned()));
    let n = walk_number(&s);
    let effects = s.send(Msg::Walked(n, Ok(walked(drive_tree(false)))));
    assert!(kinds(&effects).contains(&"SaveAuto".to_owned()));
    assert!(s.map.finished_walk().is_some());
    let effects = s.send(Msg::Go(r"C:\Users\Alex".into()));
    assert!(!kinds(&effects).contains(&"StartWalk".to_owned()) && s.map.finished_walk().is_none());
    assert_eq!(s.names()[0], "Videos");
}

#[test]
fn a_walk_cut_short_is_walked_again_further_down() {
    let mut s = Alone::opened();
    s.send(Msg::Crawl);
    let n = walk_number(&s);
    s.send(Msg::StopWalk);
    assert!(s.map.walk.as_ref().unwrap().stopping);
    let effects = s.send(Msg::Walked(n, Ok(walked(drive_tree(true)))));
    assert!(!kinds(&effects).contains(&"SaveAuto".to_owned()), "half a drive is no last scan");
    assert!(s.map.finished_walk().unwrap().stopped);
    // What was never reached is a row of its own.
    assert!(s.map.rows.iter().any(|r| !r.is_entry()));
    let effects = s.send(Msg::Go(r"C:\Users".into()));
    assert!(kinds(&effects).contains(&"StartWalk".to_owned()));
}

#[test]
fn leaving_a_walked_folder_stops_the_walk_and_its_answer_is_late() {
    let mut s = Alone::opened();
    let effects = s.send(Msg::Crawl);
    let cancel = effects.iter().find_map(|e| match e {
        Effect::StartWalk { cancel, .. } => Some(cancel.clone()),
        _ => None,
    });
    let first = walk_number(&s);
    s.send(Msg::Go(r"C:\Games".into()));
    assert!(cancel.unwrap().is_cancelled());
    assert_ne!(walk_number(&s), first, "the folder is walked instead");
    s.send(Msg::Walked(first, Ok(walked(drive_tree(false)))));
    assert!(s.map.walk.is_some() && s.map.finished_walk().is_none());
}

#[test]
fn a_walk_says_how_long_is_left_once_it_can_tell() {
    let mut s = Alone::opened();
    s.send(Msg::Crawl);
    let n = walk_number(&s);
    let used = s.map.used().unwrap();
    s.now_ms += 1_000;
    let step = Step { files: 1, bytes: used / 2, picture: None };
    s.send(Msg::Walking(n, step.clone()));
    assert_eq!(s.map.walk.as_ref().unwrap().left_ms, None, "too soon");
    s.now_ms += 9_000;
    s.send(Msg::Walking(n, step));
    assert_eq!(s.map.walk.as_ref().unwrap().left_ms, Some(10_000));
}

#[test]
fn a_walk_can_be_left_for_the_index_and_ends_when_that_has_been_read() {
    let mut s = Alone::opened();
    let effects = s.send(Msg::Crawl);
    let walk = effects.iter().find_map(|e| if let Effect::StartWalk { cancel, .. } = e { Some(cancel) } else { None });
    let walk = walk.expect("a walk").clone();
    let effects = s.send(Msg::Fast);
    assert_eq!(kinds(&effects), ["Remember", "StartFast", "SecondLater"]);
    assert!(s.map.walking().is_some() && !walk.is_cancelled(), "it goes on until there is something better");
    let n = s.map.scanning.as_ref().unwrap().number;
    s.send(Msg::FastDone(n, Arc::new(FastAnswer::Drives(vec![fast('C')]))));
    assert!(walk.is_cancelled() && s.map.walking().is_none());
    assert!(s.map.stats().is_some(), "the index's picture");
}

#[test]
fn a_walk_past_what_the_drive_holds_says_no_time_left() {
    let mut s = Alone::opened();
    s.send(Msg::Crawl);
    let n = walk_number(&s);
    s.now_ms += 10_000;
    s.send(Msg::Walking(n, Step { files: 9, bytes: u64::MAX / 2, picture: None }));
    assert_eq!(s.map.walking().unwrap().left_ms, None);
}

#[test]
fn a_folder_that_cannot_be_read_says_so_and_can_be_tried_again() {
    let mut s = Alone::opened();
    s.send(Msg::Go(r"C:\Locked".into()));
    let n = walk_number(&s);
    let effects = s.send(Msg::Walked(n, Err("Access is denied.".into())));
    assert_eq!((s.map.failure(), effects.len()), (Some("Access is denied."), 0));
    assert!(kinds(&s.send(Msg::ScanAgain)).contains(&"StartWalk".to_owned()));
    assert_eq!(s.map.failure(), None);
}

// ------------------------------------------------------------------- the table

#[test]
fn the_arrow_keys_open_folders_and_go_back_up_to_the_same_row() {
    let mut s = Alone::scanned();
    s.send(Msg::Move(RowMove::Down));
    s.send(Msg::Move(RowMove::Down));
    assert_eq!(s.map.selected.as_deref(), Some(r"C:\Users"));
    s.send(Msg::Enter);
    assert_eq!(s.map.path, r"C:\Users");
    s.send(Msg::Up);
    assert_eq!((s.map.path.as_str(), s.map.selected.as_deref()), (r"C:\", Some(r"C:\Users")));
    s.send(Msg::Move(RowMove::End));
    assert_eq!(s.map.selected.as_deref(), Some(r"C:\System Volume Information"));
    s.send(Msg::Enter);
    assert_eq!(s.map.path, r"C:\", "nobody may look into that one");
    s.send(Msg::Up);
    assert_eq!(s.map.path, r"C:\", "there is nothing above a drive");
}

#[test]
fn a_long_list_scrolls_with_the_arrow_keys() {
    let mut s = Alone::opened();
    s.send(Msg::Go(r"C:\Many".into()));
    let n = walk_number(&s);
    let files = (0..60).map(|i| DiskNode::file(format!("f{i:02}"), 1_000 - i)).collect();
    s.send(Msg::Walked(n, Ok(walked(Tree { root: DiskNode::folder("Many", files), ..Tree::default() }))));
    let effects = s.send(Msg::Move(RowMove::Home));
    assert_eq!(kinds(&effects), ["IntoView"], "the first row is in sight already");
    let effects = s.send(Msg::Move(RowMove::End));
    assert_eq!(kinds(&effects), ["ScrollTable", "IntoView"]);
    let at = s.map.scrolled;
    assert!(at > 1_000.0);
    s.send(Msg::Move(RowMove::Up));
    assert!((s.map.scrolled - at).abs() < 0.5, "one row up is still in sight");
}

#[test]
fn a_page_scrolls_only_as_far_as_the_row_needs() {
    assert_eq!(into_view::offset(100.0, 500.0, 300.0, 34.0), None);
    assert_eq!(into_view::offset(100.0, 500.0, 50.0, 34.0), Some(26.0));
    assert_eq!(into_view::offset(0.0, 500.0, 480.0, 34.0), Some(38.0));
    assert_eq!(into_view::offset(10.0, 500.0, 0.0, 34.0), Some(0.0), "never above the page");
}

#[test]
fn a_heading_sorts_and_a_second_press_turns_it_round() {
    let mut s = Alone::scanned();
    s.send(Msg::SortBy(Column::Name));
    let up: Vec<String> = s.names().into_iter().map(str::to_owned).collect();
    s.send(Msg::SortBy(Column::Name));
    let mut down = s.names().into_iter().map(str::to_owned).collect::<Vec<_>>();
    assert_ne!(up, down);
    down.reverse();
    assert_eq!(up, down);
    // The map stays largest first, whatever the table does.
    assert_eq!(s.map.cells[0].name, "Games");
}

#[test]
fn a_search_waits_for_the_typing_to_stop() {
    let mut s = Alone::scanned();
    let effects = s.send(Msg::Search("us".into()));
    assert_eq!(kinds(&effects), ["SettleLater"]);
    assert_eq!(s.names(), ["Users"], "the table answers at once");
    let Effect::SettleLater(first) = effects[0] else { unreachable!() };
    s.send(Msg::Search("use".into()));
    assert!(s.send(Msg::Settled(first)).is_empty(), "typed on since");
    let now = s.map.counting_for();
    assert!(!s.send(Msg::Settled(now)).is_empty());
    // Half a pattern hides nothing.
    s.send(Msg::Search("/[/".into()));
    assert!(s.map.invalid && s.names().len() == 7);
}

// ------------------------------------------------- what can be done with a thing

fn choose(s: &mut Alone, path: &str, action: Action) -> Vec<Effect> {
    s.send(Msg::Menu(path.into()));
    assert!(s.map.menu.is_some(), "{path} has a menu");
    s.send(Msg::Choose(action))
}

fn move_games(s: &mut Alone) -> Vec<Effect> {
    let effects = choose(s, r"C:\Games", Action::Quarantine);
    let Effect::AskToMove(subject) = effects.into_iter().next().unwrap() else { panic!("it asks first") };
    assert_eq!(kinds(&s.send(Msg::MoveIt(subject.clone()))), ["MoveIt"]);
    s.send(Msg::Moved(subject, Ok(r"C:\q\batch-1".into())))
}

#[test]
fn what_was_moved_leaves_the_page_and_an_undo_brings_it_back() {
    let mut s = Alone::scanned();
    let (whole, games) = (s.total(), s.size_of("Games"));
    let effects = move_games(&mut s);
    let Effect::Say(said) = &effects[0] else { panic!("{effects:?}") };
    assert_eq!((said.tone, said.undo.as_slice()), (Tone::Success, [r"C:\q\batch-1".to_owned()].as_slice()));
    assert!(!s.names().contains(&"Games"));
    assert_eq!(s.total(), whole - games);
    s.send(Msg::Restored(vec!["another batch".into()]));
    assert!(!s.names().contains(&"Games"));
    s.send(Msg::Restored(vec![r"C:\q\batch-1".into()]));
    assert_eq!((s.total(), s.size_of("Games")), (whole, games));
    s.send(Msg::Restored(vec![r"C:\q\batch-1".into()]));
    assert_eq!(s.total(), whole, "once");
}

#[test]
fn what_may_not_be_moved_stays_and_the_reason_is_said() {
    let mut s = Alone::scanned();
    let whole = s.total();
    let subject = Box::new(s.map.subject(r"C:\Windows").unwrap());
    let effects = s.send(Msg::Moved(subject.clone(), Err(MoveError::Protected("Windows needs it".into()))));
    let Effect::Say(said) = &effects[0] else { panic!() };
    assert_eq!((said.tone, said.words.as_str(), said.undo.len()), (Tone::Warning, "Windows needs it", 0));
    let effects = s.send(Msg::Moved(subject, Err(MoveError::Failed(String::new()))));
    let Effect::Say(said) = &effects[0] else { panic!() };
    assert!(said.tone == Tone::Danger && !said.words.is_empty());
    assert_eq!(s.total(), whole);
}

#[test]
fn a_folder_is_left_out_of_scans_once() {
    let mut s = Alone::scanned();
    s.settings.set_rest("excludeFolders", json!([r"d:\other"]));
    let effects = choose(&mut s, r"C:\Games", Action::Exclude);
    let [Effect::Exclude { folders, path }] = effects.as_slice() else { panic!("{effects:?}") };
    assert_eq!(folders, &[r"d:\other", r"C:\Games"]);
    // Said once it is known whether it was saved.
    for (saved, tone) in [(true, Tone::Success), (false, Tone::Danger)] {
        let said = s.send(Msg::Excluded(path.clone(), saved));
        let [Effect::Say(said)] = said.as_slice() else { panic!("{said:?}") };
        assert_eq!((said.tone, said.words.contains(r"C:\Games")), (tone, saved), "{}", said.words);
    }
    s.settings.set_rest("excludeFolders", json!([r"c:\games\"]));
    assert_eq!(kinds(&choose(&mut s, r"C:\Games", Action::Exclude)), ["Say"], "it is in the list already");
}

#[test]
fn the_other_choices_do_what_they_say() {
    let mut s = Alone::scanned();
    assert_eq!(kinds(&choose(&mut s, r"C:\Games", Action::Reveal)), ["Reveal"]);
    assert_eq!(kinds(&choose(&mut s, r"C:\Games", Action::Properties)), ["Properties"]);
    let effects = choose(&mut s, r"C:\pagefile.sys", Action::CopyPath);
    assert!(matches!(&effects[0], Effect::Copy(path) if path == r"C:\pagefile.sys"));
}

#[test]
fn the_table_goes_out_as_it_is_on_the_page() {
    let mut s = Alone::scanned();
    s.send(Msg::Search("us".into()));
    let effects = s.send(Msg::ExportCsv);
    let Effect::ExportCsv { name, text } = &effects[0] else { panic!() };
    assert!(std::path::Path::new(name).extension().is_some_and(|e| e == "csv"), "{name}");
    assert!(text.contains("Users") && !text.contains("pagefile"), "{text}");
    s.send(Msg::Search(String::new()));
    s.send(Msg::Go(r"C:\Users\Alex".into()));
    s.send(Msg::Show(View::Files));
    let n = s.map.counting_for();
    let shown = s.map.shown().unwrap();
    let figures = prune_app::disk_map::state::Figures::of(shown.tree, shown.root, &s.map.path, &s.map.filter);
    s.send(Msg::Figures(n, Arc::new(figures)));
    let effects = s.send(Msg::ExportCsv);
    let Effect::ExportCsv { text, .. } = &effects[0] else { panic!() };
    assert!(text.contains(r"Videos\Holiday.mp4"), "{text}");
    assert_eq!(kinds(&s.send(Msg::Exported(Ok(None)))), Vec::<String>::new(), "cancelled");
    assert_eq!(kinds(&s.send(Msg::Exported(Err("full".into())))), ["Say"]);
}

// ----------------------------------------------------------------- saved scans

#[test]
fn a_saved_scan_is_shown_until_it_is_closed_or_the_drive_is_scanned() {
    let mut s = Alone::scanned();
    let meta = Meta { root: r"C:\".into(), label: "before".into(), ..Meta::default() };
    let old = Tree { root: DiskNode::folder("C:", vec![DiskNode::file("old.bin", 5)]), ..Tree::default() };
    let show = Msg::ShowSaved(Arc::new((meta, old)));
    s.send(show.clone());
    assert_eq!(s.names(), ["old.bin"]);
    assert!(s.map.old().is_some() && !s.map.is_last_scan());
    s.send(Msg::CloseSaved);
    assert_eq!(s.names()[0], "Games");
    s.send(show);
    s.send(Msg::Fast);
    let n = s.map.scanning.as_ref().unwrap().number;
    s.send(Msg::FastDone(n, Arc::new(FastAnswer::Drives(vec![fast('C')]))));
    assert!(s.map.old().is_none());
}

#[test]
fn a_scan_is_saved_compared_and_deleted_from_the_dialog() {
    let c = Catalog::load("en");
    let mut s = Alone::scanned();
    let effects = s.send(Msg::OpenSaved);
    let Effect::OpenSavedScans(current) = effects.into_iter().next().unwrap() else { panic!() };
    let mut d = Dialog::Saved(Saved::new(3, current, 1_797_768_000_000));
    let names = |d: &mut Dialog, m: dialogs::Msg| -> Vec<String> {
        d.update(m, &c).iter().map(|e| format!("{e:?}").split([' ', '(']).next().unwrap().to_owned()).collect()
    };
    assert_eq!(names(&mut d, dialogs::Msg::Save), ["Save"]);
    assert!(names(&mut d, dialogs::Msg::Save).is_empty(), "once");
    assert_eq!(names(&mut d, dialogs::Msg::Kept(3, Ok("C:".into()))), ["Say"]);
    let meta = |id: &str| Meta { id: id.into(), ..Meta::default() };
    names(&mut d, dialogs::Msg::Listed(2, vec![meta("late")]));
    names(&mut d, dialogs::Msg::Listed(3, vec![meta("a"), meta("b"), meta("c")]));
    assert!(names(&mut d, dialogs::Msg::Compare).is_empty(), "two are needed");
    names(&mut d, dialogs::Msg::Pick("a".into()));
    names(&mut d, dialogs::Msg::Pick("b".into()));
    assert_eq!(names(&mut d, dialogs::Msg::Compare), ["Compare"]);
    names(&mut d, dialogs::Msg::Back);
    assert!(names(&mut d, dialogs::Msg::AskDelete("a".into())).is_empty(), "it asks first");
    assert_eq!(names(&mut d, dialogs::Msg::Delete("a".into())), ["Delete"]);
    assert_eq!(names(&mut d, dialogs::Msg::Open("b".into())), ["Open"]);
}

// ------------------------------------------------------------------ in the app

fn at(shot: Shot) -> App {
    disk_map_app(shot, &Options::default())
}

fn key(app: &mut App, name: &str) {
    let _ = app.update(Message::Key(KeyInput::named(name)));
}

#[test]
fn the_keys_work_on_the_page_and_not_while_typing() {
    let mut app = at(Shot::Scanned);
    key(&mut app, "ArrowDown");
    key(&mut app, "Enter");
    assert_eq!(app.disk_map().path, r"C:\Games");
    key(&mut app, "Backspace");
    assert_eq!(app.disk_map().path, r"C:\");
    let _ = app.update(Message::Key(KeyInput::ctrl("f", "KeyF")));
    let _ = app.update(Message::DiskMap(Msg::Search("us".into())));
    key(&mut app, "Backspace");
    key(&mut app, "ArrowDown");
    assert_eq!((app.disk_map().path.as_str(), app.disk_map().selected.as_deref()), (r"C:\", None));
    key(&mut app, "Escape");
    assert_eq!(app.disk_map().search, "", "the first Escape clears the search");
    assert!(app.typing());
    key(&mut app, "Escape");
    assert!(!app.typing(), "the second leaves the box");
}

#[test]
fn a_menu_opens_from_the_mouse_and_from_the_keyboard() {
    let mut app = at(Shot::Selected);
    let _ = app.update(Message::RightPressed(Point::new(400.0, 480.0)));
    assert_eq!(app.disk_map().menu.as_ref().unwrap().subject.name, "Users");
    key(&mut app, "ArrowDown");
    assert!(app.disk_map().menu.is_some(), "the arrows stay in it");
    key(&mut app, "Escape");
    assert!(app.disk_map().menu.is_none());
    let _ = app.update(Message::Key(KeyInput { shift: true, ..KeyInput::named("F10") }));
    assert!(app.disk_map().menu.is_some());
    // The dialog it opens has the keyboard, and Escape closes it.
    let _ = app.update(Message::DiskMap(Msg::Choose(Action::Properties)));
    assert!(matches!(app.modal(), Some(Modal::Disk(_))));
    key(&mut app, "Backspace");
    assert_eq!(app.disk_map().path, r"C:\");
    key(&mut app, "Escape");
    assert!(app.modal().is_none());
}

#[test]
fn moving_something_asks_and_then_offers_to_undo() {
    let mut app = at(Shot::Move);
    let _ = app.update(Message::Modal(prune_app::modal::ModalMsg::Disk(dialogs::Msg::Confirm)));
    assert!(app.modal().is_none(), "the question is answered");
    let subject = Box::new(app.disk_map().subject(r"C:\Games").unwrap());
    let _ = app.update(Message::DiskMap(Msg::Moved(subject, Ok(r"C:\q\b".into()))));
    assert_eq!(app.toasts().list().len(), 1);
    let back = prune_app::uninstall::flow::Restored { restored: vec![r"C:\q\b".into()], ..Default::default() };
    let _ = app.update(Message::Undone(back, 1));
    assert!(app.disk_map().rows.iter().any(|r| r.name == "Games"));
}

#[test]
fn a_real_key_is_told_apart() {
    use keyboard::key::{Code, Named, Physical};
    for (named, code, expected) in
        [(Named::Backspace, Code::Backspace, "Backspace"), (Named::ContextMenu, Code::ContextMenu, "ContextMenu")]
    {
        let event = keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(named),
            modified_key: keyboard::Key::Named(named),
            physical_key: Physical::Code(code),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::empty(),
            text: None,
            repeat: false,
        };
        assert_eq!(KeyInput::from_event(&event).map(|k| k.key).as_deref(), Some(expected));
    }
}

// -------------------------------------------------------------- a screen reader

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
            let app = disk_map_app(shot, &Options { lang: lang.into(), ..Options::default() });
            assert!(nodes(&app).len() > 6, "{lang} {}", shot.name());
        }
    }
}

#[test]
fn a_screen_reader_opens_a_folder_and_searches() {
    let mut app = at(Shot::Scanned);
    let games = named(&app, Role::Button, "Games");
    let _ = app.update(Message::Access(Command::Press(games)));
    assert_eq!(app.disk_map().path, r"C:\Games");
    let field = nodes(&app).into_iter().find(|(_, n)| n.role() == Role::SearchInput).expect("the search box").0;
    let _ = app.update(Message::Access(Command::Write(field, "voy".into())));
    assert_eq!(app.disk_map().search, "voy");
}

// ------------------------------------------------------------------- the picture

const LANGS: [&str; 5] = ["en", "el", "ar", "ja", "de"];

#[test]
fn nothing_is_drawn_past_the_page_in_the_narrowest_window() {
    let size = narrow_client_px(1.0);
    for lang in LANGS {
        for shot in [Shot::Chooser, Shot::Scanned, Shot::Files, Shot::Stopped, Shot::Last] {
            let app = disk_map_app(shot, &Options { lang: lang.into(), ..Options::default() });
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

#[test]
fn what_each_state_needs_can_be_pressed_in_the_narrowest_window() {
    let size = narrow_client_px(1.0);
    // As wide as that, and long enough for what is further down the page.
    let size = Size::new(size.width as f32, 1_300.0);
    let needs = [
        (Shot::Chooser, vec!["Fast", "Crawl", "Drive('D')", "OpenSaved"]),
        (Shot::Scanned, vec!["Fast", "Show(Files)", "ExportCsv", "ExportPng"]),
        (Shot::Walking, vec!["StopWalk"]),
        (Shot::Failed, vec!["ScanAgain"]),
        (Shot::Move, vec!["Confirm", "Close"]),
        (Shot::Saved, vec!["Save", "Compare", "Close"]),
    ];
    for lang in ["en", "el", "de"] {
        for (shot, wanted) in &needs {
            let app = disk_map_app(*shot, &Options { lang: lang.into(), ..Options::default() });
            let said = pressable_every(app.view(), size, 12);
            for one in wanted {
                assert!(said.contains(one), "{lang} {}: no {one} in {said}", shot.name());
            }
        }
    }
}

#[test]
fn the_map_as_a_picture_is_drawn_at_twice_the_size() {
    let app = at(Shot::Scanned);
    let cells = map::cells(app.disk_map(), &Catalog::load("en"));
    assert!(cells.len() > 5);
    let picture = map::picture(cells, 600.0, app.palette(), true);
    assert_eq!((picture.width, picture.height), (1_200, map::HEIGHT as u32 * 2));
    let first = &picture.rgba[..4];
    assert!(picture.rgba.chunks(4).any(|px| px != first), "something is on it");
}

#[test]
fn the_page_has_a_name_for_its_search_box_and_itself() {
    assert_ne!(page::SEARCH_ID, page::PAGE_ID);
}
