//! A row that is tinted while the pointer is over it (CSS `hover:bg-…` on a row
//! that is no button itself). The row asks for its own redraw, so the page is
//! not built again for a pointer that passes over a long list.
use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad, Renderer as _};
use iced::advanced::widget::{Operation, Tree, tree};
use iced::advanced::{Clipboard, Shell, Widget};
use iced::{Border, Color, Element, Event, Length, Rectangle, Size, border, mouse, window};

struct Lit<'a, M> {
    content: Element<'a, M>,
    rest: Color,
    hover: Color,
    radius: border::Radius,
}

/// `content`, on `rest` or, under the pointer, on `hover`.
pub fn lit<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    rest: Color,
    hover: Color,
    radius: impl Into<border::Radius>,
) -> Element<'a, M> {
    Element::new(Lit { content: content.into(), rest, hover, radius: radius.into() })
}

#[derive(Default)]
struct State {
    /// What the last frame was drawn with.
    drawn: Option<bool>,
}

fn over(cursor: mouse::Cursor, layout: Layout<'_>, viewport: &Rectangle) -> bool {
    layout.bounds().intersection(viewport).is_some_and(|seen| cursor.is_over(seen))
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Lit<'_, M> {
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
        let node = self.content.as_widget_mut().layout(&mut tree.children[0], renderer, limits);
        layout::Node::with_children(node.size(), vec![node])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &iced::Renderer, op: &mut dyn Operation) {
        for inside in layout.children() {
            self.content.as_widget_mut().operate(&mut tree.children[0], inside, renderer, op);
        }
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
        for inside in layout.children() {
            let content = self.content.as_widget_mut();
            content.update(&mut tree.children[0], event, inside, cursor, renderer, clipboard, shell, viewport);
        }
        let now = over(cursor, layout, viewport);
        let state = tree.state.downcast_mut::<State>();
        if let Event::Window(window::Event::RedrawRequested(_)) = event {
            state.drawn = Some(now);
        } else if state.drawn.is_some_and(|drawn| drawn != now) {
            shell.request_redraw();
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
        let inside = layout.children().next();
        inside.map_or(mouse::Interaction::None, |inside| {
            self.content.as_widget().mouse_interaction(&tree.children[0], inside, cursor, viewport, renderer)
        })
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
        let fill = if over(cursor, layout, viewport) { self.hover } else { self.rest };
        if fill.a > 0.0 {
            let border = Border { radius: self.radius, ..Border::default() };
            renderer.fill_quad(Quad { bounds: layout.bounds(), border, ..Quad::default() }, fill);
        }
        for inside in layout.children() {
            self.content.as_widget().draw(&tree.children[0], renderer, theme, style, inside, cursor, viewport);
        }
    }
}
