//! The screen-reader tree (see `access`): what it holds, that it is a valid
//! tree for AccessKit, and what a press on each thing means.
use std::time::Instant;

use accesskit::{Action, Node, NodeId, Role, Toggled};
use prune_app::access::{Command, Item, Snapshot, decode, lay, tree};
use prune_app::app::{App, Message, Startup};
use prune_app::applications::Msg;
use prune_app::applications::fixture::Fixture;
use prune_app::modal::Modal;
use prune_app::screen::Screen;
use prune_app::toast::NewToast;
use prune_core::programs::view::{Filter, SortColumn};

#[path = "support/tree.rs"]
mod support;
use support::{assert_valid, by_id};

fn applications(fixture: Fixture) -> App {
    let mut app = App::new(Startup { reduced_motion: true, ..Startup::default() });
    let _ = app.update(Message::Navigate(Screen::Applications));
    app.load_applications_fixture(fixture);
    app
}

fn nodes(app: &App) -> Vec<(NodeId, Node)> {
    let update = tree(&app.access_snapshot());
    assert_valid(&update);
    update.nodes
}

fn is(node: &Node, role: Role, name: &str) -> bool {
    node.role() == role && node.label() == Some(name)
}

/// The one thing of this kind with this name.
fn node(app: &App, role: Role, name: &str) -> (NodeId, Node) {
    let mut found: Vec<_> = nodes(app).into_iter().filter(|(_, n)| is(n, role, name)).collect();
    assert_eq!(found.len(), 1, "{role:?} {name}");
    found.remove(0)
}

fn send(app: &mut App, command: Command) {
    let _ = app.update(Message::Access(command));
}

fn press(app: &mut App, role: Role, name: &str) {
    let (id, node) = node(app, role, name);
    assert!(node.supports_action(Action::Click) && !node.is_disabled(), "{name}");
    send(app, decode(id).expect("a press that means something"));
}

/// The button of this program with this word.
fn row_button(app: &App, program: &str, word: &str) -> NodeId {
    let all = nodes(app);
    let row = all.iter().find(|(_, n)| is(n, Role::Group, program)).unwrap_or_else(|| panic!("{program}"));
    let named = |id: &&NodeId| all.iter().any(|(i, n)| i == *id && is(n, Role::Button, word));
    *row.1.children().iter().find(named).unwrap_or_else(|| panic!("{word}"))
}

// ---------------------------------------------------------- the tree itself

#[test]
fn a_screen_is_the_rail_its_heading_and_what_it_says() {
    let items = vec![Item::text("Nothing yet."), Item::button("Scan", Some(1))];
    let page = lay(items, "here");
    let snap = Snapshot {
        title: "Prune".into(),
        nav: vec![("Dashboard".into(), false), ("Settings".into(), true)],
        heading: "Settings".into(),
        summary: "Two things".into(),
        page: page.nodes,
        page_top: page.top,
        ..Snapshot::default()
    };
    let update = tree(&snap);
    assert_valid(&update);
    let all = by_id(&update);
    let roles = |r: Role| all.values().filter(|n| n.role() == r).count();
    assert_eq!([Role::Window, Role::Navigation, Role::Heading, Role::Main].map(roles), [1; 4]);
    assert_eq!(all[&NodeId(100)].is_selected(), None);
    assert_eq!(all[&NodeId(101)].is_selected(), Some(true), "the open screen");
    let words: Vec<_> = all.values().filter(|n| n.role() == Role::Label).filter_map(|n| n.value()).collect();
    assert!(words.contains(&"Two things") && words.contains(&"Nothing yet."));
}

#[test]
fn a_press_means_the_rail_item_it_was_made_for() {
    assert_eq!(decode(NodeId(100)), Some(Command::Nav(0)));
    assert_eq!(decode(NodeId(107)), Some(Command::Nav(7)));
    for not_a_button in [0, 1, 4, 11, 12, 200, 1000, 99999] {
        assert_eq!(decode(NodeId(not_a_button)), None, "{not_a_button}");
    }
}

// ------------------------------------------------------------- applications

