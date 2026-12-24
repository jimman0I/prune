//! The question before copies are moved to Quarantine.
use iced::widget::{column, container};
use iced::{Element, font};
use prune_core::i18n::{Catalog, FluentValue, count};
use prune_core::programs::view::format_bytes;

use crate::applications::widgets::ghost;
use crate::deep_clean::parts::{ends, sheet};
use crate::screen::geist;
use crate::uninstall::view::{Ctx, danger, label};

const WIDTH: f32 = 480.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Confirm {
    pub count: usize,
    pub bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    Close,
    Confirm,
}

impl Confirm {
    pub fn label(&self, catalog: &Catalog) -> String {
        catalog.t("duplicates.modal.label", &[])
    }

    pub fn heading(&self, catalog: &Catalog) -> String {
        catalog.t("duplicates.modal.heading", &[("count", count(self.count))])
    }

    pub fn body(&self, c: &Ctx) -> String {
        c.catalog.t("duplicates.modal.body", &[("a", FluentValue::from(format_bytes(Some(self.bytes), c.units)))])
    }
}

pub fn view<'a>(d: &Confirm, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let heading = label(d.heading(c.catalog), 20.0, p.text_primary).font(geist(font::Weight::Semibold));
    let buttons = vec![
        ghost(t("duplicates.modal.cancel"), 12.5, true, Some(Msg::Close), p),
        danger(t("duplicates.modal.confirmButton"), 12.5, [9.0, 17.0], Some(Msg::Confirm), p),
    ];
    let lines = column![heading, label(d.body(&c), 12.5, p.text_secondary), ends(buttons)].spacing(8);
    sheet(container(lines).padding(24), WIDTH, 680.0, c.glass)
}
