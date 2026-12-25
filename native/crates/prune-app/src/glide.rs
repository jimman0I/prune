//! The wheel as 3.x has it: a notch glides its way there instead of jumping,
//! about 100 px for Windows' usual three lines.
//!
//! iced's scrollables move the moment a wheel event reaches them. This stands
//! at the root, keeps a notch to itself and hands it on in parts, one a frame,
//! so every list glides and none knows about it. Frames are asked for only
//! while something is left to hand on. With Windows' "Animation effects" off, a
//! notch goes on whole.

use std::time::{Duration, Instant};

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Size, Vector, keyboard, mouse, window};

/// What one line of a notch is worth: Chromium's 100 px for three.
const PER_LINE: f32 = 100.0 / 3.0;
/// What is left shrinks to a third in this long.
const PACE: Duration = Duration::from_millis(40);
/// How long the frame before the first is taken to have been.
const FIRST: Duration = Duration::from_millis(8);

/// How the wheel is handed on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wheel {
    Glides,
    /// At once, but as far.
    Jumps,
    /// Untouched: a text field counts in lines, not in pixels.
    Raw,
}

pub struct Glide<'a, Message> {
    content: Element<'a, Message>,
    wheel: Wheel,
}

pub fn glide<'a, Message>(content: impl Into<Element<'a, Message>>, wheel: Wheel) -> Glide<'a, Message> {
    Glide { content: content.into(), wheel }
}

#[derive(Debug, Default)]
struct State {
    left: Vector,
    last: Option<Instant>,
    modifiers: keyboard::Modifiers,
}

impl State {
    fn moving(&self) -> bool {
        self.left != Vector::ZERO
    }

    /// The part of what is left that this frame moves: whole pixels, so text
    /// and icons stay in step.
    fn step(&mut self, now: Instant) -> Vector {
        let since = self.last.map_or(FIRST, |last| now.saturating_duration_since(last));
        self.last = Some(now);
        let share = 1.0 - (-since.as_secs_f32() / PACE.as_secs_f32()).exp();
        let part = |left: f32| {
            let part = (left * share).round();
            if part == 0.0 { left.clamp(-1.0, 1.0) } else { part }
        };
        let step = Vector::new(part(self.left.x), part(self.left.y));
        self.left -= step;
        step
    }
}

/// How many lines Windows is set to scroll by a notch; `None` is a whole page.
#[cfg(windows)]
fn lines_per_notch() -> Option<u32> {
    use windows::Win32::UI::WindowsAndMessaging::{
        SPI_GETWHEELSCROLLLINES, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SystemParametersInfoW,
    };
    let mut lines = 3u32;
    // SAFETY: `lines` is a UINT, which this action writes.
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWHEELSCROLLLINES,
            0,
            Some((&raw mut lines).cast()),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    if ok.is_err() { Some(3) } else { Some(lines).filter(|&l| l != u32::MAX) }
}

#[cfg(not(windows))]
fn lines_per_notch() -> Option<u32> {
    Some(3)
}

/// How far `notches` go, over a window `height` px high.
fn distance(notches: f32, lines: Option<u32>, height: f32) -> f32 {
    (notches * lines.map_or(height * 0.875, |lines| lines as f32 * PER_LINE)).round()
}

