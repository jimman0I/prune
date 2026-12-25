//! The screen's small motions, each asking for frames only while it has
//! something to show: a result arriving (3.x `log-line-in`: 200 ms, up 3 px and
//! in), and the wash of colour across the row being read or cleaned
//! (`row-processing`), and the ring that turns while something runs. With Windows' "Animation effects" off, all of them stand still.
use std::time::{Duration, Instant};

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::svg::{Handle, Renderer as _, Svg};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::gradient::Linear;
use iced::{Background, Border, Color, Element, Event, Gradient, Length, Rectangle, Size, Vector, mouse, window};

use crate::breath::FRAME;
use crate::motion::CubicBezier;

/// How long an arrival takes.
pub const ARRIVAL: Duration = Duration::from_millis(200);
/// How far below its place it starts.
const RISE: f32 = 3.0;
/// 3.x's `--ease-out-expo`.
const EXPO: CubicBezier = CubicBezier(0.16, 1.0, 0.3, 1.0);
/// One pass of the wash.
pub const PASS: Duration = Duration::from_millis(1500);
const EASE_IN_OUT: CubicBezier = CubicBezier(0.42, 0.0, 0.58, 1.0);
/// The wash is 55% of the row wide.
const WASH: f32 = 0.55;

/// How far along an arrival is, 0 to 1.
pub fn arrived(elapsed: Duration) -> f32 {
    EXPO.ease((elapsed.as_secs_f32() / ARRIVAL.as_secs_f32()).min(1.0))
}

/// Where the wash's left edge is, as a share of the row (CSS's
/// `background-position` from -60% to 160%, which counts the free width).
pub fn wash_left(elapsed: Duration) -> f32 {
    let through = EASE_IN_OUT.ease((elapsed.as_secs_f32() / PASS.as_secs_f32()).fract());
    (-0.6 + 2.2 * through) * (1.0 - WASH)
}

/// The part of the wash that is over the row, and how strong it is at that
/// part's two ends: `(left, right, at left, at right)`, in shares of the row.
pub fn wash_over(left: f32) -> Option<(f32, f32, f32, f32)> {
    let (from, to) = (left.max(0.0), (left + WASH).min(1.0));
    let strength = |x: f32| (1.0 - ((x - left) / WASH - 0.5).abs() * 2.0).clamp(0.0, 1.0);
    (to > from).then(|| (from, to, strength(from), strength(to)))
}

#[derive(Debug, Clone, Copy, Default)]
struct Clock {
    start: Option<Instant>,
    now: Option<Instant>,
    still: bool,
}

impl Clock {
    fn tick(&mut self, now: Instant) {
        if self.start.is_none() {
            self.start = Some(now);
            self.still = crate::motion::reduced_motion();
        }
        self.now = Some(now);
    }
    /// `None` before the first frame and where nothing may move.
    fn elapsed(&self) -> Option<Duration> {
        if self.still { None } else { Some(self.now?.saturating_duration_since(self.start?)) }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Arrive(Color),
    Wash(Color),
}

/// One child, with a motion of its own.
struct Moving<'a, M> {
    content: Element<'a, M>,
    kind: Kind,
}

