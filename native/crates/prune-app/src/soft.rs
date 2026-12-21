//! Prune's button: it fades between its states and sinks a little when pressed.
//!
//! 3.x's buttons carry Tailwind's `transition-colors` (150 ms) and a press that
//! scales to 0.97. iced's own `button` switches style the instant its status
//! changes, so Prune draws its own: the widget keeps three numbers (how
//! hovered, how selected, how pressed) and moves each toward where the pointer
//! and the app say it should be. Colours are blended from those numbers on
//! every frame it draws.
//!
//! Motion happens only when something changes, and only for as long as it takes:
//! a frame is asked for while a number is still moving, never at rest, so an
//! idle window costs nothing. With Windows' "Animation effects" off, every
//! change jumps to its end.
//!
//! The wrapped content must not colour its own text: the button hands it the
//! blended ink.
use std::time::{Duration, Instant};

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::{
    Background, Border, Color, Element, Event, Length, Padding, Rectangle, Size, Transformation, mouse, window,
};

/// 3.x's `transition-colors`.
pub const FADE: Duration = Duration::from_millis(150);
/// How long the press takes to sink and to come back.
pub const SINK: Duration = Duration::from_millis(100);
/// The size at the bottom of a press.
pub const PRESSED_SCALE: f32 = 0.97;

/// What a button looks like in one state.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    pub fill: Color,
    pub border: Color,
    pub ink: Color,
}

/// Every state's face. A button with no `selected` face never changes with
/// the selection.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    pub rest: Face,
    pub hover: Face,
    pub press: Face,
    pub selected: Option<Face>,
    pub border_width: f32,
    pub radius: f32,
}

/// One number moving toward a target.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Amount {
    value: f32,
    to: f32,
}

impl Amount {
    fn at(v: f32) -> Self {
        Amount { value: v, to: v }
    }
    fn moving(&self) -> bool {
        self.value != self.to
    }
    /// Retargets; with `instant` it is there at once.
    fn aim(&mut self, to: f32, instant: bool) {
        self.to = to;
        if instant {
            self.value = to;
        }
    }
    /// Moves by `dt` of a transition that takes `over`.
    fn step(&mut self, dt: Duration, over: Duration) {
        let by = dt.as_secs_f32() / over.as_secs_f32();
        self.value = if self.to > self.value { (self.value + by).min(self.to) } else { (self.value - by).max(self.to) };
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct State {
    hover: Amount,
    selected: Amount,
    press: Amount,
    /// The mouse button went down on it and has not come up.
    down: bool,
    over: bool,
    /// The previous frame, once one has been drawn since the last change.
    last: Option<Instant>,
}

impl State {
    fn moving(&self) -> bool {
        self.hover.moving() || self.selected.moving() || self.press.moving()
    }
}

/// How far each of a button's three movements has gone, 0 to 1.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Amounts {
    pub hover: f32,
    pub selected: f32,
    pub press: f32,
}

/// Where a button's movements are now (for tests).
pub fn amounts(tree: &Tree) -> Amounts {
    let s = tree.state.downcast_ref::<State>();
    Amounts { hover: s.hover.value, selected: s.selected.value, press: s.press.value }
}

pub struct SoftButton<'a, M, Theme = iced::Theme, Renderer = iced::Renderer> {
    content: Element<'a, M, Theme, Renderer>,
    on_press: Option<M>,
    look: Look,
    selected: bool,
    padding: Padding,
    /// Overrides Windows' "Animation effects" setting (tests, and a caller
    /// that already knows).
    instant: Option<bool>,
}

impl<'a, M, Theme, Renderer> SoftButton<'a, M, Theme, Renderer> {
    pub fn new(content: impl Into<Element<'a, M, Theme, Renderer>>, look: Look) -> Self {
        SoftButton {
            content: content.into(),
            on_press: None,
            look,
            selected: false,
            padding: Padding::ZERO,
            instant: None,
        }
    }

    pub fn on_press(mut self, message: M) -> Self {
        self.on_press = Some(message);
        self
    }

    pub fn on_press_maybe(mut self, message: Option<M>) -> Self {
        self.on_press = message;
        self
    }

    pub fn padding(mut self, padding: impl Into<Padding>) -> Self {
        self.padding = padding.into();
        self
    }

    /// Every change lands at once (`true`), or moves (`false`), whatever the
    /// system setting says.
    pub fn reduced_motion(mut self, reduced: bool) -> Self {
        self.instant = Some(reduced);
        self
    }