impl<Message> Widget<Message, iced::Theme, iced::Renderer> for Glide<'_, Message> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &iced::Renderer, limits: &layout::Limits) -> layout::Node {
        self.content.as_widget_mut().layout(&mut tree.children[0], renderer, limits)
    }

    fn operate(
        &mut self,
        tree: &mut Tree,
        layout: Layout<'_>,
        renderer: &iced::Renderer,
        operation: &mut dyn Operation,
    ) {
        self.content.as_widget_mut().operate(&mut tree.children[0], layout, renderer, operation);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, Message>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let content = &mut self.content;
        let mut send = |event: &Event, shell: &mut Shell<'_, Message>| {
            content.as_widget_mut().update(
                &mut tree.children[0],
                event,
                layout,
                cursor,
                renderer,
                clipboard,
                shell,
                viewport,
            );
        };
        let wheel = |by: Vector| {
            let delta = mouse::ScrollDelta::Pixels { x: by.x, y: by.y };
            Event::Mouse(mouse::Event::WheelScrolled { delta })
        };
        match event {
            // Ctrl and the wheel is the zoom.
            Event::Mouse(mouse::Event::WheelScrolled { delta: mouse::ScrollDelta::Lines { x, y } })
                if self.wheel != Wheel::Raw && !state.modifiers.control() =>
            {
                let lines = lines_per_notch();
                let by = |notches: f32| distance(notches, lines, viewport.height);
                let by =
                    if state.modifiers.shift() { Vector::new(by(*y), by(*x)) } else { Vector::new(by(*x), by(*y)) };
                if self.wheel == Wheel::Jumps {
                    state.left = Vector::ZERO;
                    return send(&wheel(by), shell);
                }
                if !state.moving() {
                    state.last = None;
                }
                // Turning back does not wait for the way there to end.
                let add = |left: f32, by: f32| if left * by < 0.0 { by } else { left + by };
                state.left = Vector::new(add(state.left.x, by.x), add(state.left.y, by.y));
                shell.request_redraw();
            }
            Event::Window(window::Event::RedrawRequested(now)) => {
                if state.moving() {
                    // The same frame can be told of twice.
                    if state.last != Some(*now) {
                        let step = wheel(state.step(*now));
                        let mut messages = Vec::new();
                        // One of its own: the wheel being taken must not make
                        // the frame look taken.
                        let mut own = Shell::new(&mut messages);
                        send(&step, &mut own);
                        if own.is_layout_invalid() {
                            shell.invalidate_layout();
                        }
                        if own.are_widgets_invalid() {
                            shell.invalidate_widgets();
                        }
                        messages.into_iter().for_each(|message| shell.publish(message));
                    }
                    if state.moving() {
                        shell.request_redraw();
                    }
                }
                send(event, shell);
            }
            _ => {
                match event {
                    Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => state.modifiers = *modifiers,
                    // What is pressed stays where it is.
                    Event::Mouse(mouse::Event::ButtonPressed(_)) => state.left = Vector::ZERO,
                    _ => {}
                }
                send(event, shell);
            }
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        self.content.as_widget().mouse_interaction(&tree.children[0], layout, cursor, viewport, renderer)
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        self.content.as_widget().draw(&tree.children[0], renderer, theme, style, layout, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, Message, iced::Theme, iced::Renderer>> {
        self.content.as_widget_mut().overlay(&mut tree.children[0], layout, renderer, viewport, translation)
    }
}

impl<'a, Message: 'a> From<Glide<'a, Message>> for Element<'a, Message> {
    fn from(glide: Glide<'a, Message>) -> Self {
        Element::new(glide)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The parts a distance is handed on in, a frame every `every`.
    fn parts(left: f32, every: Duration) -> Vec<f32> {
        let mut state = State { left: Vector::new(0.0, left), ..State::default() };
        let mut now = Instant::now();
        let mut parts = Vec::new();
        while state.moving() {
            parts.push(state.step(now).y);
            now += every;
        }
        parts
    }

    #[test]
    fn a_notch_arrives_whole_and_soon_whatever_the_screen_refreshes_at() {
        for hz in [30, 60, 144, 180, 240] {
            let every = Duration::from_secs(1) / hz;
            let parts = parts(-100.0, every);
            assert_eq!(parts.iter().sum::<f32>(), -100.0, "{hz} Hz");
            assert!(parts.iter().all(|p| p.fract() == 0.0 && *p < 0.0), "{hz} Hz: {parts:?}");
            assert!(parts.len() > 3, "{hz} Hz: a jump, {parts:?}");
            assert!(every * parts.len() as u32 <= Duration::from_millis(300), "{hz} Hz: {} frames", parts.len());
        }
    }

    #[test]
    fn a_notch_is_as_far_as_windows_says() {
        assert_eq!(distance(-1.0, Some(3), 800.0), -100.0);
        assert_eq!(distance(1.0, Some(6), 800.0), 200.0);
        assert_eq!(distance(1.0, None, 800.0), 700.0);
        // A touchpad's small part of one.
        assert_eq!(distance(0.1, Some(3), 800.0), 10.0);
        assert_eq!(distance(1.0, Some(0), 800.0), 0.0);
    }
}