/// `content` fading in as it first appears. Its text must have no colour of its
/// own: it is drawn in `ink`.
pub fn arrive<'a, M: 'a>(content: impl Into<Element<'a, M>>, ink: Color) -> Element<'a, M> {
    Element::new(Moving { content: content.into(), kind: Kind::Arrive(ink) })
}

/// `content` with the wash passing behind it.
pub fn wash<'a, M: 'a>(content: impl Into<Element<'a, M>>, colour: Color) -> Element<'a, M> {
    Element::new(Moving { content: content.into(), kind: Kind::Wash(colour) })
}

/// A ring with a quarter missing, once round a second (3.x `animate-spin`).
pub fn spinner<'a, M: 'a>(size: f32, colour: Color) -> Element<'a, M> {
    Element::new(Spinner { size, colour })
}

const RING: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="4"><path d="M19.07 4.93 A10 10 0 1 1 4.93 4.93"/></svg>"##;

struct Spinner {
    size: f32,
    colour: Color,
}

struct SpinClock(Clock);

impl<M> Widget<M, iced::Theme, iced::Renderer> for Spinner {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<SpinClock>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(SpinClock(Clock::default()))
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fixed(self.size), Length::Fixed(self.size))
    }

    fn layout(&mut self, _: &mut Tree, _: &iced::Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, self.size, self.size)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &iced::Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let clock = &mut tree.state.downcast_mut::<SpinClock>().0;
            clock.tick(*now);
            if !clock.still && layout.bounds().intersects(viewport) {
                shell.request_redraw_at(*now + FRAME);
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _: &iced::Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let elapsed = tree.state.downcast_ref::<SpinClock>().0.elapsed();
        let turn = elapsed.map_or(0.0, |e| e.as_secs_f32().fract()) * std::f32::consts::TAU;
        let ring = Svg::new(Handle::from_memory(RING.as_bytes())).color(self.colour).rotation(turn);
        renderer.draw_svg(ring, layout.bounds(), layout.bounds());
    }
}

/// The sliding segment is 35% of its bar wide (3.x `scan-indeterminate`).
const SEGMENT: f32 = 0.35;

/// Where the segment's visible part starts and ends, in shares of the bar. It
/// goes from just outside the left end to just past the right one.
pub fn segment(elapsed: Duration) -> (f32, f32) {
    let through = EASE_IN_OUT.ease((elapsed.as_secs_f32() / PASS.as_secs_f32()).fract());
    let left = SEGMENT * (-1.0 + 3.9 * through);
    (left.clamp(0.0, 1.0), (left + SEGMENT).clamp(0.0, 1.0))
}

/// A bar across the room there is, for work that has no measured progress: a
/// segment slides along it. Where nothing may move the whole bar is faintly
/// filled, since a segment standing still would read as a share done.
pub fn slide<'a, M: 'a>(height: f32, track: Color, colour: Color) -> Element<'a, M> {
    Element::new(Slide { height, track, colour })
}

struct Slide {
    height: f32,
    track: Color,
    colour: Color,
}

struct SlideClock(Clock);

impl<M> Widget<M, iced::Theme, iced::Renderer> for Slide {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<SlideClock>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(SlideClock(Clock::default()))
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(self.height))
    }

    fn layout(&mut self, _: &mut Tree, _: &iced::Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, Length::Fill, self.height)
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &iced::Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            let clock = &mut tree.state.downcast_mut::<SlideClock>().0;
            clock.tick(*now);
            if !clock.still && layout.bounds().intersects(viewport) {
                shell.request_redraw_at(*now + FRAME);
            }
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        _: &iced::Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        _: &Rectangle,
    ) {
        let bounds = layout.bounds();
        let border = Border { radius: (self.height / 2.0).into(), ..Border::default() };
        renderer.fill_quad(Quad { bounds, border, ..Quad::default() }, Background::Color(self.track));
        let faint = Color { a: self.colour.a * 0.35, ..self.colour };
        let clock = tree.state.downcast_ref::<SlideClock>().0;
        let (from, to, colour) = match clock.elapsed() {
            Some(elapsed) => {
                let (from, to) = segment(elapsed);
                (from, to, self.colour)
            }
            None => (0.0, 1.0, faint),
        };
        if to > from {
            let part = Rectangle { x: bounds.x + from * bounds.width, width: (to - from) * bounds.width, ..bounds };
            renderer.fill_quad(Quad { bounds: part, border, ..Quad::default() }, Background::Color(colour));
        }
    }
}

struct ArriveClock(Clock);
struct WashClock(Clock);

