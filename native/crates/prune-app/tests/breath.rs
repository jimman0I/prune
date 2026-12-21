//! The skeleton's breathing (3.x `skeleton-settle`): the curve, and the frames
//! the bars ask for while it runs.

use std::time::{Duration, Instant};

use iced::advanced::layout::{Layout, Limits};
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, clipboard};
use iced::{Color, Element, Event, Rectangle, Size, mouse, window};

use prune_app::breath::{self, FRAME, LOW, PERIOD, opacity, row_delay};

const MS: fn(u64) -> Duration = Duration::from_millis;

#[test]
fn the_breath_goes_low_high_low_over_1800_ms() {
    let none = Duration::ZERO;
    assert!((opacity(none, none) - LOW).abs() < 1e-5, "starts low");
    assert!((opacity(MS(900), none) - 1.0).abs() < 1e-5, "full at half time");
    assert!((opacity(PERIOD, none) - LOW).abs() < 1e-4, "low again at the end");
    // And again the next breath.
    assert!((opacity(PERIOD + MS(900), none) - 1.0).abs() < 1e-4);
}

#[test]
fn it_is_always_between_low_and_full_and_eases_rather_than_ramps() {
    let mut last = LOW;
    for ms in (0..=900).step_by(25) {
        let o = opacity(MS(ms), Duration::ZERO);
        assert!((LOW..=1.0).contains(&o), "{ms} ms: {o}");
        assert!(o >= last - 1e-6, "rising to the peak");
        last = o;
    }
    // An ease-in-out curve is below a straight line early on.
    let quarter = opacity(MS(225), Duration::ZERO);
    assert!(quarter < LOW + (1.0 - LOW) * 0.5, "{quarter}");
}

#[test]
fn a_row_stands_at_full_opacity_until_its_turn_then_follows_the_first() {
    assert_eq!(row_delay(0), Duration::ZERO);
    assert_eq!(row_delay(3), MS(135));
    assert_eq!(row_delay(8), MS(360));
    assert_eq!(row_delay(9), MS(360), "capped at the ninth: later would look broken, not late");
    assert_eq!(row_delay(40), MS(360));
    assert_eq!(opacity(MS(100), row_delay(4)), 1.0, "its delay has not passed");
    assert!((opacity(row_delay(4), row_delay(4)) - LOW).abs() < 1e-5);
    // Staggered: at one moment the rows are at different points.
    assert_ne!(opacity(MS(300), row_delay(0)), opacity(MS(300), row_delay(5)));
}

fn rig() -> (Element<'static, u8>, Tree, iced_tiny_skia::Renderer, iced::advanced::layout::Node) {
    let renderer = iced_tiny_skia::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
    let mut element: Element<'static, u8> = breath::bar(80.0, 9.0, Color::BLACK, Color::WHITE, Duration::ZERO);
    let mut tree = Tree::new(element.as_widget());
    let node = element.as_widget_mut().layout(&mut tree, &renderer, &Limits::new(Size::ZERO, Size::new(300.0, 100.0)));
    (element, tree, renderer, node)
}

fn frame(
    element: &mut Element<'static, u8>,
    tree: &mut Tree,
    renderer: &iced_tiny_skia::Renderer,
    node: &iced::advanced::layout::Node,
    at: Instant,
) -> window::RedrawRequest {
    let mut messages = Vec::new();
    let mut shell = Shell::new(&mut messages);
    element.as_widget_mut().update(
        tree,
        &Event::Window(window::Event::RedrawRequested(at)),
        Layout::new(node),
        mouse::Cursor::Unavailable,
        renderer,
        &mut clipboard::Null,
        &mut shell,
        &Rectangle::with_size(Size::new(300.0, 100.0)),
    );
    shell.redraw_request()
}

#[test]
fn it_asks_for_its_next_frame_33_ms_on_not_at_the_display_rate() {
    if prune_app::motion::reduced_motion() {
        return; // this machine has animation effects off: covered by the still test
    }
    let (mut element, mut tree, renderer, node) = rig();
    let t0 = Instant::now();
    let request = frame(&mut element, &mut tree, &renderer, &node, t0);
    assert_eq!(request, window::RedrawRequest::At(t0 + FRAME));
    let t1 = t0 + MS(40);
    assert_eq!(frame(&mut element, &mut tree, &renderer, &node, t1), window::RedrawRequest::At(t1 + FRAME));
}

#[test]
fn a_widget_that_gets_no_frame_asks_for_none() {
    let (mut element, mut tree, renderer, node) = rig();
    let mut messages: Vec<u8> = Vec::new();
    let mut shell = Shell::new(&mut messages);
    element.as_widget_mut().update(
        &mut tree,
        &Event::Mouse(mouse::Event::CursorMoved { position: iced::Point::ORIGIN }),
        Layout::new(&node),
        mouse::Cursor::Unavailable,
        &renderer,
        &mut clipboard::Null,
        &mut shell,
        &Rectangle::with_size(Size::new(300.0, 100.0)),
    );
    assert_eq!(shell.redraw_request(), window::RedrawRequest::Wait, "it never keeps the window awake by itself");
}
