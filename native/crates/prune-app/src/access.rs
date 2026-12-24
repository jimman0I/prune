//! Screen-reader support: the window as Windows' UI Automation sees it.
//!
//! iced draws pixels and tells Windows nothing about them, so a screen reader
//! such as Narrator finds a window with no buttons, no list and no text. This
//! module keeps a second, parallel description of the screen, built from the
//! app's own state (not from iced's widgets): a [`Snapshot`] of plain strings
//! and flags, turned into an AccessKit tree, which AccessKit's Windows adapter
//! hands to UI Automation when (and only when) an assistive tool asks.
//!
//! In it: the window, the navigation rail, on the Applications screen its
//! heading, search box, filter chips and the table of programs, and all of the
//! Deep Clean screen and its dialogs (see [`page`]). Not yet: bounding
//! rectangles (so no highlight following), the rest of Applications and its
//! dialogs, and the other screens.
//!
//! The snapshot is rebuilt after every update, so the first time a screen
//! reader connects the current tree is already there to give it.

use accesskit::{Action, Node, NodeId, Role, TreeId, TreeInfo, TreeUpdate};

pub mod page;

pub use page::{Item, Laid, lay};

/// One program in the table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowSnap {
    pub name: String,
    pub size: String,
    pub publisher: String,
    pub ticked: bool,
}

/// The column words, in the table's order.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Columns {
    pub name: String,
    pub size: String,
    pub publisher: String,
}

/// Everything the tree is made from.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapshot {
    pub title: String,
    /// Rail items: the word and whether it is the open screen.
    pub nav: Vec<(String, bool)>,
    pub heading: String,
    /// The line under the heading ("239 installed applications, 357 GB").
    pub summary: String,
    pub search_label: String,
    pub search_text: String,
    /// Filter chips: the word (with its count) and whether it is chosen.
    pub filters: Vec<(String, bool)>,
    pub columns: Columns,
    pub rows: Vec<RowSnap>,
    /// The list is still loading: say so instead of showing an empty table.
    pub loading: Option<String>,
    /// Which nav item (index) is open, for the focus.
    pub applications_open: bool,
    /// What a screen that describes itself has under its heading, or what the
    /// open dialog has: the nodes, and which of them are its own children.
    pub page: Vec<(NodeId, Node)>,
    pub page_top: Vec<NodeId>,
    /// The open dialog's title. Nothing behind it is told of or can be pressed.
    pub dialog: Option<String>,
}

const ROOT: NodeId = NodeId(1);
const NAV: NodeId = NodeId(2);
const MAIN: NodeId = NodeId(3);
const HEADING: NodeId = NodeId(4);
const SUMMARY: NodeId = NodeId(5);
const SEARCH: NodeId = NodeId(6);
const FILTERS: NodeId = NodeId(7);
const TABLE: NodeId = NodeId(8);
const HEADER_ROW: NodeId = NodeId(9);
const LOADING: NodeId = NodeId(10);
const DIALOG: NodeId = NodeId(11);
const NAV_BASE: u64 = 100;
const FILTER_BASE: u64 = 200;
const HEADER_CELL_BASE: u64 = 300;
/// Row `i` is `ROW_BASE + i * 4`, its three cells the next three ids.
const ROW_BASE: u64 = 1000;

/// Subscriptions the app always has running because of screen-reader support:
/// the channel a screen reader's presses arrive on. It has no timer and does no
/// work until a press comes, so it is not what the "nothing ticks at rest"
/// tests guard against; they expect exactly this many and no more.
pub const RESIDENT_SUBSCRIPTIONS: usize = if cfg!(windows) { 1 } else { 0 };

/// What a screen reader asked the app to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Command {
    /// Open the Nth rail item.
    Nav(usize),
    /// Choose the Nth filter chip.
    Filter(usize),
    /// Press this thing of the page (or the dialog).
    Press(NodeId),
    /// Put this text in this field of the page.
    Write(NodeId, String),
}

/// What pressing node `id` means, if it is a button the tree offers.
pub fn decode(id: NodeId) -> Option<Command> {
    match id.0 {
        _ if page::is_laid(id) => Some(Command::Press(id)),
        n if (NAV_BASE..FILTER_BASE).contains(&n) => Some(Command::Nav((n - NAV_BASE) as usize)),
        n if (FILTER_BASE..HEADER_CELL_BASE).contains(&n) => Some(Command::Filter((n - FILTER_BASE) as usize)),
        _ => None,
    }
}

