//! The screen-reader tree (see `access`): what it holds, that it is a valid
//! tree for AccessKit, and what a press on each button means.

use std::collections::{HashMap, HashSet};
use std::time::Instant;

use accesskit::{Action, NodeId, Role, Toggled};
use prune_app::access::{Columns, Command, MAX_ROWS, RowSnap, Snapshot, decode, tree};

fn row(n: usize) -> RowSnap {
    RowSnap { name: format!("Program {n}"), size: format!("{n} MB"), publisher: "Acme".into(), ticked: n == 2 }
}

fn applications(rows: usize) -> Snapshot {
    Snapshot {
        title: "Prune".into(),
        nav: ["Dashboard", "Disk Map", "Applications"]
            .iter()
            .enumerate()
            .map(|(i, w)| (w.to_string(), i == 2))
            .collect(),
        heading: "Installed applications".into(),
        summary: "3 installed applications".into(),
        search_label: "Search applications".into(),
        search_text: "pro".into(),
        filters: vec![("All".into(), true), ("Store (2)".into(), false)],
        columns: Columns { name: "Application".into(), size: "Size".into(), publisher: "Company".into() },
        rows: (0..rows).map(row).collect(),
        applications_open: true,
        ..Snapshot::default()
    }
}

fn by_id(update: &accesskit::TreeUpdate) -> HashMap<NodeId, &accesskit::Node> {
    update.nodes.iter().map(|(id, n)| (*id, n)).collect()
}

/// AccessKit refuses a tree with a dangling child, a node nobody owns, or a
/// duplicate id; check the same things here, with the root as the only orphan.
fn assert_valid(update: &accesskit::TreeUpdate) {
    let nodes = by_id(update);
    assert_eq!(nodes.len(), update.nodes.len(), "an id appears twice");
    let root = update.tree.as_ref().expect("a full tree names its root").root;
    assert!(nodes.contains_key(&root));
    let mut owned = HashSet::new();
    for node in nodes.values() {
        for child in node.children() {
            assert!(nodes.contains_key(child), "child {child:?} is not in the tree");
            assert!(owned.insert(*child), "{child:?} has two parents");
        }
    }
    for id in nodes.keys() {
        assert!(*id == root || owned.contains(id), "{id:?} has no parent");
    }
    assert!(nodes.contains_key(&update.focus));
}

#[test]
fn the_applications_tree_is_a_valid_tree_with_the_screen_in_it() {
    let update = tree(&applications(3));
    assert_valid(&update);
    let nodes = by_id(&update);
    let roles = |r: Role| nodes.values().filter(|n| n.role() == r).count();
    assert_eq!(roles(Role::Window), 1);
    assert_eq!(roles(Role::Navigation), 1);
    assert_eq!(roles(Role::Heading), 1);
    assert_eq!(roles(Role::SearchInput), 1);
    assert_eq!(roles(Role::Table), 1);
    assert_eq!(roles(Role::ColumnHeader), 3);
    assert_eq!(roles(Role::Row), 4, "a header row and three programs");
    assert_eq!(roles(Role::Cell), 9);
    assert_eq!(roles(Role::Button), 3 + 2, "three rail buttons, two chips");
}

#[test]
fn what_a_screen_reader_reads_is_the_words_on_screen() {
    let update = tree(&applications(3));
    // Controls carry their words as a label, plain text as its value.
    let labels: HashSet<&str> = update
        .nodes
        .iter()
        .flat_map(|(_, n)| [n.label(), if n.role() == Role::Label { n.value() } else { None }])
        .flatten()
        .collect();
    for word in [
        "Prune",
        "Dashboard",
        "Applications",
        "Installed applications",
        "3 installed applications",
        "Search applications",
        "All",
        "Store (2)",
        "Application",
        "Size",
        "Company",
        "Program 1",
        "1 MB",
        "Acme",
    ] {
        assert!(labels.contains(word), "{word} is missing");
    }
    let search = update.nodes.iter().map(|(_, n)| n).find(|n| n.role() == Role::SearchInput).unwrap();
    assert_eq!(search.value(), Some("pro"), "the typed text is the box's value");
}

