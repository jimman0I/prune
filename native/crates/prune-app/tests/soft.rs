//! Prune's button (3.x's `transition-colors` and its 0.97 press): the blends,
//! and the widget driven with real events and frames.

use std::time::{Duration, Instant};

use iced::advanced::layout::{Layout, Limits};
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, clipboard, renderer};
use iced::{Color, Element, Event, Point, Rectangle, Size, mouse, window};
use iced_tiny_skia::window::compositor::screenshot;

use prune_app::soft::{Face, Look, SoftButton, amounts, face_for, mix};

const RED: Color = Color { r: 1.0, g: 0.0, b: 0.0, a: 1.0 };
const BLUE: Color = Color { r: 0.0, g: 0.0, b: 1.0, a: 1.0 };
const WHITE: Color = Color::WHITE;
const BLACK: Color = Color::BLACK;

fn face(fill: Color) -> Face {
    Face { fill, border: Color::TRANSPARENT, ink: BLACK }
}

fn look(selected: Option<Face>) -> Look {
    Look {
        rest: face(Color::TRANSPARENT),
        hover: face(RED),
        press: face(BLUE),
        selected,
        border_width: 0.0,
        radius: 0.0,
    }
}

// ----------------------------------------------------------------- the blends

#[test]
fn a_fade_from_nothing_keeps_the_target_hue() {
    // Through black, half-way from "transparent" to red would be dark red at
    // half opacity; it must be red at half opacity.
    let half = mix(Color::TRANSPARENT, RED, 0.5);
    assert_eq!((half.r, half.g, half.b), (1.0, 0.0, 0.0));
    assert!((half.a - 0.5).abs() < 1e-6);
    let back = mix(RED, Color::TRANSPARENT, 0.5);
    assert_eq!((back.r, back.g, back.b), (1.0, 0.0, 0.0));
    assert_eq!(mix(RED, BLUE, 0.0), RED);
    assert_eq!(mix(RED, BLUE, 1.0), BLUE);
    assert_eq!(mix(RED, BLUE, 7.0), BLUE, "clamped");
}

#[test]
fn the_face_follows_the_amounts() {
    let l = look(None);
    assert_eq!(face_for(&l, 0.0, 0.0, 0.0).fill.a, 0.0, "invisible at rest");
    assert_eq!(face_for(&l, 1.0, 0.0, 0.0).fill, RED);
    assert_eq!(face_for(&l, 1.0, 0.0, 1.0).fill, BLUE);
    let mid = face_for(&l, 0.5, 0.0, 0.0).fill;
    assert!(mid.a > 0.0 && mid.a < 1.0);
}

#[test]
fn a_chosen_chip_does_not_change_under_the_pointer_or_a_press() {
    let l = look(Some(face(WHITE)));
    assert_eq!(face_for(&l, 0.0, 1.0, 0.0).fill, WHITE);
    assert_eq!(face_for(&l, 1.0, 1.0, 0.0).fill, WHITE, "hover");
    assert_eq!(face_for(&l, 1.0, 1.0, 1.0).fill, WHITE, "press");
    // Half-way to chosen is half-way between the two.
    let mid = face_for(&l, 0.0, 0.5, 0.0).fill;
    assert!(mid.a > 0.4 && mid.a < 0.6);
}

// ------------------------------------------------------------- the widget

struct Rig {
    element: Element<'static, u8>,
    tree: Tree,
    renderer: iced_tiny_skia::Renderer,
    node: iced::advanced::layout::Node,
    messages: Vec<u8>,
    now: Instant,
    clipboard: clipboard::Null,
}

