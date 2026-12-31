//! Edit layout: the button in the strip, its editor, and the Dashboard
//! following it.

use accesskit::Role;
use iced::advanced::layout::{Layout, Limits};
use iced::advanced::widget::{Operation, Tree};
use iced::{Font, Pixels, Rectangle, Size};
use prune_app::app::{App, Message};
use prune_app::dashboard::fixture::Shot;
use prune_app::guide::Msg;
use prune_app::layout::{Part, Sizing};
use prune_app::render::{Options, dashboard_app};

fn app() -> App {
    dashboard_app(Shot::Found, &Options::default())
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Guide(msg));
}

fn labels(app: &App, role: Role) -> Vec<String> {
    let nodes = prune_app::access::tree(&app.access_snapshot()).nodes;
    nodes.iter().filter(|(_, n)| n.role() == role).filter_map(|(_, n)| n.label()).map(str::to_owned).collect()
}

struct Words(Vec<(String, Rectangle)>);

impl Operation for Words {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text(&mut self, _id: Option<&iced::widget::Id>, bounds: Rectangle, text: &str) {
        self.0.push((text.to_owned(), bounds));
    }
}

/// Each place `said` is in the window as drawn.
fn places(app: &App, said: &str) -> Vec<Rectangle> {
    let window = Size::new(1400.0, 2400.0);
    let renderer = iced_tiny_skia::Renderer::new(Font::DEFAULT, Pixels(16.0));
    let mut tree = Tree::empty();
    let mut element = app.view();
    tree.diff(element.as_widget());
    let node = element.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, window));
    let mut words = Words(Vec::new());
    element.as_widget_mut().operate(&mut tree, Layout::new(&node), &renderer, &mut words);
    words.0.into_iter().filter(|(text, at)| text == said && at.x > 90.0).map(|w| w.1).collect()
}

/// Where `said` is first, if it is.
fn place(app: &App, said: &str) -> Option<Rectangle> {
    places(app, said).first().copied()
}

const SPACE: &str = "Where is my space going?";
const LARGEST: &str = "Largest programs";
const CLEAN: &str = "Clean recommended";

#[test]
fn the_button_is_on_a_screen_with_something_to_arrange_and_opens_the_editor() {
    let mut a = app();
    assert!(labels(&a, Role::Button).contains(&"Edit layout".to_owned()));
    assert!(!labels(&a, Role::Button).contains(&"Done".to_owned()));
    send(&mut a, Msg::Arrange);
    let buttons = labels(&a, Role::Button);
    assert!(buttons.contains(&"Done".to_owned()));
    assert!(buttons.contains(&format!("Move up: {LARGEST}")), "{buttons:?}");
    send(&mut a, Msg::Arrange);
    assert!(!labels(&a, Role::Button).contains(&"Done".to_owned()));
}

#[test]
fn a_moved_card_moves_on_the_page() {
    let mut a = app();
    assert!(place(&a, SPACE).unwrap().y < place(&a, LARGEST).unwrap().y);
    send(&mut a, Msg::Shift(Part::Cards, "largest", -1));
    assert!(place(&a, LARGEST).unwrap().y < place(&a, SPACE).unwrap().y);
    send(&mut a, Msg::Reset);
    assert!(place(&a, SPACE).unwrap().y < place(&a, LARGEST).unwrap().y);
}

#[test]
fn a_hidden_card_is_gone_from_the_page_and_from_the_screen_reader() {
    let mut a = app();
    send(&mut a, Msg::Show(Part::Cards, "largest"));
    assert!(place(&a, LARGEST).is_none());
    assert!(!labels(&a, Role::Group).contains(&LARGEST.to_owned()));
    send(&mut a, Msg::Show(Part::Cards, "largest"));
    assert!(place(&a, LARGEST).is_some());
}

#[test]
fn two_half_cards_in_a_row_stand_side_by_side() {
    let mut a = app();
    send(&mut a, Msg::Half("space"));
    send(&mut a, Msg::Half("largest"));
    let (space, largest) = (place(&a, SPACE).unwrap(), place(&a, LARGEST).unwrap());
    assert!(largest.x > space.x + 300.0, "{space:?} {largest:?}");
    assert!(place(&a, CLEAN).is_none_or(|c| c.y > largest.y + 100.0));
}

#[test]
fn a_screen_with_nothing_to_arrange_has_no_button() {
    let mut a = app();
    let _ = a.update(Message::Navigate(prune_app::screen::Screen::Settings));
    assert!(!labels(&a, Role::Button).contains(&"Edit layout".to_owned()));
}

fn applications() -> App {
    prune_app::render::applications_app(&Options::default())
}

#[test]
fn a_column_is_hidden_or_moved_in_the_applications_table() {
    let mut a = applications();
    let at = |a: &App, said: &str| place(a, said).map(|at| at.x);
    assert!(at(&a, "Size").unwrap() < at(&a, "Company").unwrap());
    send(&mut a, Msg::Show(Part::Columns, "type"));
    assert_eq!(at(&a, "Type"), None);
    for _ in 0..5 {
        send(&mut a, Msg::Shift(Part::Columns, "company", -1));
    }
    assert!(at(&a, "Company").unwrap() < at(&a, "Size").unwrap());
    // The name column is never one of them.
    send(&mut a, Msg::Arrange);
    assert!(!labels(&a, Role::Button).contains(&"Move up: Application".to_owned()));
    assert!(labels(&a, Role::Button).contains(&"Move up: Company".to_owned()));
}