#[test]
fn a_program_is_read_as_its_row_is_and_everything_offered_can_be_pressed() {
    let app = applications(Fixture::Loaded);
    let (_, row) = node(&app, Role::Group, "Wave Quest");
    let about = row.description().expect("what the row shows");
    for fact in ["Size: 93 GB", "Version: 1.4.2", "Company: Kuro Games", "New"] {
        assert!(about.contains(fact), "{fact} is not in {about}");
    }
    let shown = app.applications().rows().count();
    let all = nodes(&app);
    let ticks = all.iter().filter(|(_, n)| n.label().is_some_and(|l| l.starts_with("Select ")) && l_is_check(n));
    assert_eq!(ticks.count(), shown + 1, "every row, and Select all shown");
    for (id, n) in &all {
        if n.supports_action(Action::Click) {
            assert!(decode(*id).is_some(), "{:?}", n.label());
        }
    }
}

fn l_is_check(n: &Node) -> bool {
    n.role() == Role::CheckBox
}

#[test]
fn uninstall_is_reached_from_the_row() {
    let mut app = applications(Fixture::Loaded);
    let id = row_button(&app, "Wave Quest", "Uninstall");
    send(&mut app, Command::Press(id));
    let Some(Modal::Uninstall(d)) = app.modal() else { panic!("no uninstall dialog") };
    assert_eq!(d.program.name, "Wave Quest");
    // The dialog is all there is while it is open: a late press on the row does nothing.
    assert!(!nodes(&app).iter().any(|(i, _)| *i == id));
    send(&mut app, Command::Press(id));
    assert!(matches!(app.modal(), Some(Modal::Uninstall(_))));
}

#[test]
fn ticking_says_what_it_adds_up_to_and_offers_the_batch() {
    let mut app = applications(Fixture::Loaded);
    assert_eq!(node(&app, Role::CheckBox, "Select all shown").1.toggled(), Some(Toggled::False));
    press(&mut app, Role::CheckBox, "Select Wave Quest");
    assert_eq!(node(&app, Role::CheckBox, "Select Wave Quest").1.toggled(), Some(Toggled::True));
    assert_eq!(node(&app, Role::CheckBox, "Select all shown").1.toggled(), Some(Toggled::Mixed));
    let said: Vec<_> = nodes(&app).into_iter().filter(|(_, n)| n.role() == Role::Status).collect();
    assert!(said.iter().any(|(_, n)| n.label().is_some_and(|l| l.contains("93 GB"))), "{said:?}");
    press(&mut app, Role::CheckBox, "Select all shown");
    assert!(app.applications().all_selected());
    press(&mut app, Role::CheckBox, "Clear selection");
    assert!(app.applications().selected_rows().is_empty());
    press(&mut app, Role::CheckBox, "Select Wave Quest");
    let batch = nodes(&app).into_iter().find(|(_, n)| {
        n.role() == Role::Button && n.label().is_some_and(|l| l.starts_with("Uninstall") && l.contains('1'))
    });
    send(&mut app, Command::Press(batch.expect("the batch button").0));
    assert!(matches!(app.modal(), Some(Modal::Batch(_))));
}

#[test]
fn a_row_that_cannot_be_ticked_says_why() {
    let app = applications(Fixture::Loaded);
    let all = nodes(&app);
    let off: Vec<_> = all.iter().filter(|(_, n)| l_is_check(n) && n.is_disabled()).collect();
    assert!(!off.is_empty(), "the fixture has one");
    assert!(off.iter().all(|(_, n)| n.description().is_some_and(|d| !d.is_empty())));
}

#[test]
fn search_filters_and_sort_work_from_a_reader() {
    let mut app = applications(Fixture::Loaded);
    let (search, box_) = node(&app, Role::SearchInput, "Search applications…");
    assert!(box_.supports_action(Action::SetValue));
    send(&mut app, Command::Write(search, "wave".into()));
    assert_eq!(app.applications().query, "wave");
    assert_eq!(app.applications().rows().count(), 1);
    assert_eq!(node(&app, Role::SearchInput, "Search applications…").1.value(), Some("wave"));
    send(&mut app, Command::Press(search));
    assert_eq!(app.applications().query, "wave", "a field is written in, not pressed");

    send(&mut app, Command::Write(search, "no such program".into()));
    let said = |app: &App, words: &str| {
        nodes(app).iter().any(|(_, n)| n.role() == Role::Status && n.label().is_some_and(|l| l.contains(words)))
    };
    assert!(said(&app, "Nothing matches \"no such program\"."));
    press(&mut app, Role::Button, "Clear search and filters");
    assert_eq!(app.applications().query, "");

    press(&mut app, Role::RadioButton, "Company");
    assert_eq!(app.applications().sort.column, SortColumn::Publisher);
    let store = nodes(&app)
        .into_iter()
        .find(|(_, n)| n.role() == Role::RadioButton && n.label().is_some_and(|l| l.contains("Store")));
    send(&mut app, Command::Press(store.expect("a Store filter").0));
    assert_eq!(app.applications().filter, Filter::Store);
}

