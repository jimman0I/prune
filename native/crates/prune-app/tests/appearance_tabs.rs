//! The side bar on Settings › Appearance: the list of tabs, and moving,
//! hiding and dragging them.

use accesskit::Role;
use iced::advanced::layout::{Layout, Limits};
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Shell, clipboard};
use iced::{Event, Font, Pixels, Point, Rectangle, Size, mouse};
use prune_app::app::{App, Message};
use prune_app::render::{Options, settings_app};
use prune_app::screen::Screen;
use prune_app::settings::Msg;
use prune_app::settings::blocks::{Block, TabLine};
use prune_app::settings::fixture::Shot;
use serde_json::json;

fn app() -> App {
    settings_app(Shot::Appearance, &Options::default())
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Settings(msg));
}

/// The tabs in the bar, then the ones out of it.
fn lists(app: &App) -> [Vec<TabLine>; 2] {
    let panels = prune_app::settings::tabs::panels(app.settings_page(), &app.settings_ctx());
    let (mut shown, mut out) = (Vec::new(), Vec::new());
    for (_, block) in panels.into_iter().flat_map(|p| p.0) {
        if let Block::Tabs(lines) = block {
            for line in lines {
                if line.on { shown.push(line) } else { out.push(line) }
            }
        }
    }
    [shown, out]
}

fn line(app: &App, screen: Screen) -> TabLine {
    lists(app).into_iter().flatten().find(|l| l.screen == screen).expect("a line")
}

fn shown(app: &App) -> Vec<Screen> {
    lists(app)[0].iter().map(|l| l.screen).collect()
}

#[test]
fn the_list_is_the_side_bar_without_settings_and_the_rest_comes_after() {
    let a = app();
    let mut bar = a.bar().listed();
    assert_eq!(bar.pop(), Some(Screen::Settings));
    assert_eq!(shown(&a), bar);
    let out: Vec<Screen> = lists(&a)[1].iter().map(|l| l.screen).collect();
    assert!(out.contains(&Screen::Games) && !out.contains(&Screen::Settings), "{out:?}");
    assert!(lists(&a)[1].iter().all(|l| l.moves.is_none()), "nothing to move out of the bar");
}

#[test]
fn move_up_and_move_down_move_the_tab_and_the_ends_do_not_go_further() {
    let mut a = app();
    let [(_, up), (_, down)] = line(&a, Screen::Dashboard).moves.expect("moves");
    assert!(up.is_none(), "already first");
    send(&mut a, down.expect("down"));
    assert_eq!(shown(&a)[..2], [Screen::DiskMap, Screen::Dashboard]);
    assert_eq!(a.bar().first(), Screen::DiskMap);
    let last = *shown(&a).last().unwrap();
    assert!(line(&a, last).moves.unwrap()[1].1.is_none());
}

#[test]
fn the_switch_hides_a_tab_and_adds_or_removes_a_feature() {
    let mut a = app();
    let flip = line(&a, Screen::DiskMap).flip;
    send(&mut a, flip);
    assert!(!shown(&a).contains(&Screen::DiskMap));
    assert_eq!(a.settings().rest.get("tabsHidden"), Some(&json!(["diskmap"])));
    let flip = line(&a, Screen::DiskMap).flip;
    send(&mut a, flip);
    assert!(shown(&a).contains(&Screen::DiskMap));

    // A feature has the one switch More features has.
    let flip = line(&a, Screen::Games).flip;
    send(&mut a, flip);
    assert!(shown(&a).contains(&Screen::Games));
    assert_eq!(a.settings().rest.get("moduleGames"), Some(&json!(true)));
}

#[test]
fn a_dragged_tab_goes_where_it_is_taken_until_it_is_let_go() {
    let mut a = app();
    send(&mut a, Msg::TabGrab(Screen::DeepClean));
    assert!(line(&a, Screen::DeepClean).held);
    send(&mut a, Msg::TabOver(Screen::DiskMap));
    assert_eq!(shown(&a)[..3], [Screen::Dashboard, Screen::DeepClean, Screen::DiskMap]);
    send(&mut a, Msg::TabDrop);
    assert!(!line(&a, Screen::DeepClean).held);
    send(&mut a, Msg::TabOver(Screen::Dashboard));
    assert_eq!(shown(&a)[0], Screen::Dashboard, "nothing is held any more");
}

