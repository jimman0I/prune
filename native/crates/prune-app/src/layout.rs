//! What Edit layout keeps: the order of a screen's cards, columns and groups,
//! which are hidden, and which cards are half width. In `settings.json`:
//! `"layout": {"dashboard": {"cards": {"order": [], "hidden": [], "half": []}}}`.
//! What is not saved there is Prune's own.

use prune_core::settings::Settings;
use serde_json::{Map, Value};

use crate::screen::Screen;

pub const KEY: &str = "layout";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    Cards,
    Columns,
    Groups,
}

impl Part {
    fn word(self) -> &'static str {
        match self {
            Part::Cards => "cards",
            Part::Columns => "columns",
            Part::Groups => "groups",
        }
    }
}

/// One thing that can be arranged: how it is kept, and the key of its name.
#[derive(Debug, PartialEq, Eq)]
pub struct Piece {
    pub id: &'static str,
    pub name: &'static str,
}

const fn piece(id: &'static str, name: &'static str) -> Piece {
    Piece { id, name }
}

static DASHBOARD_CARDS: [Piece; 7] = [
    piece("actions", "layout.actions"),
    piece("space", "dashboard.space.heading"),
    piece("largest", "dashboard.largest.heading"),
    piece("clean", "dashboardQolV3.clean.title"),
    piece("waiting", "nav.startup"),
    piece("checks", "layout.checks"),
    piece("activity", "dashboard.recentActivity.title"),
];

/// The Applications table's columns that can go. The name and the buttons
/// stay.
static APPLICATION_COLUMNS: [Piece; 7] = [
    piece("size", "applications.columns.size"),
    piece("version", "applications.columns.version"),
    piece("type", "applications.columns.type"),
    piece("installed", "applications.columns.installed"),
    piece("new", "applications.columns.new"),
    piece("company", "applications.columns.company"),
    piece("website", "applications.columns.website"),
];

/// The Startup table's columns that can go. The name and the menu stay.
static STARTUP_COLUMNS: [Piece; 4] = [
    piece("command", "startup.columns.command"),
    piece("description", "startup.columns.description"),
    piece("publisher", "startup.columns.publisher"),
    piece("status", "startup.columns.status"),
];

/// The Disk Map's panels. The list and the map can be small or large.
static DISK_PANELS: [Piece; 3] =
    [piece("table", "layout.table"), piece("types", "diskMap.extensionPanel.header"), piece("map", "layout.map")];

/// The Disk Map list's columns beside the folder's name. A name with no dot
/// is said as it is.
static DISK_COLUMNS: [Piece; 7] = [
    piece("percent", "%"),
    piece("size", "diskMap.folderTable.columns.size"),
    piece("allocated", "diskMapV3.columns.allocated"),
    piece("items", "diskMap.folderTable.columns.items"),
    piece("files", "diskMap.folderTable.columns.files"),
    piece("folders", "diskMap.folderTable.columns.folders"),
    piece("modified", "diskMap.folderTable.columns.modified"),
];

/// How tall a panel is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Sizing {
    Small,
    #[default]
    Medium,
    Large,
}

/// Whether the panel `id` of `screen` can be made small or large.
pub fn sizable(screen: Screen, id: &str) -> bool {
    screen == Screen::DiskMap && matches!(id, "table" | "map")
}

/// What `screen` has of `part`, in Prune's own order.
pub fn pieces(screen: Screen, part: Part) -> &'static [Piece] {
    match (screen, part) {
        (Screen::Dashboard, Part::Cards) => &DASHBOARD_CARDS,
        (Screen::Applications, Part::Columns) => &APPLICATION_COLUMNS,
        (Screen::Startup, Part::Columns) => &STARTUP_COLUMNS,
        (Screen::DiskMap, Part::Cards) => &DISK_PANELS,
        (Screen::DiskMap, Part::Columns) => &DISK_COLUMNS,
        _ => &[],
    }
}

