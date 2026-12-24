//! The ring round a drive's score (3.x `HealthGauge`): it fills once, as the
//! details open, and is still from then on.
use std::time::{Duration, Instant};

use iced::advanced::layout::{self, Layout};
use iced::advanced::svg::{Handle, Renderer as _, Svg};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget, renderer};
use iced::{Color, Element, Event, Length, Rectangle, Size, mouse, window};

use crate::breath::FRAME;
use crate::motion::{CubicBezier, reduced_motion};

pub const SIZE: f32 = 140.0;
const RADIUS: f32 = 54.0;
const FILL: Duration = Duration::from_millis(900);
/// 3.x's `--ease-out-expo`.
const EASE: CubicBezier = CubicBezier(0.16, 1.0, 0.3, 1.0);

struct Ring {
    track: Color,
    ink: Color,
    /// 0 to 1.
    share: f32,
}

/// `share` of the ring in `ink`, the rest in `track`.
pub fn ring<'a, M: 'a>(share: f32, ink: Color, track: Color) -> Element<'a, M> {
    Element::new(Ring { track, ink, share: share.clamp(0.0, 1.0) })
}

#[derive(Default)]
struct State {
    start: Option<Instant>,
    /// How much of the way it has filled; `None` before the first frame, which a
    /// picture drawn without a window never has: that one is full.
    filled: Option<f32>,
}

fn paint(c: Color) -> String {
    let [r, g, b, _] = c.into_rgba8();
    format!("#{r:02x}{g:02x}{b:02x}\" stroke-opacity=\"{:.3}", c.a)
}

/// The picture of the ring, `share` of it filled from the top.
pub fn picture(share: f32, ink: Color, track: Color) -> String {
    let round = std::f32::consts::TAU * RADIUS;
    let circle = |color: Color, more: &str| {
        format!(
            r##"<circle cx="70" cy="70" r="{RADIUS}" fill="none" stroke-width="10" stroke="{}"{more}/>"##,
            paint(color)
        )
    };
    // A round end on nothing would still be a dot.
    let filled = if share > 0.0 {
        let dash = format!(
            r##" stroke-linecap="round" stroke-dasharray="{:.2} {round:.2}" transform="rotate(-90 70 70)""##,
            round * share
        );
        circle(ink, &dash)
    } else {
        String::new()
    };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="140" height="140" viewBox="0 0 140 140">{}{filled}</svg>"##,
        circle(track, "")
    )
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Ring {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State::default())
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(SIZE), Length::Fixed(SIZE))
    }

    fn layout(&mut self, _: &mut Tree, _: &iced::Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, SIZE, SIZE)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        _layout: Layout<'_>,
        _cursor: mouse::Cursor,
        _renderer: &iced::Renderer,
        _clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        _viewport: &Rectangle,
    ) {
        let Event::Window(window::Event::RedrawRequested(now)) = event else { return };
        let state = tree.state.downcast_mut::<State>();
        if state.filled == Some(1.0) {
            return;
        }
        let start = *state.start.get_or_insert(*now);
        let through = now.saturating_duration_since(start).as_secs_f32() / FILL.as_secs_f32();
        let filled = if through >= 1.0 || reduced_motion() { 1.0 } else { EASE.ease(through) };
        state.filled = Some(filled);
        if filled < 1.0 {
            shell.request_redraw_at(*now + FRAME);
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _theme: &iced::Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        _cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let Some(clip) = bounds.intersection(viewport) else { return };
        let filled = tree.state.downcast_ref::<State>().filled.unwrap_or(1.0);
        let picture = picture(self.share * filled, self.ink, self.track);
        renderer.draw_svg(Svg::new(Handle::from_memory(picture.into_bytes())), bounds, clip);
    }
}
