//! The treemap (3.x `TreemapCell`): what a folder holds, each thing as large as
//! its share. Under the pointer a thing is selected, as its row in the table is;
//! a press opens a folder.
use std::time::{Duration, Instant};

use iced::advanced::image::{Image, Renderer as _};
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::svg::Renderer as _;
use iced::advanced::text::{Renderer as _, Text};
use iced::advanced::widget::{Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::widget::text::{LineHeight, Shaping, Wrapping};
use iced::{
    Background, Border, Color, Element, Event, Length, Pixels, Point, Rectangle, Size, alignment, font, mouse, window,
};
use prune_core::disk::Mark;
use prune_core::disk::colors::{Rgb, ink};
use prune_core::disk::fold::extension_of;
use prune_core::disk::treemap::{Rect, layout as places};
use prune_core::disk::view::What;
use prune_core::i18n::Catalog;

use super::state::{DiskMap, Msg};
use crate::applications::widgets::{IconHandle, over, with_alpha};
use crate::breath::FRAME;
use crate::measure;
use crate::motion::{CubicBezier, reduced_motion};
use crate::render::{Image as Picture, draw_view};
use crate::screen::mono;
use crate::theme::Palette;

pub const HEIGHT: f32 = 420.0;
/// The gap between two things.
const GAP: f32 = 1.5;
const RADIUS: f32 = 3.0;
const ICON: f32 = 16.0;
const LABEL: f32 = 11.0;
/// How much of a thing shows that the search does not match.
const FADED: f32 = 0.22;
/// 3.x's sweep: a thing arrives later the further it is from the top left.
const ARRIVAL: Duration = Duration::from_millis(260);
const LATEST_MS: f32 = 260.0;
const EXPO: CubicBezier = CubicBezier(0.16, 1.0, 0.3, 1.0);

#[derive(Debug, Clone)]
pub struct Cell {
    pub name: String,
    /// `None` for what is no thing of its own.
    pub path: Option<String>,
    pub size: u64,
    pub fill: Color,
    pub ink: Color,
    pub icon: Option<IconHandle>,
    pub opens: bool,
    pub matches: Option<bool>,
    pub selected: bool,
}

pub fn color(c: Rgb) -> Color {
    Color::from_rgb8(c[0], c[1], c[2])
}

/// What the map draws now.
pub fn cells(s: &DiskMap, catalog: &Catalog) -> Vec<Cell> {
    let cell = |row: &prune_core::disk::view::Row| {
        let path = s.path_of(row).filter(|_| row.mark != Mark::Unscanned);
        let fill = s.colors.of_row(row);
        let icon = (row.what == What::File).then(|| s.icons.get(&extension_of(&row.name)?).cloned()).flatten();
        let matches =
            (s.filter.is_active()).then(|| path.as_ref().is_some_and(|path| s.filter.matches(&row.name, path)));
        Cell {
            name: super::words::row_name(row, catalog),
            size: row.size,
            fill: color(fill),
            ink: color(ink(fill)),
            icon,
            opens: s.opens(row),
            matches,
            selected: path.is_some() && path == s.selected,
            path,
        }
    };
    s.cells.iter().map(cell).collect()
}

/// `about` is what the map is of: a new one sweeps in.
pub fn map<'a>(cells: Vec<Cell>, about: String, height: f32, p: &'static Palette) -> Element<'a, Msg> {
    Element::new(Map { cells, about, palette: p, still: false, height })
}

/// The map as an image, twice the size it is drawn at.
pub fn picture(cells: Vec<Cell>, width: f32, p: &'static Palette, dark: bool) -> Picture {
    let map: Element<'_, Msg> =
        Element::new(Map { cells, about: String::new(), palette: p, still: true, height: HEIGHT });
    let size = Size::new((width.max(1.0) * 2.0) as u32, (HEIGHT * 2.0) as u32);
    draw_view(map, p, dark, size, 2.0, &[], None)
}

struct Map {
    cells: Vec<Cell>,
    about: String,
    palette: &'static Palette,
    still: bool,
    height: f32,
}

#[derive(Default)]
struct State {
    rects: Vec<Rect>,
    about: String,
    start: Option<Instant>,
    now: Option<Instant>,
    hover: Option<usize>,
    pressed: Option<usize>,
}

impl State {
    /// How far into the sweep it is; `None` once it is over, or never runs.
    fn elapsed(&self) -> Option<Duration> {
        let elapsed = self.now?.saturating_duration_since(self.start?);
        (elapsed < ARRIVAL + Duration::from_millis(LATEST_MS as u64)).then_some(elapsed)
    }
}

fn arrived(elapsed: Option<Duration>, r: &Rect) -> f32 {
    let Some(elapsed) = elapsed else { return 1.0 };
    let delay = ((r.x + r.y) * 0.22).min(LATEST_MS) / 1000.0;
    EXPO.ease(((elapsed.as_secs_f32() - delay) / ARRIVAL.as_secs_f32()).clamp(0.0, 1.0))
}

impl Map {
    fn at(&self, state: &State, layout: Layout<'_>, cursor: mouse::Cursor) -> Option<usize> {
        let at = cursor.position_in(layout.bounds())?;
        state.rects.iter().position(|r| r.contains(at.x, at.y))
    }
}