/// Whether `screen` has anything Edit layout can change. The groups of Deep
/// Clean and Startup are read from the PC, so they are not pieces.
pub fn arrangeable(screen: Screen) -> bool {
    screen == Screen::DeepClean || [Part::Cards, Part::Columns].into_iter().any(|part| !pieces(screen, part).is_empty())
}

/// A piece where it is now.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Placed {
    pub piece: &'static Piece,
    pub hidden: bool,
    pub half: bool,
    pub size: Sizing,
}

fn saved<'a>(settings: &'a Settings, screen: Screen, part: Part, list: &str) -> Vec<&'a str> {
    let at = settings.rest.get(KEY).and_then(|all| all.get(screen.key())?.get(part.word())?.get(list));
    at.and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_str).collect()
}

/// `own`, Prune's order, as the saved order has it. One the saved order does
/// not know, being newer than it, goes after its neighbour in Prune's own.
pub fn ordered<'a>(own: &[&'a str], saved: &[&str]) -> Vec<&'a str> {
    let mut order: Vec<&str> = Vec::new();
    for id in saved {
        if let Some(mine) = own.iter().find(|o| *o == id).filter(|o| !order.contains(o)) {
            order.push(mine);
        }
    }
    for (i, id) in own.iter().enumerate() {
        if order.contains(id) {
            continue;
        }
        let before = own[..i].iter().rev().find_map(|p| order.iter().position(|o| o == p));
        order.insert(before.map_or(0, |at| at + 1), id);
    }
    order
}

/// Everything of a kind, in the person's order.
pub fn arranged(settings: &Settings, screen: Screen, part: Part) -> Vec<Placed> {
    let own = pieces(screen, part);
    let ids: Vec<&'static str> = own.iter().map(|p| p.id).collect();
    let hidden = saved(settings, screen, part, "hidden");
    let half = saved(settings, screen, part, "half");
    let (small, large) = (saved(settings, screen, part, "small"), saved(settings, screen, part, "large"));
    let size = move |id: &str| match () {
        () if small.contains(&id) => Sizing::Small,
        () if large.contains(&id) => Sizing::Large,
        () => Sizing::Medium,
    };
    ordered(&ids, &saved(settings, screen, part, "order"))
        .into_iter()
        .filter_map(|id| own.iter().find(|p| p.id == id))
        .map(|piece| {
            let (hidden, half) = (hidden.contains(&piece.id), half.contains(&piece.id));
            Placed { piece, hidden, half, size: size(piece.id) }
        })
        .collect()
}

/// The groups of a list in the person's order. `own` is what there is today,
/// as Prune orders it.
pub fn group_order<'a>(settings: &Settings, screen: Screen, own: &[&'a str]) -> Vec<&'a str> {
    ordered(own, &saved(settings, screen, Part::Groups, "order"))
}

/// The group `id` past the one above (`-1`) or below (`1`) it. `visible` are
/// the ones on screen: a group put away is stepped over.
pub fn moved_group(settings: &Settings, screen: Screen, own: &[&str], visible: &[&str], id: &str, by: i8) -> Value {
    let mut order = group_order(settings, screen, own);
    let at = visible.iter().position(|v| *v == id);
    let past = at.and_then(|at| visible.get(at.checked_add_signed(by.into())?));
    if let (Some(from), Some(to)) =
        (order.iter().position(|o| *o == id), past.and_then(|past| order.iter().position(|o| o == past)))
    {
        let taken = order.remove(from);
        order.insert(to, taken);
    }
    if order == own {
        order.clear();
    }
    with(settings, screen, Part::Groups, "order", order)
}

/// The ones that show, in order.
pub fn shown(settings: &Settings, screen: Screen, part: Part) -> Vec<&'static str> {
    arranged(settings, screen, part).into_iter().filter(|p| !p.hidden).map(|p| p.piece.id).collect()
}

