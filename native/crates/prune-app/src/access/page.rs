//! A screen (or a dialog) as a list of plain things a screen reader can read
//! and press. The screens say what is on them with [`Item`]s, each carrying the
//! message its button sends; [`lay`] gives them ids and makes the nodes.
//!
//! An id is made from what the thing is and where it stands, not from its place
//! in the list: the reader keeps its place when something above appears, and a
//! press that arrives late can only ever reach the same button it was meant for.
use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};

use accesskit::{Action, Live, Node, NodeId, Role, Toggled};

/// Set in every id made here, and in none of the fixed ones.
const LAID: u64 = 1 << 63;

pub fn is_laid(id: NodeId) -> bool {
    id.0 & LAID != 0
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item<M> {
    role: Role,
    words: String,
    /// Which one it is, where its words do not tell.
    key: Option<String>,
    /// More about it, read after its name.
    about: String,
    toggled: Option<Toggled>,
    open: Option<bool>,
    value: Option<String>,
    live: bool,
    press: Option<M>,
    items: Vec<Item<M>>,
}

impl<M> Item<M> {
    fn of(role: Role, words: impl Into<String>) -> Item<M> {
        Item {
            role,
            words: words.into(),
            key: None,
            about: String::new(),
            toggled: None,
            open: None,
            value: None,
            live: false,
            press: None,
            items: Vec::new(),
        }
    }

    pub fn text(words: impl Into<String>) -> Item<M> {
        Item::of(Role::Label, words)
    }

    /// Words that are read out by themselves when they change. Kept in the list
    /// while empty, so that the first words are a change too.
    pub fn live(words: impl Into<String>) -> Item<M> {
        Item { live: true, ..Item::of(Role::Status, words) }
    }

    /// `None`: it is there, and cannot be pressed now.
    pub fn button(words: impl Into<String>, press: Option<M>) -> Item<M> {
        Item { press, ..Item::of(Role::Button, words) }
    }

    pub fn check(words: impl Into<String>, toggled: Toggled, press: Option<M>) -> Item<M> {
        Item { press, toggled: Some(toggled), ..Item::of(Role::CheckBox, words) }
    }

    pub fn radio(words: impl Into<String>, on: bool, press: Option<M>) -> Item<M> {
        Item { press, toggled: Some(on.into()), ..Item::of(Role::RadioButton, words) }
    }

    /// A text field. `written` is its message; the reader's text takes the place
    /// of the one in it.
    pub fn field(words: impl Into<String>, value: impl Into<String>, written: Option<M>) -> Item<M> {
        Item { press: written, value: Some(value.into()), ..Item::of(Role::SearchInput, words) }
    }

    pub fn group(words: impl Into<String>, items: Vec<Item<M>>) -> Item<M> {
        Item { items, ..Item::of(Role::Group, words) }
    }

    pub fn about(mut self, about: impl Into<String>) -> Item<M> {
        self.about = about.into();
        self
    }

    /// The mark on the choice Prune would take, said before the rest about it.
    /// `None` leaves the item as it is.
    pub fn recommended(mut self, mark: Option<String>) -> Item<M> {
        if let Some(word) = mark {
            self.about = if self.about.is_empty() { word } else { format!("{word}. {}", self.about) };
        }
        self
    }

    /// Which one it is, for things whose words can be the same or change: two
    /// programs with one name, the notices that come and go.
    pub fn keyed(mut self, key: impl Into<String>) -> Item<M> {
        self.key = Some(key.into());
        self
    }

    /// It shows or hides something: whether that is showing.
    pub fn open(mut self, open: bool) -> Item<M> {
        self.open = Some(open);
        self
    }

    pub fn map<N>(self, f: &impl Fn(M) -> N) -> Item<N> {
        Item {
            role: self.role,
            words: self.words,
            key: self.key,
            about: self.about,
            toggled: self.toggled,
            open: self.open,
            value: self.value,
            live: self.live,
            press: self.press.map(f),
            items: self.items.into_iter().map(|i| i.map(f)).collect(),
        }
    }

    fn node(&self) -> Node {
        let mut n = Node::new(self.role);
        let words = self.words.clone();
        // A reader takes text that is not a control from its value.
        if self.role == Role::Label {
            n.set_value(words);
        } else if !words.is_empty() {
            n.set_label(words);
        }
        if !self.about.is_empty() {
            n.set_description(self.about.clone());
        }
        if let Some(toggled) = self.toggled {
            n.set_toggled(toggled);
        }
        if let Some(open) = self.open {
            n.set_expanded(open);
        }
        if let Some(value) = &self.value {
            n.set_value(value.clone());
        }
        if self.live {
            n.set_live(Live::Polite);
        }
        match (self.role, &self.press) {
            (Role::Button | Role::CheckBox | Role::RadioButton | Role::SearchInput, None) => n.set_disabled(),
            (Role::SearchInput, Some(_)) => n.add_action(Action::SetValue),
            (_, Some(_)) => {
                n.add_action(Action::Click);
                match self.open {
                    Some(true) => n.add_action(Action::Collapse),
                    Some(false) => n.add_action(Action::Expand),
                    None => {}
                }
            }
            (_, None) => {}
        }
        n
    }
}

/// The items as nodes, and what a press on each means.
#[derive(Debug, Clone, PartialEq)]
pub struct Laid<M> {
    /// The ids of the items themselves, in order.
    pub top: Vec<NodeId>,
    pub nodes: Vec<(NodeId, Node)>,
    pub presses: HashMap<NodeId, M>,
}

impl<M> Default for Laid<M> {
    fn default() -> Self {
        Laid { top: Vec::new(), nodes: Vec::new(), presses: HashMap::new() }
    }
}

/// `under`: where they stand; the same things in another dialog get other ids.
pub fn lay<M>(items: Vec<Item<M>>, under: &str) -> Laid<M> {
    let mut out = Laid::default();
    let mut hasher = DefaultHasher::new();
    under.hash(&mut hasher);
    out.top = place(items, hasher.finish(), &mut out);
    out
}

fn place<M>(items: Vec<Item<M>>, parent: u64, out: &mut Laid<M>) -> Vec<NodeId> {
    let mut seen: HashMap<u64, u32> = HashMap::new();
    let mut ids = Vec::with_capacity(items.len());
    for mut item in items {
        let mut hasher = DefaultHasher::new();
        // What plain text says changes; the text is still the same one.
        let name = match &item.key {
            Some(key) => key.as_str(),
            None if matches!(item.role, Role::Label | Role::Status) => "",
            None => item.words.as_str(),
        };
        (parent, item.role as u8, name).hash(&mut hasher);
        let nth = seen.entry(hasher.finish()).or_default();
        nth.hash(&mut hasher);
        *nth += 1;
        let id = NodeId(hasher.finish() | LAID);
        let mut node = item.node();
        if !item.items.is_empty() {
            node.set_children(place(std::mem::take(&mut item.items), id.0, out));
        }
        if let Some(press) = item.press {
            out.presses.insert(id, press);
        }
        out.nodes.push((id, node));
        ids.push(id);
    }
    ids
}