impl Rig {
    fn new(button: SoftButton<'static, u8>) -> Rig {
        let renderer = iced_tiny_skia::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let mut element: Element<'static, u8> = button.into();
        let mut tree = Tree::new(element.as_widget());
        let node =
            element.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, Size::new(300.0, 200.0)));
        Rig { element, tree, renderer, node, messages: Vec::new(), now: Instant::now(), clipboard: clipboard::Null }
    }

    fn bounds(&self) -> Rectangle {
        Layout::new(&self.node).bounds()
    }

    fn centre(&self) -> Point {
        self.bounds().center()
    }

    /// Delivers `event` with the pointer at `at`; whether a frame was asked for.
    fn send(&mut self, event: Event, at: Option<Point>) -> bool {
        let cursor = at.map_or(mouse::Cursor::Unavailable, mouse::Cursor::Available);
        let bounds = self.bounds();
        let mut shell = Shell::new(&mut self.messages);
        self.element.as_widget_mut().update(
            &mut self.tree,
            &event,
            Layout::new(&self.node),
            cursor,
            &self.renderer,
            &mut self.clipboard,
            &mut shell,
            &bounds,
        );
        !matches!(shell.redraw_request(), window::RedrawRequest::Wait)
    }

    /// A frame `after` later than the last one.
    fn frame(&mut self, after: Duration, at: Option<Point>) -> bool {
        self.now += after;
        let now = self.now;
        self.send(Event::Window(window::Event::RedrawRequested(now)), at)
    }

    fn mouse(&mut self, event: mouse::Event, at: Point) -> bool {
        self.send(Event::Mouse(event), Some(at))
    }

    fn down(&mut self, at: Point) -> bool {
        self.mouse(mouse::Event::ButtonPressed(mouse::Button::Left), at)
    }

    fn up(&mut self, at: Point) -> bool {
        self.mouse(mouse::Event::ButtonReleased(mouse::Button::Left), at)
    }

    /// The pixel at (`x`, `y`) of the button drawn as it is now, on white.
    fn pixel(&mut self, x: u32, y: u32) -> [u8; 4] {
        use iced::advanced::graphics::Viewport;
        let logical = Size::new(300.0, 200.0);
        let viewport = Viewport::with_physical_size(Size::new(300, 200), 1.0);
        let mut ui = iced_tiny_skia::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
        let style = renderer::Style { text_color: BLACK };
        self.element.as_widget().draw(
            &self.tree,
            &mut ui,
            &iced::Theme::Dark,
            &style,
            Layout::new(&self.node),
            mouse::Cursor::Unavailable,
            &Rectangle::with_size(logical),
        );
        let rgba = screenshot(&mut ui, &viewport, WHITE);
        let i = ((y * 300 + x) * 4) as usize;
        [rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]]
    }
}

fn button() -> SoftButton<'static, u8> {
    SoftButton::new(iced::widget::space().width(100).height(40), look(None)).on_press(7)
}

const SECOND_FRAME: Duration = Duration::from_millis(16);

#[test]
fn hovering_fades_in_over_about_150_ms_and_asks_for_frames_only_while_moving() {
    let mut r = Rig::new(button().reduced_motion(false));
    let at = r.centre();
    // Nothing is asked for at rest.
    assert!(!r.frame(SECOND_FRAME, None));
    assert_eq!(amounts(&r.tree).hover, 0.0);
    // The pointer arrives: a frame is asked for, and nothing has moved yet.
    assert!(r.mouse(mouse::Event::CursorMoved { position: at }, at));
    assert_eq!(amounts(&r.tree).hover, 0.0);
    // The first frame only starts the clock.
    assert!(r.frame(SECOND_FRAME, Some(at)));
    assert_eq!(amounts(&r.tree).hover, 0.0);
    // 75 ms in: about half-way.
    assert!(r.frame(Duration::from_millis(75), Some(at)));
    let half = amounts(&r.tree).hover;
    assert!((0.4..=0.6).contains(&half), "{half}");
    // Well past 150 ms: there, and no more frames are wanted.
    assert!(!r.frame(Duration::from_millis(200), Some(at)));
    assert_eq!(amounts(&r.tree).hover, 1.0);
    assert!(!r.frame(SECOND_FRAME, Some(at)), "idle again");
}

#[test]
fn leaving_fades_back_out() {
    let mut r = Rig::new(button().reduced_motion(false));
    let at = r.centre();
    r.mouse(mouse::Event::CursorMoved { position: at }, at);
    r.frame(SECOND_FRAME, Some(at));
    r.frame(Duration::from_millis(300), Some(at));
    assert_eq!(amounts(&r.tree).hover, 1.0);
    let away = Point::new(250.0, 150.0);
    assert!(r.mouse(mouse::Event::CursorMoved { position: away }, away));
    r.frame(SECOND_FRAME, Some(away));
    r.frame(Duration::from_millis(75), Some(away));
    let part = amounts(&r.tree).hover;
    assert!((0.4..=0.6).contains(&part), "{part}");
    r.frame(Duration::from_millis(300), Some(away));
    assert_eq!(amounts(&r.tree).hover, 0.0);
}

#[test]
fn reduced_motion_lands_every_change_at_once_without_a_frame() {
    let mut r = Rig::new(button().reduced_motion(true));
    let at = r.centre();
    r.mouse(mouse::Event::CursorMoved { position: at }, at);
    assert_eq!(amounts(&r.tree).hover, 1.0);
    r.down(at);
    assert_eq!(amounts(&r.tree).press, 1.0);
    r.up(at);
    assert_eq!(amounts(&r.tree).press, 0.0);
    assert!(!r.frame(SECOND_FRAME, Some(at)), "nothing is moving");
}

