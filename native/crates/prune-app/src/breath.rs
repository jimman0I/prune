//! The loading skeleton's breathing (3.x `skeleton-settle`).
//!
//! Each bar's opacity goes 0.55, 1, 0.55 over 1.8 s on an ease-in-out curve,
//! each row starting a little after the one above it (45 ms apiece, the ninth
//! row on) so the block reads as a list settling, not one rectangle pulsing.
//!
//! Only the bars of a skeleton are this widget, and a skeleton is only on
//! screen while a list loads, so the animation costs nothing the moment the
//! table arrives. While it runs it asks for a frame every 33 ms (30 a second)
//! rather than at the display's rate. With Windows' "Animation effects" off the
//! bars are drawn still, at full opacity.
use std::time::{Duration, Instant};

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::gradient::Linear;
use iced::{Background, Border, Color, Element, Event, Gradient, Length, Rectangle, Size, mouse, window};

use crate::motion::CubicBezier;

/// One breath, in and out.
pub const PERIOD: Duration = Duration::from_millis(1800);
/// The frame interval while it runs.
pub const FRAME: Duration = Duration::from_millis(33);
/// The dimmest the bars get.
pub const LOW: f32 = 0.55;
/// `cubic-bezier(0.4, 0, 0.6, 1)`, applied to each half of the breath.
const EASE: CubicBezier = CubicBezier(0.4, 0.0, 0.6, 1.0);
/// Rows are staggered 45 ms apiece, up to the ninth.
pub const STAGGER: Duration = Duration::from_millis(45);

/// The delay of row `row`.
pub fn row_delay(row: usize) -> Duration {
    STAGGER * row.min(8) as u32
}

/// The opacity `elapsed` after the animation began, for a bar that waits
/// `delay` first. Until its delay has passed a bar stands at full opacity, as
/// a CSS animation with a delay does.
pub fn opacity(elapsed: Duration, delay: Duration) -> f32 {
    let Some(running) = elapsed.checked_sub(delay) else {
        return 1.0;
    };
    let through = (running.as_secs_f32() / PERIOD.as_secs_f32()).fract();
    // Keyframes 0% and 100% are LOW, 50% is 1.
    let half = if through < 0.5 { through * 2.0 } else { (1.0 - through) * 2.0 };
    LOW + (1.0 - LOW) * EASE.ease(half)
}

#[derive(Debug, Clone, Copy)]
struct State {
    /// When the first frame was drawn.
    start: Option<Instant>,
    now: Option<Instant>,
    /// Windows' "Animation effects" is off: no breathing. Read once.
    still: bool,
}

pub struct Breath {
    width: f32,
    height: f32,
    edge: Color,
    middle: Color,
    delay: Duration,
}

/// A skeleton bar: a pill filled `edge`, `middle`, `edge` that breathes after `delay`.
pub fn bar<'a, M: 'a>(width: f32, height: f32, edge: Color, middle: Color, delay: Duration) -> Element<'a, M> {
    Element::new(Breath { width, height, edge, middle, delay })
}

impl<M, Theme, Renderer> Widget<M, Theme, Renderer> for Breath
where
    Renderer: iced::advanced::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State { start: None, now: None, still: false })
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.width), Length::Fixed(self.height))
    }

    fn layout(&mut self, _tree: &mut Tree, _renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, self.width, self.height)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let state = tree.state.downcast_mut::<State>();
            if state.start.is_none() {
                state.start = Some(*now);
                state.still = crate::motion::reduced_motion();
            }
            state.now = Some(*now);
            if !state.still {
                shell.request_redraw_at(*now + FRAME);
            }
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
        let state = tree.state.downcast_ref::<State>();
        let alpha = match (state.start, state.now) {
            (Some(start), Some(now)) if !state.still => opacity(now.saturating_duration_since(start), self.delay),
            _ => 1.0,
        };
        let fade = |c: Color| Color { a: c.a * alpha, ..c };
        let gradient = Linear::new(std::f32::consts::FRAC_PI_2)
            .add_stop(0.0, fade(self.edge))
            .add_stop(0.5, fade(self.middle))
            .add_stop(1.0, fade(self.edge));
        renderer.fill_quad(
            Quad {
                bounds: layout.bounds(),
                border: Border { radius: (self.height / 2.0).into(), ..Border::default() },
                ..Quad::default()
            },
            Background::Gradient(Gradient::Linear(gradient)),
        );
    }
}
