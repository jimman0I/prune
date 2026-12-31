//! Disk Map: tick things across folders, review them, move them all at once.
//! Every task the app hands back is dropped, so nothing is read or moved.
use std::sync::Arc;

use accesskit::Role;
use prune_app::app::{App, Message};
use prune_app::disk_map::Msg;
use prune_app::disk_map::dialogs::{self, Dialog};
use prune_app::disk_map::fixture::{Shot, drive_tree, drives};
use prune_app::disk_map::state::{DiskMap, Effect, Env, FastAnswer};
use prune_app::disk_map::ticks::Tick;
use prune_app::modal::{Modal, ModalMsg};
use prune_app::render::{Options, disk_map_app};
use prune_core::disk::Tree;
use prune_core::disk::ntfs::volume::Stats;
use prune_core::disk::paths::MoveError;
use prune_core::disk::saved::{Meta, Source};
use prune_core::i18n::Catalog;
use prune_core::settings::{Settings, SizeUnits};

const GAMES: &str = r"C:\Games";
const VOYAGER: &str = r"C:\Games\Voyager";
const RACING: &str = r"C:\Games\Racing";

struct Alone {
    map: DiskMap,
    settings: Settings,
}

impl Alone {
    fn send(&mut self, msg: Msg) -> Vec<Effect> {
        let catalog = Catalog::load("en");
        let env = Env { settings: &self.settings, catalog, units: SizeUnits::default(), now_ms: 1_000 };
        self.map.update(msg, &env)
    }

    fn opened() -> Alone {
        let mut s = Alone { map: DiskMap::default(), settings: Settings::default() };
        s.map.opened();
        s.send(Msg::Drives(Arc::new(drives())));
        s.send(Msg::Last('C', None));
        s
    }

    fn scan(&mut self, tree: Tree) {
        self.send(Msg::Fast);
        let n = self.map.scanning.as_ref().unwrap().number;
        let drive = ('C', Ok((Arc::new(tree), Stats { complete: true, ..Stats::default() })));
        self.send(Msg::FastDone(n, Arc::new(FastAnswer::Drives(vec![drive]))));
    }

    fn scanned() -> Alone {
        let mut s = Alone::opened();
        s.scan(drive_tree(false));
        s
    }

    fn tick(&mut self, path: &str) {
        self.send(Msg::Tick(path.into()));
    }

    fn size(&self, name: &str) -> u64 {
        self.map.rows.iter().find(|r| r.name == name).unwrap().size
    }
}

#[test]
fn nothing_starts_ticked_and_a_tick_counts_what_it_holds() {
    let mut s = Alone::scanned();
    assert_eq!(s.map.ticks.len(), 0);
    let games = s.size("Games");
    s.tick(GAMES);
    assert_eq!((s.map.ticks.len(), s.map.ticks.bytes()), (1, games));
    s.tick(GAMES);
    assert_eq!(s.map.ticks.len(), 0);
}

