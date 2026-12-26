//! What Deep Clean's three tool dialogs (Junk files, Shred, the free-space
//! wipe) are made of besides the app's own buttons.
use iced::widget::{button, column, container, row, scrollable, space};
use iced::{Alignment, Background, Border, Color, Element, Length, font};

use crate::applications::view::scrollbar_style;
use crate::applications::widgets::{ghost_box, icon, plain, recommended_mark};
use crate::screen::geist;
use crate::theme::Palette;
use crate::uninstall::view::label;

const CROSS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round"><line x1="5" y1="5" x2="19" y2="19"/><line x1="19" y1="5" x2="5" y2="19"/></svg>"##;
const SCROLLBAR: f32 = 10.0;

/// The dialog's own surface.
pub fn sheet<'a, M: 'a>(
    content: impl Into<Element<'a, M>>,
    width: f32,
    height: f32,
    glass: container::Style,
) -> Element<'a, M> {
    container(content)
        .max_width(width)
        .width(Length::Fill)
        .max_height(height)
        .clip(true)
        .style(move |_| container::Style { border: Border { radius: 16.0.into(), ..glass.border }, ..glass })
        .into()
}

pub fn title<'a, M: 'a>(word: String, p: &'static Palette) -> Element<'a, M> {
    label(word, 15.0, p.text_primary).font(geist(font::Weight::Medium)).into()
}

/// A scrolling region with the app's own thin bar.
pub fn scroll<'a, M: 'a>(content: impl Into<Element<'a, M>>, p: &'static Palette) -> scrollable::Scrollable<'a, M> {
    let bar = scrollable::Scrollbar::new().width(SCROLLBAR).scroller_width(SCROLLBAR);
    scrollable(content)
        .direction(scrollable::Direction::Vertical(bar))
        .width(Length::Fill)
        .style(move |theme, status| scrollbar_style(theme, status, p))
}

pub fn hairline<'a, M: 'a>(color: Color) -> Element<'a, M> {
    container(space())
        .width(Length::Fill)
        .height(1)
        .style(move |_| container::Style { background: Some(Background::Color(color)), ..container::Style::default() })
        .into()
}

/// One of a group of choices: the words are part of the target.
pub fn radio<'a, M: Clone + 'a>(
    on: bool,
    words: impl Into<Element<'a, M>>,
    choose: Option<M>,
    p: &'static Palette,
) -> Element<'a, M> {
    let circle = |size: f32, fill: Color, edge: Color, width: f32| {
        move |_: &iced::Theme| container::Style {
            background: Some(Background::Color(fill)),
            border: Border { color: edge, width, radius: (size / 2.0).into() },
            ..container::Style::default()
        }
    };
    let dot = if on { p.accent_primary } else { Color::TRANSPARENT };
    let dot = container(space()).width(7).height(7).style(circle(7.0, dot, Color::TRANSPARENT, 0.0));
    let edge = if on { p.accent_primary } else { p.control_border };
    let ring = container(dot).center_x(14).center_y(14).style(circle(14.0, Color::TRANSPARENT, edge, 1.5));
    let line = row![ring, words.into()].spacing(8).align_y(Alignment::Center);
    button(container(line).center_y(Length::Shrink))
        .padding([3.0, 0.0])
        .on_press_maybe(choose)
        .style(move |_, _| button::Style { text_color: p.text_primary, ..button::Style::default() })
        .into()
}

/// 1 pass or 3, the two the overwriting knows.
pub fn passes<'a, M: Clone + 'a>(
    chosen: u32,
    word: impl Fn(&str) -> String,
    choose: impl Fn(u32) -> Option<M>,
    p: &'static Palette,
) -> [Element<'a, M>; 2] {
    [1, 3].map(|n| {
        let words = label(word(&format!("deepCleanV3.overwrite.pass{n}")), 12.5, p.text_primary);
        let mark = (n == 1).then(|| recommended_mark(word("guide.recommended"), p));
        radio(chosen == n, row![words].push(mark).spacing(8).align_y(Alignment::Center), choose(n), p)
    })
}

/// Stop, with its red square.
pub fn stop<'a, M: Clone + 'a>(word: String, on_press: Option<M>, p: &'static Palette) -> Element<'a, M> {
    let square = container(space()).width(8).height(8).style(move |_| container::Style {
        background: Some(Background::Color(p.danger)),
        border: Border { radius: 2.0.into(), ..Border::default() },
        ..container::Style::default()
    });
    let word = plain(word, 12.5).font(geist(font::Weight::Medium));
    ghost_box(row![square, word].spacing(8).align_y(Alignment::Center), on_press, p)
}

/// A bare icon that answers the pointer, `size` px square.
pub fn icon_button<'a, M: Clone + 'a>(
    source: &'static str,
    icon_size: f32,
    size: f32,
    on_press: Option<M>,
    p: &'static Palette,
) -> Element<'a, M> {
    let ink = if on_press.is_some() { p.text_muted } else { Color { a: p.text_muted.a * 0.5, ..p.text_muted } };
    button(container(icon(source, icon_size, ink)).center_x(size).center_y(size))
        .padding(0)
        .on_press_maybe(on_press)
        .style(move |_, status| button::Style {
            background: matches!(status, button::Status::Hovered | button::Status::Pressed)
                .then_some(Background::Color(p.surface_strong)),
            border: Border { radius: 6.0.into(), ..Border::default() },
            ..button::Style::default()
        })
        .into()
}

/// The X that takes one thing off a list.
pub fn cross<'a, M: Clone + 'a>(on_press: Option<M>, p: &'static Palette) -> Element<'a, M> {
    icon_button(CROSS, 10.0, 24.0, on_press, p)
}

/// Buttons at the right end; the safe one comes first.
pub fn ends<'a, M: 'a>(buttons: Vec<Element<'a, M>>) -> Element<'a, M> {
    let line = row(buttons).spacing(10).align_y(Alignment::Center).wrap().vertical_spacing(8);
    container(column![line])
        .padding(iced::Padding { top: 12.0, ..iced::Padding::ZERO })
        .align_right(Length::Fill)
        .into()
}
