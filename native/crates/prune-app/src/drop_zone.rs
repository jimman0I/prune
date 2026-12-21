//! The feedback shown while a file is dragged over the Applications screen
//! (3.x `ProgramDropZone.jsx`): a tinted panel with an accent border, a
//! down arrow and two lines saying what dropping does.
//!
//! It is feedback and nothing else. It takes no pointer events, and what a
//! drop does is decided by the app ([`crate::app`]): a `.exe` or `.lnk` is
//! looked up, anything else is refused with a reason that clears itself.
//! Dropping starts no removal.
//!
//! A limit worth knowing, and not something this can fix: Windows blocks
//! drag and drop from a normal File Explorer into an elevated program, so
//! when Prune runs as administrator a drop from Explorer never arrives. The
//! right-click entry in Explorer has no such limit.
use iced::widget::{column, container};
use iced::{Alignment, Background, Border, Element, Length, font};

use crate::applications::widgets::{icon, plain};
use crate::screen::geist;
use crate::theme::Palette;

/// 24 px line arrow into a tray, as 3.x draws it.
const ARROW: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v12"/><path d="m7 11 5 5 5-5"/><path d="M5 20h14"/></svg>"##;

/// Inset from the page's edge: Tailwind `inset-3`.
const INSET: f32 = 12.0;

pub fn overlay<'a, M: 'a>(title: String, hint: String, p: &'static Palette) -> Element<'a, M> {
    let panel = container(
        column![
            icon(ARROW, 28.0, p.accent_primary),
            plain(title, 15.0).font(geist(font::Weight::Medium)).color(p.text_primary),
            plain(hint, 12.5).color(p.text_secondary),
        ]
        .spacing(8)
        .align_x(Alignment::Center),
    )
    .center(Length::Fill)
    .padding([0.0, 24.0])
    .style(move |_| container::Style {
        background: Some(Background::Color(p.accent_primary_soft)),
        border: Border { color: p.accent_primary, width: 2.0, radius: 16.0.into() },
        ..container::Style::default()
    });
    container(panel).padding(INSET).width(Length::Fill).height(Length::Fill).into()
}
