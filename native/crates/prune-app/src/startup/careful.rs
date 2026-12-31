//! The question before an entry is turned off that a person may miss. Asked every
//! time: there is nothing to tick that would stop it.
use iced::widget::{column, container};
use iced::{Element, font};
use prune_core::i18n::{Catalog, FluentValue};
use prune_core::startup::careful::Careful;

use crate::access::Item;
use crate::applications::widgets::ghost;
use crate::deep_clean::parts::{ends, sheet};
use crate::screen::geist;
use crate::uninstall::view::{Ctx, danger, label};

const WIDTH: f32 = 480.0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    pub id: String,
    pub name: String,
    pub why: Careful,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    Close,
    TurnOff,
}

/// What the entry is for, as its row says it too.
pub fn reason(catalog: &Catalog, why: Careful) -> String {
    let key = match why {
        Careful::Security => "security",
        Careful::Driver => "driver",
        Careful::Input => "input",
    };
    catalog.t(&format!("startup.careful.{key}"), &[])
}

impl Ask {
    pub fn title(&self, catalog: &Catalog) -> String {
        catalog.t("startup.careful.title", &[("name", FluentValue::from(self.name.clone()))])
    }
}

pub fn view<'a>(d: &Ask, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let heading = label(d.title(c.catalog), 20.0, p.text_primary).font(geist(font::Weight::Semibold));
    let buttons = vec![
        ghost(t("startup.add.cancel"), 12.5, true, Some(Msg::Close), p),
        danger(t("startup.recommended.turnOff"), 12.5, [9.0, 17.0], Some(Msg::TurnOff), p),
    ];
    let lines = column![
        heading,
        label(reason(c.catalog, d.why), 13.0, p.text_primary),
        label(t("startup.careful.undo"), 12.5, p.text_secondary),
        ends(buttons),
    ];
    sheet(container(lines.spacing(8)).padding(24), WIDTH, 680.0, c.glass)
}

pub fn access(d: &Ask, c: &Ctx) -> Vec<Item<Msg>> {
    let t = |key: &str| c.catalog.t(key, &[]);
    vec![
        Item::live(format!("{} {}", reason(c.catalog, d.why), t("startup.careful.undo"))),
        Item::button(t("startup.add.cancel"), Some(Msg::Close)),
        Item::button(t("startup.recommended.turnOff"), Some(Msg::TurnOff)),
    ]
}