#[test]
fn a_list_that_is_loading_or_failed_says_so_and_offers_no_rows() {
    for (fixture, words) in
        [(Fixture::Loading, "Reading installed programs"), (Fixture::Error, "Couldn't load programs")]
    {
        let app = applications(fixture);
        let all = nodes(&app);
        assert!(all.iter().any(|(_, n)| n.role() == Role::Status && n.label().is_some_and(|l| l.contains(words))));
        assert!(!all.iter().any(|(_, n)| l_is_check(n) || n.role() == Role::SearchInput));
        node(&app, Role::Button, "Hunter");
    }
}

// ------------------------------------------------------------------- toasts

#[test]
fn a_toast_is_read_out_and_its_undo_can_be_reached_over_a_dialog_too() {
    let mut app = applications(Fixture::Loaded);
    let _ = app.update(Message::Applications(Msg::SetHidden("wave".into(), true)));
    assert_eq!(app.toasts().list().len(), 1);
    let words = app.toasts().list()[0].message.clone();
    let _ = app.toast(NewToast::new("Copied."));
    let _ = app.update(Message::Applications(Msg::Inert(prune_app::applications::Tool::Forced)));
    assert!(app.modal().is_some());
    let all = nodes(&app);
    for said in [words.as_str(), "Copied."] {
        assert!(all.iter().any(|(_, n)| is(n, Role::Status, said)), "{said}");
    }
    let (word, _) = app.toasts().list().iter().find_map(|t| t.action.clone()).expect("an undo");
    press(&mut app, Role::Button, &word);
    assert!(app.applications().hidden.is_empty(), "it is shown again");
    // Each notice's own button, whatever has come or gone around it.
    let closes = |app: &App| -> Vec<NodeId> {
        let close = |(id, n): (NodeId, Node)| is(&n, Role::Button, "Dismiss notification").then_some(id);
        nodes(app).into_iter().filter_map(close).collect()
    };
    let before = closes(&app);
    assert!(!before.is_empty());
    let _ = app.toast(NewToast::new("One more."));
    assert!(before.iter().all(|id| closes(&app).contains(id)));
    for id in before {
        send(&mut app, Command::Press(id));
    }
    let left: Vec<_> = app.toasts().list().iter().map(|t| t.message.as_str()).collect();
    assert_eq!(left, ["One more."]);
}

// -------------------------------------------------------------------- speed

#[test]
fn building_the_tree_for_a_big_list_is_quick() {
    // Built after every update, so it must stay far below a frame. A row is a
    // group, its tick and its buttons.
    let rows = |n: usize| -> Vec<Item<Msg>> {
        let one = |i: usize| {
            let id = i.to_string();
            let mut has = vec![Item::check(format!("Select {i}"), false.into(), Some(Msg::Toggle(id.clone())))];
            has.extend((0..5).map(|b| Item::button(format!("Button {b}"), Some(Msg::Uninstall(id.clone())))));
            Item::group(format!("Program {i}"), has).about("Size: 1 GB, Version: 1.2, Company: Acme")
        };
        (0..n).map(one).collect()
    };
    let start = Instant::now();
    for _ in 0..10 {
        let page = lay(rows(1000), "applications");
        let snap = Snapshot { page: page.nodes, page_top: page.top, ..Snapshot::default() };
        std::hint::black_box(tree(&snap));
    }
    let each = start.elapsed() / 10;
    // A debug build is several times slower than release; the bound is generous.
    assert!(each.as_millis() < 150, "{each:?} for 1000 rows");
}