/// Whether anything of `screen` is not as Prune has it.
pub fn changed(settings: &Settings, screen: Screen) -> bool {
    let regrouped = !saved(settings, screen, Part::Groups, "order").is_empty();
    regrouped
        || [Part::Cards, Part::Columns].into_iter().any(|part| {
            let now = arranged(settings, screen, part);
            now.iter().any(|p| p.hidden || p.half || p.size != Sizing::Medium)
                || !now.iter().map(|p| p.piece).eq(pieces(screen, part))
        })
}

/// The whole saved value with one list of one screen set; an empty one is
/// taken out, with whatever that leaves empty.
fn with(settings: &Settings, screen: Screen, part: Part, list: &str, ids: Vec<&str>) -> Value {
    let object = |v: Option<&Value>| v.and_then(Value::as_object).cloned().unwrap_or_default();
    let mut all = object(settings.rest.get(KEY));
    let mut on_screen = object(all.get(screen.key()));
    let mut of_part = object(on_screen.get(part.word()));
    if ids.is_empty() {
        of_part.remove(list);
    } else {
        of_part.insert(list.to_owned(), ids.into_iter().collect());
    }
    let put = |map: &mut Map<String, Value>, key: &str, value: Map<String, Value>| {
        if value.is_empty() {
            map.remove(key);
        } else {
            map.insert(key.to_owned(), Value::Object(value));
        }
    };
    put(&mut on_screen, part.word(), of_part);
    put(&mut all, screen.key(), on_screen);
    Value::Object(all)
}

/// `id` one place up (`-1`) or down (`1`).
pub fn moved(settings: &Settings, screen: Screen, part: Part, id: &str, by: i8) -> Value {
    let mut order: Vec<&str> = arranged(settings, screen, part).iter().map(|p| p.piece.id).collect();
    if let Some(at) = order.iter().position(|o| *o == id) {
        let to = at.saturating_add_signed(by.into()).min(order.len() - 1);
        let taken = order.remove(at);
        order.insert(to, taken);
    }
    // Back in Prune's own order, nothing needs keeping.
    if order.iter().copied().eq(pieces(screen, part).iter().map(|p| p.id)) {
        order.clear();
    }
    with(settings, screen, part, "order", order)
}

fn flipped(settings: &Settings, screen: Screen, part: Part, list: &str, id: &str) -> Value {
    let mut ids = saved(settings, screen, part, list);
    match ids.iter().position(|o| *o == id) {
        Some(at) => drop(ids.remove(at)),
        None => ids.push(id),
    }
    with(settings, screen, part, list, ids)
}

/// Hides `id`, or shows it again.
pub fn hiding(settings: &Settings, screen: Screen, part: Part, id: &str) -> Value {
    flipped(settings, screen, part, "hidden", id)
}

/// Makes a card half width, or full again.
pub fn halved(settings: &Settings, screen: Screen, id: &str) -> Value {
    flipped(settings, screen, Part::Cards, "half", id)
}

/// Makes the panel `id` small, medium or large.
pub fn sized(settings: &Settings, screen: Screen, id: &str, size: Sizing) -> Value {
    let mut next = settings.clone();
    for (list, wanted) in [("small", Sizing::Small), ("large", Sizing::Large)] {
        let mut ids = saved(&next, screen, Part::Cards, list);
        ids.retain(|o| *o != id);
        if wanted == size {
            ids.push(id);
        }
        let all = with(&next, screen, Part::Cards, list, ids);
        next.set_rest(KEY, all);
    }
    next.rest.get(KEY).cloned().unwrap_or(Value::Null)
}

/// Prune's own for `screen`.
pub fn reset(settings: &Settings, screen: Screen) -> Value {
    let mut all = settings.rest.get(KEY).and_then(Value::as_object).cloned().unwrap_or_default();
    all.remove(screen.key());
    Value::Object(all)
}
