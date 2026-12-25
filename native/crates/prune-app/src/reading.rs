//! Sentences no wider than can be read in the default window, as in 3.x. In a
//! wider one the limit grows faster than the window does, until it is gone: a
//! maximized window is used to its right edge, not as a column at the left.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Shell, Widget, overlay, renderer};
use iced::{Element, Event, Length, Rectangle, Size, Vector, mouse};

/// The most a page has for its contents in the default window: 1280 px less the
/// collapsed rail and the page's padding. The borders take some of it, and how
/// much depends on the display's scale.
const ROOM: f32 = 1112.0;
/// How much the limit grows for each pixel the room does.
const GROWTH: f32 = 3.0;

/// The limit in `room` px, where it is `limit` px in the default window.
pub fn limit_in(limit: f32, room: f32) -> f32 {
    (limit + (room - ROOM).max(0.0) * GROWTH).min(room)
}

pub struct Reading<'a, M> {
    content: Element<'a, M>,
    limit: f32,
}

/// `content`, at most `limit` px wide in the default window.
pub fn reading<'a, M: 'a>(content: impl Into<Element<'a, M>>, limit: f32) -> Element<'a, M> {
    Element::new(Reading { content: content.into(), limit })
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Reading<'_, M> {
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
        let room = limits.max().width;
        let limits = limits.loose().max_width(limit_in(self.limit, room));
        let node = self.content.as_widget_mut().layout(&mut tree.children[0], renderer, &limits);
        layout::Node::with_children(node.size(), vec![node])
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &iced::Renderer, op: &mut dyn Operation) {
        let Some(inner) = layout.children().next() else { return };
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
        let Some(inner) = layout.children().next() else { return };
        let content = self.content.as_widget_mut();
        content.update(&mut tree.children[0], event, inner, cursor, renderer, clipboard, shell, viewport);
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        layout.children().next().map_or_else(mouse::Interaction::default, |inner| {
            self.content.as_widget().mouse_interaction(&tree.children[0], inner, cursor, viewport, renderer)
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
        let Some(inner) = layout.children().next() else { return };
        self.content.as_widget().draw(&tree.children[0], renderer, theme, style, inner, cursor, viewport);
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &iced::Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, iced::Theme, iced::Renderer>> {
        let inner = layout.children().next()?;
        self.content.as_widget_mut().overlay(&mut tree.children[0], inner, renderer, viewport, translation)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use iced::widget::space;

    #[test]
    fn the_limit_is_3_x_s_in_the_default_window_and_grows_in_a_wider_one() {
        assert_eq!(limit_in(780.0, 600.0), 600.0);
        assert_eq!(limit_in(780.0, ROOM), 780.0);
        assert_eq!(limit_in(780.0, ROOM + 10.0), 810.0);
    }

    #[test]
    fn what_asks_for_all_the_room_gets_the_limit_and_all_of_a_maximized_window() {
        let wide = |room: f32| {
            let mut all = reading::<()>(space().width(Length::Fill).height(1), 780.0);
            let renderer = iced::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
            let mut tree = Tree::new(all.as_widget());
            let limits = layout::Limits::new(Size::ZERO, Size::new(room, 1000.0));
            all.as_widget_mut().layout(&mut tree, &renderer, &limits).size().width
        };
        assert_eq!(wide(500.0), 500.0);
        assert_eq!(wide(ROOM), 780.0);
        // 1920 px less the rail, the padding and the scrollbar. Also for the
        // shortest limit there is.
        assert_eq!(wide(1694.0), 1694.0);
        assert_eq!(limit_in(480.0, 1694.0), 1694.0);
    }
}
