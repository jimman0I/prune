//! A list in sections whose heading stays at the top while its rows scroll
//! under it (CSS `position: sticky`, which iced has no widget for). It goes
//! inside a vertical `scrollable`: what is visible of it is the viewport it is
//! given, and a heading is only ever moved within its own section.
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget, renderer};
use iced::{Element, Event, Length, Point, Rectangle, Size, Vector, mouse};

pub struct Sections<'a, M> {
    /// Heading, rows, heading, rows... A folded section's rows are an empty element.
    children: Vec<Element<'a, M>>,
}

/// How far down a heading at `top` moves, for a list seen from `seen` on, when
/// its section ends at `bottom`: never above its place, never past its section.
pub fn pinned_by(top: f32, height: f32, bottom: f32, seen: f32) -> f32 {
    (seen - top).min(bottom - height - top).max(0.0)
}

impl<'a, M> Sections<'a, M> {
    pub fn new(sections: Vec<(Element<'a, M>, Element<'a, M>)>) -> Self {
        Sections { children: sections.into_iter().flat_map(|(heading, rows)| [heading, rows]).collect() }
    }
}

/// How far each heading is moved, by section.
fn offsets(layout: Layout<'_>, viewport: &Rectangle) -> Vec<f32> {
    let boxes: Vec<Rectangle> = layout.children().map(|c| c.bounds()).collect();
    boxes
        .chunks(2)
        .map(|s| match s {
            [heading, rows] => pinned_by(heading.y, heading.height, rows.y + rows.height, viewport.y),
            _ => 0.0,
        })
        .collect()
}

/// `cursor` as the moved heading's own layout sees it.
fn seen_from(cursor: mouse::Cursor, dy: f32) -> mouse::Cursor {
    let up = |p: Point| Point::new(p.x, p.y - dy);
    match cursor {
        mouse::Cursor::Available(p) => mouse::Cursor::Available(up(p)),
        mouse::Cursor::Levitating(p) => mouse::Cursor::Levitating(up(p)),
        mouse::Cursor::Unavailable => mouse::Cursor::Unavailable,
    }
}

fn over_a_heading(layout: Layout<'_>, moved: &[f32], cursor: mouse::Cursor) -> bool {
    layout.children().step_by(2).zip(moved).any(|(h, dy)| cursor.is_over(h.bounds() + Vector::new(0.0, *dy)))
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Sections<'_, M> {
    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Shrink)
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &iced::Renderer, limits: &layout::Limits) -> layout::Node {
        let width = limits.max().width;
        let limits = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        let mut y = 0.0;
        let mut nodes = Vec::with_capacity(self.children.len());
        for (child, state) in self.children.iter_mut().zip(&mut tree.children) {
            let node = child.as_widget_mut().layout(state, renderer, &limits).move_to((0.0, y));
            y += node.size().height;
            nodes.push(node);
        }
        layout::Node::with_children(Size::new(width, y), nodes)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &iced::Renderer, op: &mut dyn Operation) {
        op.container(None, layout.bounds());
        op.traverse(&mut |op| {
            for ((child, state), layout) in self.children.iter_mut().zip(&mut tree.children).zip(layout.children()) {
                child.as_widget_mut().operate(state, layout, renderer, op);
            }
        });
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
        let moved = offsets(layout, viewport);
        // A row under a heading is covered by it: the pointer is not on the row.
        let below = if over_a_heading(layout, &moved, cursor) { cursor.levitate() } else { cursor };
        for (i, ((child, state), layout)) in
            self.children.iter_mut().zip(&mut tree.children).zip(layout.children()).enumerate()
        {
            let cursor = if i % 2 == 0 { seen_from(cursor, moved[i / 2]) } else { below };
            child.as_widget_mut().update(state, event, layout, cursor, renderer, clipboard, shell, viewport);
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
        let moved = offsets(layout, viewport);
        let below = if over_a_heading(layout, &moved, cursor) { cursor.levitate() } else { cursor };
        let mut answer = mouse::Interaction::default();
        for (i, ((child, state), layout)) in self.children.iter().zip(&tree.children).zip(layout.children()).enumerate()
        {
            let cursor = if i % 2 == 0 { seen_from(cursor, moved[i / 2]) } else { below };
            answer = answer.max(child.as_widget().mouse_interaction(state, layout, cursor, viewport, renderer));
        }
        answer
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
        let moved = offsets(layout, viewport);
        let below = if over_a_heading(layout, &moved, cursor) { cursor.levitate() } else { cursor };
        let all = || self.children.iter().zip(&tree.children).zip(layout.children()).enumerate();
        for (_, ((child, state), layout)) in all().filter(|(i, (_, l))| i % 2 == 1 && l.bounds().intersects(viewport)) {
            child.as_widget().draw(state, renderer, theme, style, layout, below, viewport);
        }
        for (i, ((child, state), layout)) in all().filter(|(i, _)| i % 2 == 0) {
            let dy = moved[i / 2];
            let place = layout.bounds() + Vector::new(0.0, dy);
            let Some(seen) = place.intersection(viewport) else { continue };
            // Text is drawn over every box of its layer, so a heading with rows
            // under it needs a layer of its own to cover their words.
            let heading = |renderer: &mut iced::Renderer| {
                renderer.with_translation(Vector::new(0.0, dy), |renderer| {
                    let viewport = Rectangle { y: viewport.y - dy, ..*viewport };
                    child.as_widget().draw(state, renderer, theme, style, layout, seen_from(cursor, dy), &viewport);
                });
            };
            if dy > 0.0 { renderer.with_layer(seen, heading) } else { heading(renderer) }
        }
    }
}

impl<'a, M: 'a> From<Sections<'a, M>> for Element<'a, M> {
    fn from(s: Sections<'a, M>) -> Self {
        Element::new(s)
    }
}
