//! The menu a right-click on a row opens (3.x `rowMenuItems` in
//! `ProgramList.jsx` and `ContextMenu.jsx`).
//!
//! Nothing here is new behaviour: every choice hands the row to the message
//! its own button already sends, so a removal opens the same review dialog and
//! removes nothing by itself. An item with nothing to act on is left out
//! rather than shown dead, and the removal goes last, set apart, in the danger
//! colour: a stray arrow key reaches it last.
//!
//! The menu opens with the keyboard on the menu itself, never on an item, so
//! one Enter straight after the click chooses nothing. Down enters at the top,
//! Up at the bottom; Up, Down, Home and End move and wrap.

use iced::widget::{Space, button, column, container, mouse_area, pin, responsive, stack};
use iced::{Background, Border, Element, Length, Padding, Point, Size, alignment};

use prune_core::programs::hidden::program_hide_key;
use prune_core::programs::model::{Program, Source};

use super::widgets::plain;
use super::{Msg, RowMove};
use crate::screen::geist;
use crate::theme::Palette;

pub const WIDTH: f32 = 210.0;
pub const ITEM_HEIGHT: f32 = 34.0;
/// `py-1.5` around the list.
pub const PAD: f32 = 6.0;
/// What a divider adds above an item: its margin, its line, the taller padding.
pub const DIVIDER: f32 = 9.0;
/// Kept off the window's edge.
pub const MARGIN: f32 = 8.0;

/// What a choice does. Each maps to a message the row's own buttons use.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    OpenFolder,
    Properties,
    CopyCommand,
    DeleteTrace,
    Hide,
    Unhide,
    /// A registry program's Uninstall, or its Force remove when it is broken.
    Uninstall,
    ForceRemove,
    TurnOff,
    /// Chocolatey package, Windows update, or a Chocolatey uninstall beside a
    /// program's own.
    SourceUninstall,
    ChocoUninstall,
    StoreUninstall,
    Leftover,
    InWindows,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Item {
    pub action: Action,
    /// The Fluent key of the label.
    pub key: &'static str,
    pub danger: bool,
    /// A divider above it.
    pub separated: bool,
}

fn item(action: Action, key: &'static str, danger: bool) -> Item {
    Item { action, key, danger, separated: false }
}

/// What a right-click on `program` offers, in order. `has_trace` is whether
/// the install monitor recorded it; `hidden` whether it is hidden now.
pub fn items(program: &Program, has_trace: bool, hidden: bool) -> Vec<Item> {
    let mut list: Vec<Item> = Vec::new();

    if program.install_location.is_some() {
        list.push(item(Action::OpenFolder, "applications.openFolder", false));
    }
    // Windows' own sheet for the program's main executable: only for a
    // registry program that names somewhere to look. A Store app's files are
    // locked away, an extension has no executable, and features and updates
    // are not files at all.
    if program.source == Source::Registry && (program.install_location.is_some() || program.display_icon.is_some()) {
        list.push(item(Action::Properties, "propertiesV1.button", false));
    }
    if program.uninstall_string.is_some() && !matches!(program.source, Source::Store | Source::Extension) {
        list.push(item(Action::CopyCommand, "applications.copyUninstallCommand", false));
    }
    // Forgetting what the install monitor recorded changes nothing on the machine.
    if has_trace {
        list.push(item(Action::DeleteTrace, "uninstallerV3.monitor.menuDelete", false));
    }
    // Out of the list, not off the machine: its own group, because it is
    // about the list rather than the program.
    if program_hide_key(program).is_some() {
        let (action, key) =
            if hidden { (Action::Unhide, "hiddenProgramsV1.unhide") } else { (Action::Hide, "hiddenProgramsV1.hide") };
        list.push(Item { separated: !list.is_empty(), ..item(action, key, false) });
    }

    let mut removal: Vec<Item> = Vec::new();
    match program.source {
        Source::Feature if program.feature_protected => {}
        Source::Feature => removal.push(item(Action::TurnOff, "sourcesV4.actions.turnOff", true)),
        Source::Update | Source::Chocolatey => {
            removal.push(item(Action::SourceUninstall, "applications.uninstall", true));
        }
        Source::OtherUser => {
            if program.install_location.is_some() {
                removal.push(item(Action::Leftover, "sourcesV4.actions.remove", true));
            }
        }
        Source::Unregistered => removal.push(item(Action::Leftover, "sourcesV4.actions.remove", true)),
        Source::Store if program.non_removable == Some(true) => {
            removal.push(item(Action::InWindows, "applications.inWindows.button", false));
        }
        Source::Store => removal.push(item(Action::StoreUninstall, "applications.uninstall", true)),
        Source::Extension => {}
        Source::Registry if program.is_orphaned() => {
            removal.push(item(Action::ForceRemove, "applications.forceRemove", true));
        }
        Source::Registry => removal.push(item(Action::Uninstall, "applications.uninstall", true)),
    }
    // A program a package installed keeps its own uninstaller as the main
    // way; Chocolatey's is offered beside it, which keeps the package record true.
    if program.chocolatey_id.is_some() && program.source != Source::Chocolatey {
        removal.push(item(Action::ChocoUninstall, "sourcesV4.actions.chocoUninstall", true));
    }
    // A divider above a lone item would separate it from nothing.
    if !list.is_empty() {
        for r in &mut removal {
            r.separated = true;
        }
    }
    list.extend(removal);
    list
}

