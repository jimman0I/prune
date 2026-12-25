//! Two things at the two ends of a line, and one under the other where they do
//! not fit on it (CSS `flex-wrap` with `justify-between`, which iced's wrapping
//! row cannot do: it has no "the last one goes to the far end"). And one thing
//! above another that takes the room that is left, but never less than it needs.
use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Shell, Widget, renderer};
use iced::{Element, Event, Length, Point, Rectangle, Size, mouse};

pub struct Ends<'a, M> {
    children: [Element<'a, M>; 2],
    how: How,
}

enum How {
    Line { gap: f32, line_gap: f32, top: bool },
    Under { height: f32, least: f32 },
}

/// `first` at the left and `last` at the right of a line `width` px long, with
/// `gap` px between them at least; `line_gap` px between them when `last` goes
/// under `first`.
pub fn ends<'a, M: 'a>(
    first: impl Into<Element<'a, M>>,
    last: impl Into<Element<'a, M>>,
    gap: f32,
    line_gap: f32,
) -> Element<'a, M> {
    Element::new(Ends { children: [first.into(), last.into()], how: How::Line { gap, line_gap, top: false } })
}

/// As [`ends`], but two that share a line start at its top rather than being
/// centred on each other.
pub fn ends_at_top<'a, M: 'a>(
    first: impl Into<Element<'a, M>>,
    last: impl Into<Element<'a, M>>,
    gap: f32,
    line_gap: f32,
) -> Element<'a, M> {
    Element::new(Ends { children: [first.into(), last.into()], how: How::Line { gap, line_gap, top: true } })
}

/// `top`, and `rest` under it in what is left of `height`; `rest` is never less
/// than `least` tall, so the two can be taller than `height`.
pub fn under<'a, M: 'a>(
    top: impl Into<Element<'a, M>>,
    rest: impl Into<Element<'a, M>>,
    height: f32,
    least: f32,
) -> Element<'a, M> {
    Element::new(Ends { children: [top.into(), rest.into()], how: How::Under { height, least } })
}

/// Where the two go, and how tall they are together.
pub fn places(width: f32, first: Size, last: Size, gap: f32, line_gap: f32) -> (Point, Point, f32) {
    if first.width + gap + last.width <= width {
        let height = first.height.max(last.height);
        let middle = |h: f32| (height - h) / 2.0;
        (Point::new(0.0, middle(first.height)), Point::new(width - last.width, middle(last.height)), height)
    } else {
        let under = first.height + line_gap;
        (Point::ORIGIN, Point::new(0.0, under), under + last.height)
    }
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Ends<'_, M> {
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
        let loose = layout::Limits::new(Size::ZERO, Size::new(width, f32::INFINITY));
        let (gap, line_gap, at_top) = match self.how {
            How::Line { gap, line_gap, top } => (gap, line_gap, top),
            How::Under { height, least } => {
                let [top, rest] = &mut self.children;
                let top = top.as_widget_mut().layout(&mut tree.children[0], renderer, &loose);
                let room = Size::new(width, (height - top.size().height).max(least));
                let rest = rest.as_widget_mut().layout(
                    &mut tree.children[1],
                    renderer,
                    &layout::Limits::new(Size::ZERO, room),
                );
                let at = Point::new(0.0, top.size().height);
                let all = Size::new(width, at.y + room.height);
                return layout::Node::with_children(all, vec![top, rest.move_to(at)]);
            }
        };
        let mut nodes = Vec::with_capacity(2);
        for (child, state) in self.children.iter_mut().zip(&mut tree.children) {
            nodes.push(child.as_widget_mut().layout(state, renderer, &loose));
        }
        let (mut first, mut last, height) = places(width, nodes[0].size(), nodes[1].size(), gap, line_gap);
        // One line: `last` is to the right of `first`, not under it.
        if at_top && last.x > 0.0 {
            (first.y, last.y) = (0.0, 0.0);
        }
        let nodes = nodes.into_iter().zip([first, last]).map(|(node, at)| node.move_to(at)).collect();
        layout::Node::with_children(Size::new(width, height), nodes)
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
        for ((child, state), layout) in self.children.iter_mut().zip(&mut tree.children).zip(layout.children()) {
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
        let each = self.children.iter().zip(&tree.children).zip(layout.children());
        each.map(|((child, state), layout)| {
            child.as_widget().mouse_interaction(state, layout, cursor, viewport, renderer)
        })
        .max()
        .unwrap_or_default()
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
        for ((child, state), layout) in self.children.iter().zip(&tree.children).zip(layout.children()) {
            child.as_widget().draw(state, renderer, theme, style, layout, cursor, viewport);
        }
    }
}
