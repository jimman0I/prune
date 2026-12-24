//! Laying out and pressing real elements without a window.
#![allow(dead_code)] // no test file uses all of it
use iced::advanced::layout::{Layout, Limits, Node};
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, clipboard};
use iced::{Element, Event, Point, Rectangle, Size, mouse};

pub fn laid_out<M>(element: &mut Element<'_, M>, size: Size) -> (Tree, Node) {
    let renderer = iced_tiny_skia::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
    let mut state = Tree::new(element.as_widget());
    let node = element.as_widget_mut().layout(&mut state, &renderer, &Limits::new(Size::ZERO, size));
    (state, node)
}

/// Everything any press inside `size` says, by pressing every 6 px.
pub fn pressable<M: std::fmt::Debug>(element: Element<'_, M>, size: Size) -> String {
    pressable_every(element, size, 6)
}

/// The same, every `step` px: 14 still finds every button, in a fifth of the time.
pub fn pressable_every<M: std::fmt::Debug>(mut element: Element<'_, M>, size: Size, step: usize) -> String {
    let renderer = iced_tiny_skia::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
    let (mut state, node) = laid_out(&mut element, size);
    let mut out = Vec::new();
    for y in (3..node.size().height as u32).step_by(step) {
        for x in (3..size.width as u32).step_by(step) {
            let at = Point::new(x as f32, y as f32);
            for event in [
                mouse::Event::CursorMoved { position: at },
                mouse::Event::ButtonPressed(mouse::Button::Left),
                mouse::Event::ButtonReleased(mouse::Button::Left),
            ] {
                element.as_widget_mut().update(
                    &mut state,
                    &Event::Mouse(event),
                    Layout::new(&node),
                    mouse::Cursor::Available(at),
                    &renderer,
                    &mut clipboard::Null,
                    &mut Shell::new(&mut out),
                    &Rectangle::with_size(size),
                );
            }
        }
    }
    let mut said: Vec<String> = out.iter().map(|m| format!("{m:?}")).collect();
    said.sort();
    said.dedup();
    said.join(" ")
}
