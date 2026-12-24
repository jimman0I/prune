//! 3.x's `Toggle`: a track and a thumb that slides across it. Like
//! [`crate::soft`]'s button it moves only when something changes, and with
//! Windows' "Animation effects" off (or low power mode on) it jumps.
use std::time::{Duration, Instant};

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::{Background, Border, Color, Element, Event, Length, Rectangle, Size, mouse, window};

use crate::soft::{FADE, mix};
use crate::theme::Palette;

pub const WIDTH: f32 = 40.0;
pub const HEIGHT: f32 = 24.0;
const THUMB: f32 = 20.0;
const EDGE: f32 = (HEIGHT - THUMB) / 2.0;
/// 3.x's `disabled:opacity-40`.
const DIM: f32 = 0.4;

pub struct Switch<M> {
    on: bool,
    press: Option<M>,
    palette: &'static Palette,
    instant: Option<bool>,
}

#[derive(Debug, Clone, Copy)]
struct State {
    /// How far across the thumb is, 0 to 1.
    across: f32,
    down: bool,
    last: Option<Instant>,
}

/// `press` is what turning it sends; `None` leaves it dim.
pub fn switch<'a, M: Clone + 'a>(on: bool, press: Option<M>, palette: &'static Palette) -> Element<'a, M> {
    Element::new(Switch::new(on, press, palette))
}

impl<M> Switch<M> {
    pub fn new(on: bool, press: Option<M>, palette: &'static Palette) -> Switch<M> {
        Switch { on, press, palette, instant: None }
    }

    /// Whether it jumps, for tests; otherwise as Windows and Prune are set.
    pub fn instant(self, instant: bool) -> Switch<M> {
        Switch { instant: Some(instant), ..self }
    }
}

/// Where the thumb is now (for tests).
pub fn across(tree: &Tree) -> f32 {
    tree.state.downcast_ref::<State>().across
}

impl<M: Clone, Theme, Renderer: iced::advanced::Renderer> Widget<M, Theme, Renderer> for Switch<M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State { across: f32::from(u8::from(self.on)), down: false, last: None })
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(WIDTH), Length::Fixed(HEIGHT))
    }

    fn layout(&mut self, _tree: &mut Tree, _renderer: &Renderer, _limits: &layout::Limits) -> layout::Node {
        // Never squeezed by the words beside it.
        layout::Node::new(Size::new(WIDTH, HEIGHT))
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        let over = self.press.is_some() && cursor.is_over(layout.bounds());
        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if over => {
                state.down = true;
                shell.capture_event();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if state.down => {
                state.down = false;
                if over && let Some(message) = self.press.clone() {
                    shell.publish(message);
                }
                shell.capture_event();
            }
            _ => {}
        }
        let to = f32::from(u8::from(self.on));
        if state.across == to {
            state.last = None;
            return;
        }
        if self.instant.unwrap_or_else(crate::motion::reduced_motion) {
            state.across = to;
            shell.request_redraw();
            return;
        }
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            // The first frame after a change only sets the clock.
            let dt = state.last.map_or(Duration::ZERO, |last| now.saturating_duration_since(last));
            state.last = Some(*now);
            let by = dt.as_secs_f32() / FADE.as_secs_f32();
            state.across = if to > state.across { (state.across + by).min(to) } else { (state.across - by).max(to) };
        }
        if state.across != to {
            shell.request_redraw();
        }
    }

    fn mouse_interaction(
        &self,
        _tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _viewport: &Rectangle,
        _renderer: &Renderer,
    ) -> mouse::Interaction {
        if self.press.is_some() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        _theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _viewport: &Rectangle,
    ) {
        let t = tree.state.downcast_ref::<State>().across;
        // It leaves quickly and arrives softly.
        let t = 1.0 - (1.0 - t) * (1.0 - t);
        let p = self.palette;
        let seen = |c: Color| if self.press.is_some() { c } else { c.scale_alpha(DIM) };
        let bounds = layout.bounds();
        let track = Quad {
            bounds,
            border: Border {
                color: seen(mix(p.control_border, p.accent_primary, t)),
                width: 1.0,
                radius: (HEIGHT / 2.0).into(),
            },
            ..Quad::default()
        };
        renderer.fill_quad(track, Background::Color(seen(mix(p.surface_strong, p.accent_primary, t))));
        let thumb = Rectangle {
            x: bounds.x + EDGE + t * (WIDTH - THUMB - 2.0 * EDGE),
            y: bounds.y + EDGE,
            width: THUMB,
            height: THUMB,
        };
        let thumb = Quad {
            bounds: thumb,
            border: Border { color: seen(p.control_border), width: 0.5, radius: (THUMB / 2.0).into() },
            ..Quad::default()
        };
        renderer.fill_quad(thumb, Background::Color(seen(Color::WHITE)));
    }
}