impl<M> Moving<'_, M> {
    fn clock(&self, tree: &Tree) -> Clock {
        match self.kind {
            Kind::Arrive(_) => tree.state.downcast_ref::<ArriveClock>().0,
            Kind::Wash(_) => tree.state.downcast_ref::<WashClock>().0,
        }
    }
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Moving<'_, M> {
    fn tag(&self) -> tree::Tag {
        // Two tags, so a row that changes from one to the other starts afresh.
        match self.kind {
            Kind::Arrive(_) => tree::Tag::of::<ArriveClock>(),
            Kind::Wash(_) => tree::Tag::of::<WashClock>(),
        }
    }

    fn state(&self) -> tree::State {
        match self.kind {
            Kind::Arrive(_) => tree::State::new(ArriveClock(Clock::default())),
            Kind::Wash(_) => tree::State::new(WashClock(Clock::default())),
        }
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
        let child = self.content.as_widget_mut().layout(&mut tree.children[0], renderer, limits);
        layout::Node::with_children(child.size(), vec![child])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &iced::Renderer, op: &mut dyn Operation) {
        let inner = layout.children().next().expect("one child");
        self.content.as_widget_mut().operate(&mut tree.children[0], inner, renderer, op);
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        if let Event::Window(window::Event::RedrawRequested(now)) = event {
            match self.kind {
                Kind::Arrive(_) => {
                    let clock = &mut tree.state.downcast_mut::<ArriveClock>().0;
                    // Once in place it asks for nothing more.
                    if clock.start.is_none() || clock.elapsed().is_some_and(|e| e < ARRIVAL) {
                        clock.tick(*now);
                        if clock.elapsed().is_some_and(|e| e < ARRIVAL) {
                            shell.request_redraw();
                        }
                    }
                }
                Kind::Wash(_) => {
                    let clock = &mut tree.state.downcast_mut::<WashClock>().0;
                    clock.tick(*now);
                    // A row scrolled out of sight keeps nothing awake.
                    if !clock.still && layout.bounds().intersects(viewport) {
                        shell.request_redraw_at(*now + FRAME);
                    }
                }
            }
        }
        let inner = layout.children().next().expect("one child");
        self.content.as_widget_mut().update(
            &mut tree.children[0],
            event,
            inner,
            cursor,
            renderer,
            clipboard,
            shell,
            viewport,
        );
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let inner = layout.children().next().expect("one child");
        self.content.as_widget().mouse_interaction(&tree.children[0], inner, cursor, viewport, renderer)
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
        let inner = layout.children().next().expect("one child");
        let elapsed = self.clock(tree).elapsed();
        match self.kind {
            Kind::Arrive(ink) => {
                let through = elapsed.map_or(1.0, arrived);
                let style = renderer::Style { text_color: Color { a: ink.a * through, ..ink } };
                renderer.with_translation(Vector::new(0.0, RISE * (1.0 - through)), |renderer| {
                    self.content.as_widget().draw(&tree.children[0], renderer, theme, &style, inner, cursor, viewport);
                });
            }
            Kind::Wash(colour) => {
                let bounds = layout.bounds();
                if let Some((from, to, a, b)) = elapsed.and_then(|e| wash_over(wash_left(e))) {
                    let left = elapsed.map_or(0.0, wash_left);
                    let at = |strength: f32| Color { a: colour.a * strength, ..colour };
                    // In order: iced puts a stop in another's place, not before it.
                    let mut band = Linear::new(std::f32::consts::FRAC_PI_2).add_stop(0.0, at(a));
                    let peak = (left + WASH / 2.0 - from) / (to - from);
                    if peak > 0.0 && peak < 1.0 {
                        band = band.add_stop(peak, at(1.0));
                    }
                    band = band.add_stop(1.0, at(b));
                    renderer.fill_quad(
                        Quad {
                            bounds: Rectangle {
                                x: bounds.x + from * bounds.width,
                                width: (to - from) * bounds.width,
                                ..bounds
                            },
                            ..Quad::default()
                        },
                        Background::Gradient(Gradient::Linear(band)),
                    );
                }
                self.content.as_widget().draw(&tree.children[0], renderer, theme, style, inner, cursor, viewport);
            }
        }
    }
}
