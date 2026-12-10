//! A dialog over the page (3.x `ModalOverlay.jsx`): the scrim, the panel
//! centred on it, and the rules for closing it.
//!
//! Escape closes it only while it says it is dismissible (a dialog that is
//! busy removing files is not); a click on the scrim closes it only when it
//! asked for that as well, and never one that is busy. The panel takes every
//! pointer event over it, so a press inside it never reaches the scrim.
//! 3.x closed on a click whose press AND release were on the scrim; here
//! the press closes it, and a press inside the panel can never be on the
//! scrim, so a drag out of the panel still does not close it.
use iced::widget::{container, mouse_area, opaque};
use iced::{Background, Element, Length};

use crate::theme::Palette;

/// How a dialog may be closed.
#[derive(Debug, Clone, PartialEq)]
pub struct Overlay<M> {
    /// The dialog's name, for assistive technology.
    pub label: String,
    /// What closing it sends; `None` for one that cannot be closed.
    pub on_close: Option<M>,
    /// Escape (and a backdrop click, when asked for) may close it.
    pub dismissible: bool,
    /// A click on the scrim closes it. Off by default: an uninstall review
    /// lost to a stray click is work lost.
    pub close_on_backdrop: bool,
}

impl<M> Overlay<M> {
    pub fn new(label: impl Into<String>, on_close: M) -> Self {
        Overlay { label: label.into(), on_close: Some(on_close), dismissible: true, close_on_backdrop: false }
    }
}

impl<M: Clone> Overlay<M> {
    /// What Escape does while this dialog is open: `Some` closes it; `None`
    /// means the key is taken by the dialog and does nothing.
    pub fn escape(&self) -> Option<M> {
        if self.dismissible { self.on_close.clone() } else { None }
    }

    /// What a press on the scrim does.
    pub fn backdrop(&self) -> Option<M> {
        if self.dismissible && self.close_on_backdrop { self.on_close.clone() } else { None }
    }
}

/// The dialog layer: the scrim over the whole window, the panel centred on
/// it with 24 px around. Stacked above the page by the caller.
pub fn overlay<'a, M: Clone + 'a>(content: Element<'a, M>, opts: &Overlay<M>, p: &'static Palette) -> Element<'a, M> {
    let panel = container(opaque(content)).width(Length::Fill).center_x(Length::Fill);
    let scrim =
        container(panel).width(Length::Fill).height(Length::Fill).padding(24).center_y(Length::Fill).style(move |_| {
            container::Style { background: Some(Background::Color(p.scrim)), ..container::Style::default() }
        });
    let mut area = mouse_area(scrim);
    if let Some(close) = opts.backdrop() {
        area = area.on_press(close);
    }
    // Nothing under the scrim answers the pointer while it is up.
    opaque(area)
}