#[test]
fn a_screen_reader_is_read_only_the_columns_that_show() {
    let mut a = applications();
    let read = |a: &App| {
        let nodes = prune_app::access::tree(&a.access_snapshot()).nodes;
        nodes.iter().filter_map(|(_, n)| n.description().map(str::to_owned)).collect::<Vec<_>>().join("\n")
    };
    assert!(read(&a).contains("Company: "));
    send(&mut a, Msg::Show(Part::Columns, "company"));
    assert!(!read(&a).contains("Company: "));
}

fn startup() -> App {
    prune_app::render::startup_app(prune_app::startup::fixture::Shot::Listed, &Options::default())
}

#[test]
fn a_column_is_hidden_or_moved_on_startup() {
    let mut a = startup();
    let at = |a: &App, said: &str| place(a, said).map(|at| at.x);
    assert!(at(&a, "Launch path").unwrap() < at(&a, "Publisher").unwrap());
    send(&mut a, Msg::Show(Part::Columns, "command"));
    assert_eq!(at(&a, "Launch path"), None);
    send(&mut a, Msg::Show(Part::Columns, "command"));
    for _ in 0..3 {
        send(&mut a, Msg::Shift(Part::Columns, "status", -1));
    }
    assert!(at(&a, "Status").unwrap() < at(&a, "Launch path").unwrap());
    send(&mut a, Msg::Arrange);
    assert!(!labels(&a, Role::Button).contains(&"Move up: Startup name".to_owned()));
    assert!(labels(&a, Role::Button).contains(&"Move up: Publisher".to_owned()));
}

fn deep_clean() -> App {
    prune_app::render::deep_clean_app(prune_app::deep_clean::fixture::Shot::Scanned, &Options::default())
}

/// The names of the group lines in the editor, top to bottom.
fn groups_listed(a: &App) -> Vec<String> {
    let moves = labels(a, Role::Button);
    moves.iter().filter_map(|l| l.strip_prefix("Move up: ").map(str::to_owned)).collect()
}

#[test]
fn a_group_moves_on_deep_clean_and_cannot_be_hidden() {
    let mut a = deep_clean();
    send(&mut a, Msg::Arrange);
    let before = groups_listed(&a);
    let (first, second) = (before[0].clone(), before[1].clone());
    send(&mut a, Msg::ShiftGroup(1, -1));
    assert_eq!(&groups_listed(&a)[..2], &[second.clone(), first.clone()]);
    send(&mut a, Msg::Arrange);
    let y = |a: &App, said: &str| place(a, said).map(|at| at.y);
    assert!(y(&a, &second).unwrap() < y(&a, &first).unwrap());
    // No switch: what is ticked in a group would still be cleaned. The only
    // checkbox with its name is the tree's own.
    let ticks = |a: &App| labels(a, Role::CheckBox).iter().filter(|l| **l == second).count();
    let closed = ticks(&a);
    send(&mut a, Msg::Arrange);
    assert_eq!(ticks(&a), closed);
    send(&mut a, Msg::Reset);
    assert_eq!(groups_listed(&a), before);
}

#[test]
fn a_group_moves_on_startup() {
    let mut a = startup();
    send(&mut a, Msg::Arrange);
    let columns = 4;
    let groups = |a: &App| groups_listed(a)[columns..].to_vec();
    let before = groups(&a);
    send(&mut a, Msg::ShiftGroup(1, -1));
    assert_eq!(&groups(&a)[..2], &[before[1].clone(), before[0].clone()]);
}

fn disk_map() -> App {
    prune_app::render::disk_map_app(prune_app::disk_map::fixture::Shot::Scanned, &Options::default())
}

#[test]
fn a_disk_map_panel_is_hidden_moved_and_sized() {
    let mut a = disk_map();
    let y = |a: &App, said: &str| place(a, said).map(|at| at.y);
    let types = "By file type";
    assert!(y(&a, types).is_some());
    send(&mut a, Msg::Show(Part::Cards, "types"));
    assert_eq!(y(&a, types), None);
    send(&mut a, Msg::Arrange);
    let radios = labels(&a, Role::RadioButton);
    for wanted in ["Folder list: Small", "Folder list: Large", "Map: Small", "Map: Large"] {
        assert!(radios.contains(&wanted.to_owned()), "{wanted} in {radios:?}");
    }
    assert!(!radios.contains(&"By file type: Small".to_owned()));
    send(&mut a, Msg::Size("map", Sizing::Large));
    send(&mut a, Msg::Reset);
    assert!(y(&a, types).is_some());
}

#[test]
fn a_column_is_hidden_or_moved_on_the_disk_map() {
    let mut a = disk_map();
    let x = |a: &App, said: &str| place(a, said).map(|at| at.x);
    assert!(x(&a, "Size").unwrap() < x(&a, "Modified").unwrap());
    send(&mut a, Msg::Show(Part::Columns, "items"));
    assert_eq!(x(&a, "Items"), None);
    for _ in 0..6 {
        send(&mut a, Msg::Shift(Part::Columns, "modified", -1));
    }
    assert!(x(&a, "Modified").unwrap() < x(&a, "Size").unwrap());
}

#[test]
fn the_editor_floats_over_the_page_and_moves_nothing() {
    let mut a = app();
    // The card's own heading comes before anything the editor lists.
    let before = places(&a, SPACE);
    assert_eq!(before.len(), 1);
    send(&mut a, Msg::Arrange);
    let after = places(&a, SPACE);
    assert!(after.contains(&before[0]), "the heading stays put: {before:?} {after:?}");
    assert_eq!(after.len(), 2, "and the editor names the card: {after:?}");
}