    /// Whether it is the chosen one of a group (fades to its `selected` face).
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

/// A colour part-way from `a` to `b`. A transparent end takes the other end's
/// hue, so a fade from nothing to a fill does not pass through black.
pub fn mix(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    let (from, to) = if a.a == 0.0 {
        (Color { a: 0.0, ..b }, b)
    } else if b.a == 0.0 {
        (a, Color { a: 0.0, ..a })
    } else {
        (a, b)
    };
    Color {
        r: from.r + (to.r - from.r) * t,
        g: from.g + (to.g - from.g) * t,
        b: from.b + (to.b - from.b) * t,
        a: from.a + (to.a - from.a) * t,
    }
}

fn blend_face(a: Face, b: Face, t: f32) -> Face {
    Face { fill: mix(a.fill, b.fill, t), border: mix(a.border, b.border, t), ink: mix(a.ink, b.ink, t) }
}

/// The face for these amounts: rest, toward selected, then toward hover (only
/// as far as it is not selected: a chosen chip does not change under the
/// pointer), then toward pressed (likewise: it only sinks).
pub fn face_for(look: &Look, hover: f32, selected: f32, press: f32) -> Face {
    let base = match look.selected {
        Some(chosen) => blend_face(look.rest, chosen, selected),
        None => look.rest,
    };
    let hovered = blend_face(base, look.hover, hover * (1.0 - selected));
    blend_face(hovered, look.press, press * (1.0 - selected))
}

impl<'a, M, Theme, Renderer> Widget<M, Theme, Renderer> for SoftButton<'a, M, Theme, Renderer>
where
    M: Clone,
    Renderer: iced::advanced::Renderer,
{
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State {
            hover: Amount::at(0.0),
            selected: Amount::at(if self.selected { 1.0 } else { 0.0 }),
            press: Amount::at(0.0),
            down: false,
            over: false,
            last: None,
        })
    }

    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }

    fn size(&self) -> Size<Length> {
        // The content decides, but a button never asks to fill its parent.
        let content = self.content.as_widget().size();
        let tame = |l: Length| if l == Length::Fill { Length::Shrink } else { l };
        Size { width: tame(content.width), height: tame(content.height) }
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        layout::padded(limits, Length::Shrink, Length::Shrink, self.padding, |limits| {
            self.content.as_widget_mut().layout(&mut tree.children[0], renderer, limits)
        })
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
        let enabled = self.on_press.is_some();
        let over = enabled && cursor.is_over(layout.bounds());
        let instant = self.instant.unwrap_or_else(crate::motion::reduced_motion);

        // The selection the app set may have changed since the last event.
        let want = if self.selected { 1.0 } else { 0.0 };
        if state.selected.to != want {
            state.selected.aim(want, instant);
            state.last = None;
            shell.request_redraw();
        }

        match event {
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) if over => {
                state.down = true;
                state.press.aim(1.0, instant);
                state.last = None;
                shell.capture_event();
                shell.request_redraw();
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) if state.down => {
                state.down = false;
                state.press.aim(0.0, instant);
                state.last = None;
                if over && let Some(message) = self.on_press.clone() {
                    shell.publish(message);
                }
                shell.capture_event();
                shell.request_redraw();
            }
            _ => {}
        }

        if state.over != over {
            state.over = over;
            state.hover.aim(if over { 1.0 } else { 0.0 }, instant);
            state.last = None;
            shell.request_redraw();
        }
        // A button that stopped being enabled lets go.
        if !enabled && (state.down || state.hover.to != 0.0) {
            state.down = false;
            state.hover.aim(0.0, instant);
            state.press.aim(0.0, instant);
            state.last = None;
            shell.request_redraw();
        }

        if let Event::Window(window::Event::RedrawRequested(now)) = event
            && state.moving()
        {
            // The first frame after a change only sets the clock.
            let dt = state.last.map_or(Duration::ZERO, |last| now.saturating_duration_since(last));
            state.last = Some(*now);
            state.hover.step(dt, FADE);
            state.selected.step(dt, FADE);
            state.press.step(dt, SINK);
            if state.moving() {
                shell.request_redraw();
            } else {
                state.last = None;
            }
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
        if self.on_press.is_some() && cursor.is_over(layout.bounds()) {
            mouse::Interaction::Pointer
        } else {
            mouse::Interaction::default()
        }
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        _style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let bounds = layout.bounds();
        let face = face_for(&self.look, state.hover.value, state.selected.value, state.press.value);
        let scale = 1.0 - (1.0 - PRESSED_SCALE) * state.press.value;
        let centre = bounds.center();
        let draw_all = |renderer: &mut Renderer| {
            renderer.fill_quad(
                Quad {
                    bounds,
                    border: Border {
                        color: face.border,
                        width: self.look.border_width,
                        radius: self.look.radius.into(),
                    },
                    ..Quad::default()
                },
                Background::Color(face.fill),
            );
            if let Some(child) = layout.children().next() {
                self.content.as_widget().draw(
                    &tree.children[0],
                    renderer,
                    theme,
                    &renderer::Style { text_color: face.ink },
                    child,
                    cursor,
                    viewport,
                );
            }
        };
        if scale < 1.0 {
            let about_centre = Transformation::translate(centre.x, centre.y)
                * Transformation::scale(scale)
                * Transformation::translate(-centre.x, -centre.y);
            renderer.with_transformation(about_centre, draw_all);
        } else {
            draw_all(renderer);
        }
    }
}

impl<'a, M, Theme, Renderer> From<SoftButton<'a, M, Theme, Renderer>> for Element<'a, M, Theme, Renderer>
where
    M: Clone + 'a,
    Theme: 'a,
    Renderer: iced::advanced::Renderer + 'a,
{
    fn from(button: SoftButton<'a, M, Theme, Renderer>) -> Self {
        Element::new(button)
    }
}