impl Widget<Msg, iced::Theme, iced::Renderer> for Map {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<State>()
    }

    fn state(&self) -> tree::State {
        tree::State::new(State { about: self.about.clone(), ..State::default() })
    }

    fn diff(&self, tree: &mut Tree) {
        let state = tree.state.downcast_mut::<State>();
        if state.about != self.about {
            *state = State { about: self.about.clone(), ..State::default() };
        }
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(self.height))
    }

    fn layout(&mut self, tree: &mut Tree, _: &iced::Renderer, limits: &layout::Limits) -> layout::Node {
        let node = layout::atomic(limits, Length::Fill, self.height);
        let sizes: Vec<u64> = self.cells.iter().map(|c| c.size).collect();
        tree.state.downcast_mut::<State>().rects = places(&sizes, node.size().width, node.size().height);
        node
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &iced::Renderer,
        _: &mut dyn Clipboard,
        shell: &mut Shell<'_, Msg>,
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_mut::<State>();
        match event {
            Event::Window(window::Event::RedrawRequested(now)) => {
                if state.start.is_none() && !self.still && !reduced_motion() {
                    state.start = Some(*now);
                }
                state.now = Some(*now);
                if state.elapsed().is_some() && layout.bounds().intersects(viewport) {
                    shell.request_redraw_at(*now + FRAME);
                }
            }
            Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft) => {
                let over = self.at(state, layout, cursor);
                if over == state.hover {
                    return;
                }
                let path = |i: Option<usize>| self.cells.get(i?)?.path.clone();
                let was = path(state.hover);
                state.hover = over;
                match (path(over), was) {
                    (Some(path), _) => shell.publish(Msg::Select(Some(path))),
                    (None, Some(was)) => shell.publish(Msg::Leave(was)),
                    _ => {}
                }
            }
            Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
                state.pressed = self.at(state, layout, cursor);
                if state.pressed.is_some() {
                    shell.capture_event();
                }
            }
            Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)) => {
                let Some(pressed) = state.pressed.take() else { return };
                if self.at(state, layout, cursor) == Some(pressed)
                    && let Some(cell) = self.cells.get(pressed).filter(|c| c.opens)
                    && let Some(path) = &cell.path
                {
                    shell.publish(Msg::Go(path.clone()));
                }
            }
            _ => {}
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        _: &Rectangle,
        _: &iced::Renderer,
    ) -> mouse::Interaction {
        match self.at(tree.state.downcast_ref(), layout, cursor).and_then(|i| self.cells.get(i)) {
            Some(cell) if cell.opens => mouse::Interaction::Pointer,
            _ => mouse::Interaction::default(),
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
        viewport: &Rectangle,
    ) {
        let state = tree.state.downcast_ref::<State>();
        let (origin, elapsed, p) = (layout.position(), state.elapsed(), self.palette);
        for (cell, r) in self.cells.iter().zip(&state.rects) {
            let bounds = Rectangle {
                x: origin.x + r.x + GAP / 2.0,
                y: origin.y + r.y + GAP / 2.0,
                width: r.width - GAP,
                height: r.height - GAP,
            };
            if bounds.width <= 0.0 || bounds.height <= 0.0 || !bounds.intersects(viewport) {
                continue;
            }
            let shows = arrived(elapsed, r) * if cell.matches == Some(false) { FADED } else { 1.0 };
            let ring = cell.selected || cell.matches == Some(true);
            let radius = RADIUS.min(bounds.width / 2.0).min(bounds.height / 2.0);
            let border = Border {
                color: if ring { p.accent_primary } else { Color::TRANSPARENT },
                width: if ring { 3.0 } else { 0.0 },
                radius: radius.into(),
            };
            let fill = Background::Color(over(with_alpha(cell.fill, shows), p.bg_base));
            renderer.fill_quad(Quad { bounds, border, ..Quad::default() }, fill);

            let icon = cell.icon.as_ref().filter(|_| r.width > 74.0 && r.height > 26.0);
            if let Some(icon) = icon {
                let place = Rectangle { x: bounds.x + 5.0, y: bounds.y + 4.0, width: ICON, height: ICON };
                match icon {
                    IconHandle::Raster(handle) => {
                        renderer.draw_image(Image::new(handle.clone()).opacity(shows), place, place);
                    }
                    IconHandle::Svg(handle) => {
                        renderer.draw_svg(iced::advanced::svg::Svg::new(handle.clone()).opacity(shows), place, place);
                    }
                }
            }
            let inset = if icon.is_some() { ICON + 10.0 } else { 6.0 };
            let room = r.width - inset - 4.0;
            if r.width > 60.0 && r.height > 22.0 && room > 18.0 {
                let text = Text {
                    content: measure::fit(&cell.name, room, LABEL, true),
                    bounds: Size::new(room, ICON),
                    size: Pixels(LABEL),
                    line_height: LineHeight::default(),
                    font: mono(font::Weight::Normal),
                    align_x: iced::advanced::text::Alignment::Left,
                    align_y: alignment::Vertical::Center,
                    shaping: Shaping::Advanced,
                    wrapping: Wrapping::None,
                };
                let at = Point::new(bounds.x + inset - GAP / 2.0, bounds.y + 4.0 + ICON / 2.0);
                renderer.fill_text(text, at, with_alpha(cell.ink, shows), bounds);
            }
        }
    }
}