#[test]
fn the_side_and_the_names_are_picked_here() {
    let mut a = app();
    send(&mut a, Msg::Set("tabSide", json!("right")));
    send(&mut a, Msg::Set("tabNames", json!(true)));
    assert!(a.bar().right && a.bar().names);
}

#[test]
fn a_screen_reader_is_told_each_tab_and_what_can_be_done_with_it() {
    let a = app();
    let nodes = prune_app::access::tree(&a.access_snapshot()).nodes;
    let has = |role: Role, label: &str| nodes.iter().any(|(_, n)| n.role() == role && n.label() == Some(label));
    assert!(has(Role::CheckBox, "Disk Map") || has(Role::Switch, "Disk Map"));
    assert!(has(Role::Button, "Move up: Disk Map"));
    assert!(has(Role::Button, "Move down: Disk Map"));
}

// ------------------------------------------------------- with a real pointer

/// Where each piece of text is in the view.
struct Words(Vec<(String, Rectangle)>);

impl Operation for Words {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
        operate(self);
    }

    fn text(&mut self, _id: Option<&iced::widget::Id>, bounds: Rectangle, text: &str) {
        self.0.push((text.to_owned(), bounds));
    }
}

const WINDOW: Size = Size::new(1200.0, 1900.0);

/// The window as the app draws it, with its widgets' state kept between events.
struct Window {
    app: App,
    tree: Tree,
    renderer: iced_tiny_skia::Renderer,
}

impl Window {
    fn new() -> Window {
        let renderer = iced_tiny_skia::Renderer::new(Font::DEFAULT, Pixels(16.0));
        Window { app: app(), tree: Tree::empty(), renderer }
    }

    /// The grip left of the line that says `name`.
    fn grip(&mut self, name: &str) -> Point {
        let mut element = self.app.view();
        self.tree.diff(element.as_widget());
        let node = element.as_widget_mut().layout(&mut self.tree, &self.renderer, &Limits::new(Size::ZERO, WINDOW));
        let mut words = Words(Vec::new());
        element.as_widget_mut().operate(&mut self.tree, Layout::new(&node), &self.renderer, &mut words);
        // The side bar says the same name, further left.
        let found = words.0.iter().find(|(text, at)| text == name && at.x > 150.0);
        let at = found.unwrap_or_else(|| panic!("no line says {name}")).1;
        Point::new(at.x - 46.0, at.center_y())
    }

    fn mouse(&mut self, at: Point, event: mouse::Event) {
        let mut said = Vec::new();
        {
            let mut element = self.app.view();
            self.tree.diff(element.as_widget());
            let node = element.as_widget_mut().layout(&mut self.tree, &self.renderer, &Limits::new(Size::ZERO, WINDOW));
            element.as_widget_mut().update(
                &mut self.tree,
                &Event::Mouse(event),
                Layout::new(&node),
                mouse::Cursor::Available(at),
                &self.renderer,
                &mut clipboard::Null,
                &mut Shell::new(&mut said),
                &Rectangle::with_size(WINDOW),
            );
        }
        for message in said {
            let _ = self.app.update(message);
        }
    }

    fn to(&mut self, at: Point) {
        self.mouse(at, mouse::Event::CursorMoved { position: at });
    }
}

#[test]
fn a_grip_is_dragged_with_the_mouse() {
    let mut w = Window::new();
    let from = w.grip("Deep Clean");
    let to = w.grip("Disk Map");
    w.to(from);
    w.mouse(from, mouse::Event::ButtonPressed(mouse::Button::Left));
    w.to(Point::new(from.x, from.y - 4.0));
    w.to(to);
    assert_eq!(shown(&w.app)[..3], [Screen::Dashboard, Screen::DeepClean, Screen::DiskMap]);
    w.mouse(to, mouse::Event::ButtonReleased(mouse::Button::Left));
    // Let go: moving on changes nothing.
    let first = w.grip("Dashboard");
    w.to(first);
    assert_eq!(shown(&w.app)[0], Screen::Dashboard);
}
