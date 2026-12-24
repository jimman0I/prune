//! The question before a rule that loses something is ticked (3.x
//! `CleanWarningDialog.jsx`). Nothing is deleted from here: ticking is not
//! cleaning, and Clean asks again.
use iced::widget::{column, container, mouse_area, row};
use iced::{Alignment, Border, Element, Length};
use prune_core::i18n::FluentValue;

use super::state::{Msg, Row};
use super::tree::Ctx;
use super::words::{category_name, rule_description, rule_name};
use crate::applications::widgets::{checkbox, ghost, plain};
use crate::screen::geist;
use crate::uninstall::view::{danger, label};

#[derive(Debug, Clone, PartialEq)]
pub struct Words {
    pub title: String,
    pub body: String,
    pub remember: String,
}

/// Three rules are called "Cache", so the program comes first.
pub fn words(row: &Row, c: &Ctx) -> Words {
    let name = format!("{} \u{2014} {}", category_name(c.catalog, &row.rule.category), rule_name(c.catalog, &row.rule));
    let named = |key: &str| c.catalog.t(key, &[("label", FluentValue::from(name.as_str()))]);
    let what = rule_description(c.catalog, &row.rule);
    Words {
        title: named("deepClean.warning.title"),
        // A rule that does not say what it does still warns about something.
        body: if what.trim().is_empty() { c.t("deepClean.warning.fallbackBody") } else { what },
        remember: named("deepClean.warning.remember"),
    }
}

/// The dialog's panel. `remember`: whether "Remember my choice" is ticked.
pub fn view<'a>(row: &'a Row, remember: bool, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let words = words(row, &c);
    let tick = row![
        checkbox(remember, true, Msg::WarningRemember(!remember), p),
        // The words are part of the box's target.
        mouse_area(label(words.remember, 12.5, p.text_secondary).width(Length::Fill))
            .interaction(iced::mouse::Interaction::Pointer)
            .on_press(Msg::WarningRemember(!remember)),
    ]
    .spacing(6)
    .align_y(Alignment::Center);
    // Cancel first: the safe one is the first the Tab key reaches.
    let buttons = row![
        ghost(c.t("deepClean.warning.cancel"), 12.5, true, Some(Msg::WarningNo), p),
        danger(c.t("deepClean.warning.enableAnyway"), 12.5, [9.0, 17.0], Some(Msg::WarningYes(remember)), p),
    ]
    .spacing(10);
    let title = plain(words.title, 15.0)
        .font(geist(iced::font::Weight::Medium))
        .wrapping(iced::widget::text::Wrapping::WordOrGlyph)
        .color(p.text_primary);
    let body = column![
        title,
        label(words.body, 13.0, p.danger),
        container(tick).padding(iced::Padding { top: 8.0, ..iced::Padding::ZERO }),
        container(buttons.wrap()).padding(iced::Padding { top: 8.0, ..iced::Padding::ZERO }).align_right(Length::Fill),
    ]
    .spacing(12);
    let glass = crate::rail::glass(p, true);
    container(body)
        .padding(25)
        .max_width(420)
        .width(Length::Fill)
        .style(move |_| container::Style { border: Border { radius: 16.0.into(), ..glass.border }, ..glass })
        .into()
}