impl Action {
    /// The message the row's own button sends for this choice.
    pub fn message(self, program: &Program) -> Msg {
        let id = program.id.clone();
        match self {
            Action::OpenFolder => Msg::OpenFolder(program.install_location.clone().unwrap_or_default()),
            Action::Properties => Msg::Properties(id),
            Action::CopyCommand => Msg::CopyCommand(id),
            Action::DeleteTrace => Msg::DeleteTrace(id),
            Action::Hide => Msg::SetHidden(id, true),
            Action::Unhide => Msg::SetHidden(id, false),
            Action::Uninstall => Msg::Uninstall(id),
            Action::ForceRemove => Msg::ForceRemove(id),
            Action::TurnOff | Action::SourceUninstall | Action::ChocoUninstall => Msg::RemoveSource(id),
            Action::StoreUninstall => Msg::RemoveStore(id),
            Action::Leftover => Msg::RemoveLeftover(id),
            Action::InWindows => Msg::InWindows,
        }
    }
}

/// An open menu: the row it is for, where it opened, and the choice the
/// keyboard is on (none until an arrow key steps in).
#[derive(Debug, Clone, PartialEq)]
pub struct Menu {
    pub id: String,
    pub at: Point,
    pub items: Vec<Item>,
    pub focused: Option<usize>,
}

impl Menu {
    pub fn new(program: &Program, at: Point, has_trace: bool, hidden: bool) -> Option<Menu> {
        let items = items(program, has_trace, hidden);
        // A row with nothing to offer (a feature Windows depends on) opens no
        // empty menu.
        (!items.is_empty()).then(|| Menu { id: program.id.clone(), at, items, focused: None })
    }

    pub fn height(&self) -> f32 {
        let dividers = self.items.iter().filter(|i| i.separated).count() as f32;
        self.items.len() as f32 * ITEM_HEIGHT + 2.0 * PAD + dividers * DIVIDER
    }

    pub fn corner(&self, window: Size) -> Point {
        corner(self.at, self.height(), window)
    }

    /// An arrow key, Home or End: Down steps in at the top and Up at the
    /// bottom; both wrap.
    pub fn step(&mut self, to: RowMove) {
        self.focused = step(self.focused, self.items.len(), to);
    }
}

