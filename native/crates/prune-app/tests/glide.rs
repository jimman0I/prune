//! The wheel over a real list: it glides, ends where a notch goes, and rests.
use std::time::{Duration, Instant};

use iced::advanced::{clipboard, renderer};
use iced::widget::{column, scrollable, space};
use iced::{Element, Event, Length, Pixels, Point, Size, keyboard, mouse, window};
use iced_runtime::user_interface::{Cache, State, UserInterface};
use prune_app::deep_clean::parts;
use prune_app::glide::{Wheel, glide};
use prune_app::theme;

struct List {
    wheel: Wheel,
    cache: Option<Cache>,
    renderer: iced_tiny_skia::Renderer,
    now: Instant,
    at: (f32, f32),
}

impl List {
    fn new(wheel: Wheel) -> Self {
        List {
            wheel,
            cache: Some(Cache::new()),
            renderer: iced_tiny_skia::Renderer::new(iced::Font::DEFAULT, Pixels(16.0)),
            now: Instant::now(),
            at: (0.0, 0.0),
        }
    }

    /// Events, and whether another frame is asked for.
    fn tell(&mut self, events: &[Event]) -> bool {
        let long = column![space().width(Length::Fill).height(4000.0)];
        let list = parts::scroll(long, theme::palette(true)).height(400.0).on_scroll(|v: scrollable::Viewport| {
            let at = v.absolute_offset();
            (at.x, at.y)
        });
        let view: Element<'_, (f32, f32)> = glide(list, self.wheel).into();
        let cache = self.cache.take().expect("the last one left it");
        let mut ui = UserInterface::build(view, Size::new(300.0, 400.0), cache, &mut self.renderer);
        let cursor = mouse::Cursor::Available(Point::new(100.0, 100.0));
        let mut said = Vec::new();
        let (state, _) = ui.update(events, cursor, &mut self.renderer, &mut clipboard::Null, &mut said);
        ui.draw(&mut self.renderer, &iced::Theme::Dark, &renderer::Style::default(), cursor);
        self.cache = Some(ui.into_cache());
        self.at = said.last().copied().unwrap_or(self.at);
        matches!(state, State::Updated { redraw_request: window::RedrawRequest::NextFrame, .. })
    }

    fn notch(&mut self, y: f32) -> bool {
        let delta = mouse::ScrollDelta::Lines { x: 0.0, y };
        self.tell(&[Event::Mouse(mouse::Event::WheelScrolled { delta })])
    }

    fn frame(&mut self) -> bool {
        self.now += Duration::from_millis(6);
        self.tell(&[Event::Window(window::Event::RedrawRequested(self.now))])
    }

    /// Where the list is on each frame until none is asked for.
    fn rest(&mut self) -> Vec<f32> {
        let mut seen = Vec::new();
        while self.frame() {
            seen.push(self.at.1);
            assert!(seen.len() < 200, "it never rests");
        }
        seen.push(self.at.1);
        seen
    }
}

/// What a notch comes to on this PC, which its owner may have set.
fn notch() -> f32 {
    let mut list = List::new(Wheel::Jumps);
    list.notch(-1.0);
    list.at.1
}

#[test]
fn a_notch_glides_there_and_then_no_frame_is_asked_for() {
    let whole = notch();
    let mut list = List::new(Wheel::Glides);
    list.frame();
    assert!(!list.frame(), "at rest it asks for nothing");
    assert!(list.notch(-1.0), "a notch asks for a frame");
    assert_eq!(list.at.1, 0.0, "and moves on that frame, not before");
    let seen = list.rest();
    assert_eq!(seen.last(), Some(&whole));
    assert!(seen.windows(2).all(|w| w[0] <= w[1]), "one way only: {seen:?}");
    assert!(seen[0] > 0.0 && seen[0] < whole / 2.0, "the first frame moves, and is no jump: {seen:?}");
    assert!(!list.frame());
}

#[test]
fn notches_add_up_and_turning_back_is_at_once() {
    let whole = notch();
    let mut list = List::new(Wheel::Glides);
    for _ in 0..3 {
        list.notch(-1.0);
    }
    assert_eq!(list.rest().last(), Some(&(whole * 3.0)));
    list.notch(-1.0);
    list.frame();
    let turned = list.at.1;
    list.notch(1.0);
    list.frame();
    assert!(list.at.1 < turned, "it went on down after the wheel turned up");
}

#[test]
fn without_animation_a_notch_is_there_at_once() {
    let mut list = List::new(Wheel::Jumps);
    list.notch(-1.0);
    assert!(list.at.1 > 0.0);
    list.frame();
    assert!(!list.frame());
}

#[test]
fn a_press_stops_it_where_it_is() {
    let mut list = List::new(Wheel::Glides);
    list.notch(-1.0);
    list.frame();
    let there = list.at.1;
    list.tell(&[Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left))]);
    list.rest();
    assert_eq!(list.at.1, there);
}

#[test]
fn ctrl_and_the_wheel_do_not_glide() {
    let mut list = List::new(Wheel::Glides);
    list.tell(&[Event::Keyboard(keyboard::Event::ModifiersChanged(keyboard::Modifiers::CTRL))]);
    list.notch(-1.0);
    let at = list.at.1;
    list.rest();
    assert_eq!(list.at.1, at, "nothing was kept to hand on");
}
