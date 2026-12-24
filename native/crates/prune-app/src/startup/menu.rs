//! What can be done with one entry, from a right-click or its "…", and the three
//! kinds of file the list can be saved as.
use iced::{Element, Point};
use prune_core::i18n::Catalog;
use prune_core::startup::export::Format;
use prune_core::startup::model::{Action, Item, actions};

use super::state::Msg;
use crate::applications::RowMove;
use crate::applications::menu::{DIVIDER, ITEM_HEIGHT, PAD, layer, row_of, step};
use crate::theme::Palette;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choice {
    Do(Action),
    Save(Format),
}

impl Choice {
    pub fn key(self) -> &'static str {
        match self {
            Choice::Do(Action::Run) => "startup.menu.run",
            Choice::Do(Action::End) => "startup.menu.end",
            Choice::Do(Action::Location) => "startup.menu.openLocation",
            Choice::Do(Action::Folder) => "startup.menu.openFolder",
            Choice::Do(Action::Copy) => "startup.menu.copyPath",
            Choice::Do(Action::Remove) => "startup.menu.remove",
            Choice::Save(Format::Csv) => "startup.export.csv",
            Choice::Save(Format::Html) => "startup.export.html",
            Choice::Save(Format::Txt) => "startup.export.txt",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Menu {
    /// The entry it is about; `None` for the kinds of file.
    pub id: Option<String>,
    /// What it is called to a screen reader.
    pub name: String,
    pub at: Point,
    pub items: Vec<Choice>,
    pub focused: Option<usize>,
}

impl Menu {
    pub fn of(item: &Item, at: Point) -> Menu {
        let items = actions(item).into_iter().map(Choice::Do).collect();
        Menu { id: Some(item.id.clone()), name: item.name.clone(), at, items, focused: None }
    }

    pub fn export(name: String, at: Point) -> Menu {
        let items = [Format::Csv, Format::Html, Format::Txt].map(Choice::Save).to_vec();
        Menu { id: None, name, at, items, focused: None }
    }

    pub fn step(&mut self, to: RowMove) {
        self.focused = step(self.focused, self.items.len(), to);
    }

    pub fn chosen(&self) -> Option<Choice> {
        self.items.get(self.focused?).copied()
    }

    /// A line stands above it.
    fn separated(&self, i: usize) -> bool {
        i > 0 && matches!(self.items[i], Choice::Do(Action::Location | Action::Remove))
    }

    fn height(&self) -> f32 {
        let lines = (0..self.items.len()).filter(|i| self.separated(*i)).count() as f32;
        self.items.len() as f32 * ITEM_HEIGHT + 2.0 * PAD + lines * DIVIDER
    }
}

pub fn view<'a>(menu: &'a Menu, catalog: &'a Catalog, p: &'static Palette) -> Element<'a, Msg> {
    let rows = move || {
        let row = |(i, choice): (usize, &Choice)| {
            let danger = *choice == Choice::Do(Action::Remove);
            let word = catalog.t(choice.key(), &[]);
            row_of(Msg::Choose(*choice), danger, menu.separated(i), menu.focused == Some(i), word, p)
        };
        menu.items.iter().enumerate().map(row).collect()
    };
    layer(menu.at, menu.height(), rows, Msg::CloseMenu, Msg::Nothing, p)
}