/// Rows beyond this are left out: a list this long is searched, not read.
pub const MAX_ROWS: usize = 5000;

/// A piece of plain text: its words are its value, which is what a screen
/// reader reads for text that is not a control.
fn text(words: impl Into<String>) -> Node {
    let mut n = Node::new(Role::Label);
    n.set_value(words.into());
    n
}

fn node(role: Role, label: impl Into<String>) -> Node {
    let mut n = Node::new(role);
    let label = label.into();
    if !label.is_empty() {
        n.set_label(label);
    }
    n
}

/// The tree for `snap`: always complete, so it can be both the first tree a
/// screen reader is given and every update after it.
pub fn tree(snap: &Snapshot) -> TreeUpdate {
    let mut nodes: Vec<(NodeId, Node)> = snap.page.clone();
    if let Some(title) = &snap.dialog {
        let mut dialog = node(Role::Dialog, title.clone());
        dialog.set_modal();
        dialog.add_action(Action::Focus);
        dialog.set_children(snap.page_top.clone());
        nodes.push((DIALOG, dialog));
        // The reader is taken to it, and back when it closes.
        return whole(snap, nodes, vec![DIALOG], DIALOG);
    }

    // Navigation.
    let mut nav_children = Vec::new();
    for (i, (word, open)) in snap.nav.iter().enumerate() {
        let id = NodeId(NAV_BASE + i as u64);
        let mut button = node(Role::Button, word.clone());
        button.add_action(Action::Click);
        if *open {
            button.set_selected(true);
        }
        nodes.push((id, button));
        nav_children.push(id);
    }
    let mut nav = node(Role::Navigation, "");
    nav.set_children(nav_children);
    nodes.push((NAV, nav));

    // The screen.
    let mut main_children = vec![HEADING];
    let mut heading = node(Role::Heading, snap.heading.clone());
    heading.set_level(1);
    nodes.push((HEADING, heading));
    if !snap.summary.is_empty() {
        nodes.push((SUMMARY, text(snap.summary.clone())));
        main_children.push(SUMMARY);
    }

    if snap.applications_open {
        let mut search = node(Role::SearchInput, snap.search_label.clone());
        search.set_value(snap.search_text.clone());
        nodes.push((SEARCH, search));
        main_children.push(SEARCH);

        let mut chips = Vec::new();
        for (i, (word, on)) in snap.filters.iter().enumerate() {
            let id = NodeId(FILTER_BASE + i as u64);
            let mut chip = node(Role::Button, word.clone());
            chip.add_action(Action::Click);
            chip.set_toggled(accesskit::Toggled::from(*on));
            nodes.push((id, chip));
            chips.push(id);
        }
        let mut group = node(Role::Group, "");
        group.set_children(chips);
        nodes.push((FILTERS, group));
        main_children.push(FILTERS);

        if let Some(words) = &snap.loading {
            nodes.push((LOADING, text(words.clone())));
            main_children.push(LOADING);
        } else {
            let shown = &snap.rows[..snap.rows.len().min(MAX_ROWS)];
            let mut table = node(Role::Table, "");
            table.set_row_count(shown.len() + 1);
            table.set_column_count(3);
            let mut table_children = vec![HEADER_ROW];

            let header_ids: Vec<NodeId> = (0..3).map(|c| NodeId(HEADER_CELL_BASE + c)).collect();
            for (id, word) in header_ids.iter().zip([&snap.columns.name, &snap.columns.size, &snap.columns.publisher]) {
                nodes.push((*id, node(Role::ColumnHeader, word.clone())));
            }
            let mut header = node(Role::Row, "");
            header.set_children(header_ids);
            nodes.push((HEADER_ROW, header));

            for (i, row) in shown.iter().enumerate() {
                let base = ROW_BASE + i as u64 * 4;
                let row_id = NodeId(base);
                let cells = [(row.name.as_str(), 1u64), (row.size.as_str(), 2), (row.publisher.as_str(), 3)];
                let mut cell_ids = Vec::new();
                for (text, k) in cells {
                    let id = NodeId(base + k);
                    nodes.push((id, node(Role::Cell, text)));
                    cell_ids.push(id);
                }
                let mut r = node(Role::Row, row.name.clone());
                r.set_children(cell_ids);
                if row.ticked {
                    r.set_selected(true);
                }
                nodes.push((row_id, r));
                table_children.push(row_id);
            }
            table.set_children(table_children);
            nodes.push((TABLE, table));
            main_children.push(TABLE);
        }
    }

    main_children.extend(&snap.page_top);

    let mut main = node(Role::Main, "");
    main.set_children(main_children);
    nodes.push((MAIN, main));
    whole(snap, nodes, vec![NAV, MAIN], ROOT)
}

