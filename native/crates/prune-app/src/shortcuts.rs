//! The list of keyboard shortcuts, behind Ctrl+/ (3.x `ShortcutsModal.jsx`).
use iced::widget::{column, container, row, space};
use iced::{Alignment, Background, Border, Element, Length, font};
use prune_core::i18n::Catalog;

use crate::access::Item;
use crate::applications::widgets::{ghost, mono_label};
use crate::deep_clean::parts::{scroll, sheet};
use crate::screen::geist;
use crate::theme::Palette;
use crate::uninstall::view::{Ctx, label};

const WIDTH: f32 = 460.0;

/// One thing the keyboard does: its word under `shortcutsModal.actions`, the
/// keys, and another way to it. `tests/shortcuts_dialog.rs` presses each one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Line {
    pub action: &'static str,
    pub keys: &'static [&'static str],
    pub or: Option<&'static [&'static str]>,
}

const fn line(action: &'static str, keys: &'static [&'static str]) -> Line {
    Line { action, keys, or: None }
}

pub const LINES: [Line; 8] = [
    Line { or: Some(&["Ctrl", "F"]), ..line("focusSearch", &["Ctrl", "K"]) },
    line("openSettings", &["Ctrl", ","]),
    line("goToScreen", &["Ctrl", "1\u{2013}8"]),
    line("showThisList", &["Ctrl", "/"]),
    Line { or: Some(&["Ctrl", "-"]), ..line("zoomInOut", &["Ctrl", "+"]) },
    line("zoomReset", &["Ctrl", "0"]),
    line("closeDialog", &["Esc"]),
    line("moveBetweenControls", &["Tab"]),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    Close,
}

pub fn title(catalog: &Catalog) -> String {
    catalog.t("shortcutsModal.title", &[])
}

fn word(line: &Line, c: &Ctx) -> String {
    let action = line.action;
    c.catalog.t(&format!("shortcutsModal.actions.{action}"), &[])
}

/// A line's keys. Going to a screen counts only the ones the side bar lists.
fn keys(line: &Line, c: &Ctx) -> &'static [&'static str] {
    match (line.action, c.screens) {
        ("goToScreen", 4) => &["Ctrl", "1\u{2013}4"],
        _ => line.keys,
    }
}

/// The keys in caps, joined by a plus.
fn caps<'a>(keys: &[&'static str], p: &'static Palette) -> Element<'a, Msg> {
    let mut out = row![].spacing(4).align_y(Alignment::Center);
    for (i, key) in keys.iter().enumerate() {
        if i > 0 {
            out = out.push(label("+", 11.0, p.text_muted));
        }
        let cap = container(mono_label(*key, 11.0, p.text_secondary)).padding([3.0, 7.0]);
        out = out.push(cap.style(move |_| container::Style {
            background: Some(Background::Color(p.surface_hover)),
            border: Border { color: p.border_subtle, width: 1.0, radius: 4.0.into() },
            ..container::Style::default()
        }));
    }
    out.into()
}

pub fn view<'a>(c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let head = row![
        label(title(c.catalog), 20.0, p.text_primary).font(geist(font::Weight::Semibold)).width(Length::Fill),
        ghost(t("shortcutsModal.close"), 12.0, true, Some(Msg::Close), p),
    ]
    .spacing(16)
    .align_y(Alignment::Center);
    let lines = LINES.iter().map(|line| {
        let mut keys = row![caps(keys(line, &c), p)].spacing(6).align_y(Alignment::Center);
        if let Some(or) = line.or {
            keys = keys.push(label(t("shortcutsModal.or"), 11.0, p.text_muted)).push(caps(or, p));
        }
        row![label(word(line, &c), 12.5, p.text_secondary).width(Length::Fill), keys]
            .spacing(16)
            .align_y(Alignment::Center)
            .into()
    });
    let body = column![
        head,
        space().height(20),
        column(lines).spacing(10),
        space().height(20),
        label(t("shortcutsModal.footer"), 11.5, p.text_muted),
    ];
    sheet(scroll(container(body).padding(24), p), WIDTH, 720.0, c.glass)
}

pub fn access(c: &Ctx) -> Vec<Item<Msg>> {
    let or = c.catalog.t("shortcutsModal.or", &[]);
    let said = |line: &Line| {
        let keys = [Some(keys(line, c)), line.or].into_iter().flatten().map(|k| k.join("+")).collect::<Vec<_>>();
        Item::text(format!("{}: {}", word(line, c), keys.join(&format!(" {or} "))))
    };
    let mut out: Vec<_> = LINES.iter().map(said).collect();
    out.push(Item::text(c.catalog.t("shortcutsModal.footer", &[])));
    out.push(Item::button(c.catalog.t("shortcutsModal.close", &[]), Some(Msg::Close)));
    out
}