/// Where a menu's top-left corner goes: at the pointer, pulled back inside the
/// window when it would hang off an edge. A menu whose items are off the screen is
/// a menu with no items.
pub fn corner(at: Point, height: f32, window: Size) -> Point {
    let left = at.x.min(window.width - WIDTH - MARGIN).max(MARGIN);
    let top = at.y.min(window.height - height - MARGIN).max(MARGIN);
    Point::new(left, top)
}

/// Where the keyboard goes next in a menu of `n`.
pub fn step(focused: Option<usize>, n: usize, to: RowMove) -> Option<usize> {
    if n == 0 {
        return None;
    }
    Some(match (to, focused) {
        (RowMove::Home, _) => 0,
        (RowMove::End, _) => n - 1,
        (RowMove::Down, None) => 0,
        (RowMove::Down, Some(i)) => (i + 1) % n,
        (RowMove::Up, None) => n - 1,
        (RowMove::Up, Some(i)) => (i + n - 1) % n,
    })
}

/// The menu over the page: a transparent layer that closes it on any press
/// outside, and the menu itself at the pointer.
pub fn view<'a>(menu: &'a Menu, label: impl Fn(&str) -> String + 'a, p: &'static Palette) -> Element<'a, Msg> {
    let rows = move || {
        let row = |(i, it): (usize, &Item)| {
            row_of(Msg::MenuPick(i), it.danger, it.separated, menu.focused == Some(i), label(it.key), p)
        };
        menu.items.iter().enumerate().map(row).collect()
    };
    layer(menu.at, menu.height(), rows, Msg::CloseMenu, Msg::MenuIgnore, p)
}

/// Any menu over a page: `rows` at `at`, and what a press beside it or on its edge
/// says.
pub fn layer<'a, M: Clone + 'a>(
    at: Point,
    height: f32,
    rows: impl Fn() -> Vec<Element<'a, M>> + 'a,
    close: M,
    ignore: M,
    p: &'static Palette,
) -> Element<'a, M> {
    responsive(move |window| {
        let backdrop = mouse_area(Space::new().width(Length::Fill).height(Length::Fill))
            .on_press(close.clone())
            .on_right_press(close.clone());
        let list = column(rows()).width(Length::Fill).padding(Padding::from([PAD, 0.0]));
        let panel = container(list).width(WIDTH).style(move |_| crate::rail::glass(p, true));
        let at = corner(at, height, window);
        stack![backdrop, pin(mouse_area(panel).on_press(ignore.clone())).x(at.x).y(at.y)].into()
    })
    .into()
}

pub fn row_of<'a, M: Clone + 'a>(
    pick: M,
    danger: bool,
    separated: bool,
    focused: bool,
    word: String,
    p: &'static Palette,
) -> Element<'a, M> {
    let b = button(
        container(plain(word, 12.5).font(geist(iced::font::Weight::Normal)))
            .height(Length::Fill)
            .align_y(alignment::Vertical::Center),
    )
    .width(Length::Fill)
    .height(ITEM_HEIGHT)
    .padding([0.0, 14.0])
    .on_press(pick)
    .style(move |_, status| {
        let hot = focused || matches!(status, button::Status::Hovered | button::Status::Pressed);
        let (background, ink) = match (danger, hot) {
            (true, true) => (Some(Background::Color(p.danger_soft)), p.danger_ink),
            (true, false) => (None, p.danger_ink),
            (false, true) => (Some(Background::Color(p.surface_hover)), p.text_primary),
            (false, false) => (None, p.text_secondary),
        };
        button::Style { background, text_color: ink, border: Border::default(), ..button::Style::default() }
    });
    if separated {
        let line = container(Space::new().width(Length::Fill).height(1)).width(Length::Fill).style(move |_| {
            container::Style { background: Some(Background::Color(p.border_subtle)), ..container::Style::default() }
        });
        let rule = column![Space::new().height(4), line];
        column![rule, container(b).padding(Padding { top: 4.0, ..Padding::ZERO })].into()
    } else {
        b.into()
    }
}