fn whole(snap: &Snapshot, mut nodes: Vec<(NodeId, Node)>, children: Vec<NodeId>, focus: NodeId) -> TreeUpdate {
    let mut root = node(Role::Window, snap.title.clone());
    root.set_children(children);
    nodes.push((ROOT, root));

    TreeUpdate {
        nodes,
        tree: Some(TreeInfo { toolkit_name: Some("Prune".into()), ..TreeInfo::new(ROOT) }),
        tree_id: TreeId::ROOT,
        focus,
    }
}

// ------------------------------------------------------------------ Windows

#[cfg(windows)]
mod host {
    use std::cell::RefCell;

    use std::sync::Mutex;

    use accesskit::{Action, ActionData, ActionHandler, ActionRequest, ActivationHandler, TreeUpdate};
    use accesskit_windows::SubclassingAdapter;
    use iced::Subscription;
    use iced::futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
    use windows::Win32::Foundation::HWND;

    use super::{Command, decode};

    /// Where a screen reader's presses go: the app's subscription reads them.
    /// Presses arrive on whatever thread Windows chooses, so they are queued.
    static COMMANDS: Mutex<Option<UnboundedSender<Command>>> = Mutex::new(None);

    thread_local! {
        /// The newest complete tree: what a screen reader that connects now is given.
        static LATEST: RefCell<Option<TreeUpdate>> = const { RefCell::new(None) };
        static ADAPTER: RefCell<Option<SubclassingAdapter>> = const { RefCell::new(None) };
    }

    struct Activation;

    impl ActivationHandler for Activation {
        fn request_initial_tree(&mut self) -> Option<TreeUpdate> {
            LATEST.with(|l| l.borrow().clone())
        }
    }

    struct Actions;

    impl ActionHandler for Actions {
        fn do_action(&mut self, request: ActionRequest) {
            let id = request.target_node;
            let command = match (request.action, request.data) {
                (Action::Click | Action::Expand | Action::Collapse, _) => decode(id),
                (Action::SetValue, Some(ActionData::Value(text))) => Some(Command::Write(id, text.into())),
                _ => None,
            };
            let Some(command) = command else { return };
            if let Ok(guard) = COMMANDS.lock()
                && let Some(sender) = guard.as_ref()
            {
                let _ = sender.unbounded_send(command);
            }
        }
    }

    fn open_channel() -> UnboundedReceiver<Command> {
        let (sender, receiver) = unbounded();
        if let Ok(mut slot) = COMMANDS.lock() {
            *slot = Some(sender);
        }
        receiver
    }

    /// What a screen reader pressed, as the app's messages.
    pub fn commands() -> Subscription<Command> {
        Subscription::run(open_channel)
    }

    /// Attaches to the window. Must run on the window's thread, before it is
    /// first shown.
    pub fn attach(hwnd: HWND) {
        ADAPTER.with(|a| {
            let mut a = a.borrow_mut();
            if a.is_none() {
                *a = Some(SubclassingAdapter::new(hwnd, Activation, Actions));
            }
        });
    }

    /// Keeps the newest tree, and sends it on if a screen reader is listening.
    pub fn publish(update: TreeUpdate) {
        LATEST.with(|l| *l.borrow_mut() = Some(update.clone()));
        ADAPTER.with(|a| {
            if let Some(adapter) = a.borrow_mut().as_mut()
                && let Some(events) = adapter.update_if_active(|| update)
            {
                events.raise();
            }
        });
    }
}

#[cfg(windows)]
pub use host::{attach, commands, publish};

#[cfg(not(windows))]
pub fn commands() -> iced::Subscription<Command> {
    iced::Subscription::none()
}