#[test]
fn a_ticked_folder_takes_over_what_is_inside_and_holds_it() {
    let mut s = Alone::scanned();
    let games = s.size("Games");
    s.send(Msg::Go(GAMES.into()));
    s.tick(VOYAGER);
    s.send(Msg::Go(r"C:\".into()));
    s.tick(GAMES);
    assert_eq!((s.map.ticks.len(), s.map.ticks.bytes()), (1, games), "nothing counts twice");
    s.send(Msg::Go(GAMES.into()));
    assert_eq!(s.map.ticks.state(VOYAGER), Tick::Inside);
    s.tick(VOYAGER);
    assert_eq!(s.map.ticks.len(), 1, "it cannot be ticked again");
}

#[test]
fn ticks_stay_while_moving_between_folders_and_drives() {
    let mut s = Alone::scanned();
    s.send(Msg::Go(GAMES.into()));
    s.tick(VOYAGER);
    s.send(Msg::Drive('D'));
    assert_eq!(s.map.ticks.len(), 1);
    s.send(Msg::Drive('C'));
    s.send(Msg::Go(GAMES.into()));
    assert_eq!(s.map.ticks.state(VOYAGER), Tick::Yes);
    s.send(Msg::ClearTicks);
    assert_eq!(s.map.ticks.len(), 0);
}

#[test]
fn what_prune_will_not_move_cannot_be_ticked() {
    let mut s = Alone::scanned();
    for protected in [r"C:\Windows", r"C:\Program Files"] {
        s.tick(protected);
        assert_eq!(s.map.ticks.len(), 0, "{protected}");
        assert!(!s.map.tickable(protected));
    }
    assert!(s.map.tickable(GAMES));
    // A remembered scan is old: nothing is moved from it.
    let mut old = Alone::opened();
    let meta = Meta { root: r"C:\".into(), source: Source::Fast, saved_at: 5, ..Meta::default() };
    old.send(Msg::Last('C', Some(Arc::new((meta, drive_tree(false))))));
    old.tick(GAMES);
    assert_eq!(old.map.ticks.len(), 0);
}

#[test]
fn review_moves_the_lot_and_what_fails_stays_ticked_and_is_named() {
    let mut s = Alone::scanned();
    s.send(Msg::Go(GAMES.into()));
    let (voyager, racing) = (s.size("Voyager"), s.size("Racing"));
    s.tick(RACING);
    s.tick(VOYAGER);
    let effects = s.send(Msg::ReviewTicks);
    let Some(Effect::ReviewTicks(list, _)) = effects.first() else { panic!("{effects:?}") };
    let paths: Vec<&str> = list.iter().map(|x| x.path.as_str()).collect();
    assert_eq!(paths, [VOYAGER, RACING], "biggest first");
    let effects = s.send(Msg::MoveTicked);
    let Some(Effect::MoveMany(list)) = effects.first() else { panic!("{effects:?}") };
    let results = vec![
        (list[0].clone(), Ok("batch-1".to_owned())),
        (list[1].clone(), Err(MoveError::Failed("Something is using that.".into()))),
    ];
    let effects = s.send(Msg::MovedMany(Arc::new(results)));
    assert_eq!((s.map.ticks.len(), s.map.ticks.bytes()), (1, racing));
    assert_eq!(s.map.ticks.why_not(RACING), Some("Something is using that."));
    assert!(s.map.rows.iter().all(|r| r.name != "Voyager"), "it is gone from the page");
    assert!(voyager > 0);
    let said: Vec<_> =
        effects.iter().filter_map(|e| if let Effect::Say(said) = e { Some(said) } else { None }).collect();
    assert_eq!(said.len(), 2, "{said:?}");
    assert_eq!(said[0].undo, ["batch-1"]);
    assert_eq!(said[1].words, "Something is using that.");
    assert_eq!(said[1].detail.as_deref(), Some(RACING));
}

#[test]
fn a_new_scan_drops_the_ticks_on_what_is_gone() {
    let mut s = Alone::scanned();
    s.send(Msg::Go(GAMES.into()));
    s.tick(VOYAGER);
    s.tick(RACING);
    s.send(Msg::Go(r"C:\".into()));
    let mut tree = drive_tree(false);
    let games = tree.root.children.as_mut().unwrap().iter_mut().find(|c| &*c.name == "Games").unwrap();
    games.children.as_mut().unwrap().retain(|c| &*c.name != "Voyager");
    s.scan(tree);
    assert_eq!(s.map.ticks.state(VOYAGER), Tick::No);
    assert_eq!(s.map.ticks.state(RACING), Tick::Yes);
}

// ------------------------------------------------------------- on the screen

fn labels(app: &App, role: Role) -> Vec<String> {
    let nodes = prune_app::access::tree(&app.access_snapshot()).nodes;
    nodes.iter().filter(|(_, n)| n.role() == role).filter_map(|(_, n)| n.label()).map(str::to_owned).collect()
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::DiskMap(msg));
}

#[test]
fn every_row_has_a_box_and_the_bar_says_how_many() {
    let mut app = disk_map_app(Shot::Scanned, &Options::default());
    let boxes = labels(&app, Role::CheckBox);
    assert!(boxes.iter().any(|b| b == "Tick Games"), "{boxes:?}");
    assert!(!boxes.iter().any(|b| b == "Tick Windows"), "protected");
    assert!(!labels(&app, Role::Button).contains(&"Review".to_owned()), "no bar yet");
    send(&mut app, Msg::Tick(GAMES.into()));
    let buttons = labels(&app, Role::Button);
    assert!(buttons.contains(&"Review".to_owned()) && buttons.contains(&"Clear".to_owned()), "{buttons:?}");
    send(&mut app, Msg::ReviewTicks);
    let Some(Modal::Disk(d)) = app.modal() else { panic!("no review") };
    let Dialog::Ticked(list, _) = &**d else { panic!("wrong dialog") };
    assert_eq!(list.len(), 1);
    let _ = app.update(Message::Modal(ModalMsg::Disk(dialogs::Msg::Untick(GAMES.into()))));
    assert_eq!(app.disk_map().ticks.len(), 0);
    assert!(app.modal().is_none(), "nothing left to review");
}