#[test]
fn the_open_screen_the_chosen_chip_and_the_ticked_row_are_marked() {
    let update = tree(&applications(3));
    let nodes = by_id(&update);
    let rail: Vec<_> = (0..3).map(|i| nodes[&NodeId(100 + i)]).collect();
    assert_eq!(rail.iter().map(|n| n.is_selected()).collect::<Vec<_>>(), vec![None, None, Some(true)]);
    assert_eq!(nodes[&NodeId(200)].toggled(), Some(Toggled::True), "All is chosen");
    assert_eq!(nodes[&NodeId(201)].toggled(), Some(Toggled::False));
    let ticked: Vec<_> = nodes.values().filter(|n| n.role() == Role::Row && n.is_selected() == Some(true)).collect();
    assert_eq!(ticked.len(), 1);
    assert_eq!(ticked[0].label(), Some("Program 2"));
}

#[test]
fn the_table_says_how_big_it_is() {
    let update = tree(&applications(3));
    let table = update.nodes.iter().map(|(_, n)| n).find(|n| n.role() == Role::Table).unwrap();
    assert_eq!(table.row_count(), Some(4));
    assert_eq!(table.column_count(), Some(3));
}

#[test]
fn a_loading_list_says_so_instead_of_showing_an_empty_table() {
    let mut snap = applications(0);
    snap.loading = Some("Loading installed applications".into());
    let update = tree(&snap);
    assert_valid(&update);
    let roles: Vec<Role> = update.nodes.iter().map(|(_, n)| n.role()).collect();
    assert!(!roles.contains(&Role::Table));
    assert!(update.nodes.iter().any(|(_, n)| n.value() == Some("Loading installed applications")));
}

#[test]
fn another_screen_is_just_its_heading_and_the_rail() {
    let snap = Snapshot {
        title: "Prune".into(),
        nav: vec![("Dashboard".into(), true), ("Settings".into(), false)],
        heading: "Dashboard".into(),
        ..Snapshot::default()
    };
    let update = tree(&snap);
    assert_valid(&update);
    assert!(!update.nodes.iter().any(|(_, n)| n.role() == Role::Table || n.role() == Role::SearchInput));
}

#[test]
fn a_huge_list_is_cut_where_reading_it_stops_being_useful() {
    let update = tree(&applications(MAX_ROWS + 500));
    assert_valid(&update);
    let rows = update.nodes.iter().filter(|(_, n)| n.role() == Role::Row).count();
    assert_eq!(rows, MAX_ROWS + 1);
}

#[test]
fn only_the_buttons_offer_a_press() {
    let update = tree(&applications(3));
    for (id, node) in &update.nodes {
        let pressable = node.supports_action(Action::Click);
        assert_eq!(pressable, node.role() == Role::Button, "{id:?} {:?}", node.role());
    }
}

#[test]
fn a_press_means_the_rail_item_or_chip_it_was_made_for() {
    assert_eq!(decode(NodeId(100)), Some(Command::Nav(0)));
    assert_eq!(decode(NodeId(107)), Some(Command::Nav(7)));
    assert_eq!(decode(NodeId(200)), Some(Command::Filter(0)));
    assert_eq!(decode(NodeId(203)), Some(Command::Filter(3)));
    for not_a_button in [0, 1, 4, 8, 300, 1000, 1001, 99999] {
        assert_eq!(decode(NodeId(not_a_button)), None, "{not_a_button}");
    }
    // Every button the tree offers decodes to what it is.
    let update = tree(&applications(3));
    for (id, node) in &update.nodes {
        if node.role() == Role::Button {
            assert!(decode(*id).is_some(), "{id:?} offers a press that means nothing");
        }
    }
}

#[test]
fn building_the_tree_for_a_big_list_is_quick() {
    // Built after every update, so it must stay far below a frame.
    let snap = applications(1000);
    let start = Instant::now();
    for _ in 0..20 {
        std::hint::black_box(tree(&snap));
    }
    let each = start.elapsed() / 20;
    // A debug build is several times slower than release; the bound is generous.
    assert!(each.as_millis() < 50, "{each:?} for 1000 rows");
}
