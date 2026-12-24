//! What can be done with one file or folder on the Disk Map: a right-click or its
//! "…" (3.x `diskMapMenuItems`). Nothing is moved from a saved or remembered scan:
//! what is on the drive now may be something else.
use iced::{Element, Point};
use prune_core::i18n::Catalog;

use super::state::{Msg, Subject};
use crate::applications::RowMove;
use crate::applications::menu::{DIVIDER, ITEM_HEIGHT, PAD, layer, row_of, step};
use crate::theme::Palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Reveal,
    CopyPath,
    Properties,
    Exclude,
    Quarantine,
}

impl Action {
    pub fn key(self) -> &'static str {
        match self {
            Action::Reveal => "diskMap.contextMenu.openInExplorer",
            Action::CopyPath => "diskMap.contextMenu.copyPath",
            Action::Properties => "diskMapV3.menu.properties",
            Action::Exclude => "diskMapV3.menu.exclude",
            Action::Quarantine => "diskMap.contextMenu.moveToQuarantineMenu",
        }
    }

    fn danger(self) -> bool {
        self == Action::Quarantine
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Menu {
    pub subject: Subject,
    pub at: Point,
    pub items: Vec<Action>,
    pub focused: Option<usize>,
}

impl Menu {
    pub fn new(subject: Subject, at: Point, old: bool) -> Menu {
        let mut items = vec![Action::Reveal, Action::CopyPath, Action::Properties];
        if subject.is_folder {
            items.push(Action::Exclude);
        }
        if !old {
            items.push(Action::Quarantine);
        }
        Menu { subject, at, items, focused: None }
    }

    pub fn step(&mut self, to: RowMove) {
        self.focused = step(self.focused, self.items.len(), to);
    }

    pub fn chosen(&self) -> Option<Action> {
        self.items.get(self.focused?).copied()
    }

    fn height(&self) -> f32 {
        let dividers = self.items.iter().filter(|i| i.danger()).count() as f32;
        self.items.len() as f32 * ITEM_HEIGHT + 2.0 * PAD + dividers * DIVIDER
    }
}

pub fn view<'a>(menu: &'a Menu, catalog: &'a Catalog, p: &'static Palette) -> Element<'a, Msg> {
    let rows = move || {
        let row = |(i, action): (usize, &Action)| {
            let danger = action.danger();
            row_of(Msg::Choose(*action), danger, danger, menu.focused == Some(i), catalog.t(action.key(), &[]), p)
        };
        menu.items.iter().enumerate().map(row).collect()
    };
    layer(menu.at, menu.height(), rows, Msg::CloseMenu, Msg::Nothing, p)
}
