//! Scrolls a page so that a row the arrow keys moved to can be seen. The row is
//! told by where it is inside a widget that has an id, so a row of a list that
//! only builds what is in sight can be named too.
use iced::advanced::widget::operation::scrollable::{AbsoluteOffset, scroll_to};
use iced::advanced::widget::operation::{Outcome, Scrollable};
use iced::advanced::widget::{Id, Operation};
use iced::{Rectangle, Task, Vector};

/// Room left between the row and the page's edge.
const MARGIN: f32 = 24.0;

/// How far the page must be scrolled for `top..top + height` to be in a view
/// `room` px high that is scrolled to `at`; `None` when it is already.
pub fn offset(at: f32, room: f32, top: f32, height: f32) -> Option<f32> {
    if top - MARGIN < at {
        Some((top - MARGIN).max(0.0))
    } else if top + height + MARGIN > at + room {
        Some(top + height + MARGIN - room)
    } else {
        None
    }
    .filter(|to| (to - at).abs() > 0.5)
}

struct Show {
    page: Id,
    inside: Id,
    top: f32,
    height: f32,
    view: Option<(Rectangle, f32)>,
    found: Option<f32>,
}

impl<T: 'static> Operation<T> for Show {
    fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation<T>)) {
        operate(self);
    }

    fn container(&mut self, id: Option<&Id>, bounds: Rectangle) {
        if id == Some(&self.inside) {
            self.found = Some(bounds.y);
        }
    }

    fn scrollable(
        &mut self,
        id: Option<&Id>,
        bounds: Rectangle,
        _content: Rectangle,
        translation: Vector,
        _state: &mut dyn Scrollable,
    ) {
        if id == Some(&self.page) {
            self.view = Some((bounds, translation.y));
        }
        if id == Some(&self.inside) {
            self.found = Some(bounds.y);
        }
    }

    fn finish(&self) -> Outcome<T> {
        let (Some((view, at)), Some(found)) = (self.view, self.found) else { return Outcome::None };
        match offset(at, view.height, found - view.y + self.top, self.height) {
            Some(y) => Outcome::Chain(Box::new(scroll_to(self.page.clone(), AbsoluteOffset { x: None, y: Some(y) }))),
            None => Outcome::None,
        }
    }
}

/// Scrolls `page` until what stands `top` px down in `inside` is in sight.
pub fn show<T: Send + 'static>(page: &'static str, inside: &'static str, top: f32, height: f32) -> Task<T> {
    let show = Show { page: Id::new(page), inside: Id::new(inside), top, height, view: None, found: None };
    iced::advanced::widget::operate(show)
}
