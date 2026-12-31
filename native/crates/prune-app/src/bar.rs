//! The side bar as the person arranged it: the order of the tabs, the ones
//! hidden, the side it is on, and whether it says their names.
//!
//! An optional feature has one switch, the one More features has. The other
//! tabs are hidden by a list of their own. Settings is neither moved nor
//! hidden.

use prune_core::interface::{self, Modules};
use prune_core::settings::Settings;
use serde_json::{Value, json};

use crate::screen::Screen;

pub const ORDER_KEY: &str = "tabOrder";
pub const HIDDEN_KEY: &str = "tabsHidden";
/// `"left"` (as before) or `"right"`.
pub const SIDE_KEY: &str = "tabSide";
/// `true`: names beside the icons, always.
pub const NAMES_KEY: &str = "tabNames";

/// A window narrower than this has no room for the names and the page.
pub const NAMES_FROM: f32 = 1100.0;

/// Every screen but Settings, which is last in [`Screen::ORDER`].
pub const TABS: usize = Screen::ORDER.len() - 1;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bar {
    pub on: Modules,
    order: [Screen; TABS],
    /// A bit for each screen, by its place in [`Screen::ORDER`].
    hidden: u32,
    pub right: bool,
    pub names: bool,
}

fn own_order() -> [Screen; TABS] {
    std::array::from_fn(|i| Screen::ORDER[i])
}

/// Prune's own arrangement, with these features added.
impl From<Modules> for Bar {
    fn from(on: Modules) -> Bar {
        Bar { on, order: own_order(), hidden: 0, right: false, names: false }
    }
}

fn words<'a>(s: &'a Settings, key: &str) -> impl Iterator<Item = &'a str> {
    s.rest.get(key).and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str)
}

fn known(word: &str) -> Option<Screen> {
    Screen::ORDER[..TABS].iter().copied().find(|s| s.key() == word)
}

/// The saved order, completed: a screen it does not name goes after the one it
/// follows in Prune's own order.
fn saved_order(s: &Settings) -> [Screen; TABS] {
    let mut order: Vec<Screen> = Vec::with_capacity(TABS);
    for screen in words(s, ORDER_KEY).filter_map(known) {
        if !order.contains(&screen) {
            order.push(screen);
        }
    }
    let mut before: Option<Screen> = None;
    for screen in own_order() {
        if !order.contains(&screen) {
            let at = before.and_then(|b| order.iter().position(|o| *o == b)).map_or(0, |i| i + 1);
            order.insert(at, screen);
        }
        before = Some(screen);
    }
    order.try_into().unwrap_or_else(|_| own_order())
}

impl Bar {
    pub fn of(s: &Settings) -> Bar {
        let hidden = words(s, HIDDEN_KEY).filter_map(known).fold(0, |all, screen| all | (1 << screen.index()));
        Bar {
            on: interface::modules(s),
            order: saved_order(s),
            hidden,
            right: s.rest.get(SIDE_KEY).and_then(Value::as_str) == Some("right"),
            names: s.rest.get(NAMES_KEY) == Some(&Value::Bool(true)),
        }
    }

    /// Every tab in the person's order, shown or not.
    pub fn arranged(&self) -> [Screen; TABS] {
        self.order
    }

    pub fn shows(&self, screen: Screen) -> bool {
        match crate::features::setting(screen) {
            _ if screen == Screen::Settings => true,
            Some(_) => screen.is_on(self.on),
            None => self.hidden & (1 << screen.index()) == 0,
        }
    }

    /// The side bar's screens, from the top, Settings at the foot.
    pub fn listed(&self) -> Vec<Screen> {
        let shown = self.order.into_iter().filter(|s| self.shows(*s));
        shown.chain([Screen::Settings]).collect()
    }

    /// What Prune opens on.
    pub fn first(&self) -> Screen {
        self.listed()[0]
    }

    fn written(order: &[Screen]) -> Value {
        json!(order.iter().map(Screen::key).collect::<Vec<_>>())
    }

    /// The order with `screen` one shown tab up (`by` below zero) or down.
    pub fn moved(&self, screen: Screen, by: i8) -> Value {
        let shown: Vec<Screen> = self.order.into_iter().filter(|s| self.shows(*s)).collect();
        let target = shown.iter().position(|s| *s == screen).and_then(|at| {
            let to = at.checked_add_signed(isize::from(by.signum()))?;
            shown.get(to).copied()
        });
        match target {
            Some(target) => self.placed(screen, target),
            None => Bar::written(&self.order),
        }
    }

    /// The order with `screen` where `over` stands.
    pub fn placed(&self, screen: Screen, over: Screen) -> Value {
        let mut order = self.order.to_vec();
        let at = |order: &[Screen], s| order.iter().position(|o| *o == s);
        if let (Some(from), Some(to)) = (at(&order, screen), at(&order, over)) {
            order.remove(from);
            order.insert(to, screen);
        }
        Bar::written(&order)
    }

    /// The list of hidden tabs with `screen` in it or out of it.
    pub fn hiding(&self, screen: Screen, hide: bool) -> Value {
        let is = |s: &Screen| if *s == screen { hide } else { self.hidden & (1 << s.index()) != 0 };
        let all = Screen::ORDER[..TABS].iter().filter(|s| is(s)).map(Screen::key);
        json!(all.collect::<Vec<_>>())
    }
}