#[test]
fn a_press_that_ends_over_the_button_publishes_once() {
    let mut r = Rig::new(button().reduced_motion(true));
    let at = r.centre();
    r.mouse(mouse::Event::CursorMoved { position: at }, at);
    r.down(at);
    assert!(r.messages.is_empty(), "a press is not yet a click");
    r.up(at);
    assert_eq!(r.messages, vec![7]);
    // Releasing again publishes nothing.
    r.up(at);
    assert_eq!(r.messages, vec![7]);
}

#[test]
fn a_press_let_go_elsewhere_is_not_a_click() {
    let mut r = Rig::new(button().reduced_motion(true));
    let at = r.centre();
    r.down(at);
    let away = Point::new(250.0, 150.0);
    r.mouse(mouse::Event::CursorMoved { position: away }, away);
    r.up(away);
    assert!(r.messages.is_empty());
    assert_eq!(amounts(&r.tree).press, 0.0, "and it comes back up");
}

#[test]
fn a_press_that_began_elsewhere_is_not_a_click() {
    let mut r = Rig::new(button().reduced_motion(true));
    let away = Point::new(250.0, 150.0);
    r.down(away);
    let at = r.centre();
    r.mouse(mouse::Event::CursorMoved { position: at }, at);
    r.up(at);
    assert!(r.messages.is_empty());
}

#[test]
fn a_button_with_nothing_to_do_does_not_react() {
    let mut r =
        Rig::new(SoftButton::new(iced::widget::space().width(100).height(40), look(None)).reduced_motion(false));
    let at = r.centre();
    assert!(!r.mouse(mouse::Event::CursorMoved { position: at }, at));
    assert!(!r.down(at));
    assert_eq!(amounts(&r.tree).hover, 0.0);
    assert_eq!(amounts(&r.tree).press, 0.0);
    r.up(at);
    assert!(r.messages.is_empty());
}

#[test]
fn pressing_scales_the_drawing_to_97_percent_about_its_centre() {
    let mut r = Rig::new(
        SoftButton::new(iced::widget::space().width(100).height(40), look(None)).on_press(1).reduced_motion(true),
    );
    let b = r.bounds();
    let (left, mid) = (b.x as u32, (b.y + b.height / 2.0) as u32);
    let at = r.centre();
    // At rest the transparent button shows the white behind it; hovered it is
    // red up to its very edge.
    r.mouse(mouse::Event::CursorMoved { position: at }, at);
    assert_eq!(r.pixel(left, mid), [255, 0, 0, 255], "hovered: red to the edge");
    // Pressed: the fill is blue and the edge has moved in by 1.5 px, so the
    // outermost column is the white behind it again.
    r.down(at);
    assert_eq!(r.pixel(left, mid), [255, 255, 255, 255], "pressed: shrunk off the edge pixel");
    assert_eq!(r.pixel(left + 3, mid), [0, 0, 255, 255], "pressed: blue inside");
    r.up(at);
    assert_eq!(r.pixel(left, mid), [255, 0, 0, 255], "back to full size");
}

#[test]
fn a_selection_made_by_the_app_fades_in_by_itself() {
    let chosen = look(Some(face(WHITE)));
    let mut r = Rig::new(
        SoftButton::new(iced::widget::space().width(100).height(40), chosen).on_press(1).reduced_motion(false),
    );
    // The app rebuilds the button chosen: the tree keeps the old state.
    let again: Element<'static, u8> = SoftButton::new(iced::widget::space().width(100).height(40), chosen)
        .on_press(1)
        .selected(true)
        .reduced_motion(false)
        .into();
    again.as_widget().diff(&mut r.tree);
    r.element = again;
    assert_eq!(amounts(&r.tree).selected, 0.0);
    assert!(r.frame(SECOND_FRAME, None), "the change is noticed and a frame asked for");
    r.frame(Duration::from_millis(75), None);
    let part = amounts(&r.tree).selected;
    assert!((0.4..=0.6).contains(&part), "{part}");
    r.frame(Duration::from_millis(300), None);
    assert_eq!(amounts(&r.tree).selected, 1.0);
}

#[test]
fn a_button_that_starts_chosen_does_not_fade_in() {
    let r = Rig::new(
        SoftButton::new(iced::widget::space().width(100).height(40), look(Some(face(WHITE))))
            .on_press(1)
            .selected(true),
    );
    assert_eq!(amounts(&r.tree).selected, 1.0);
}
