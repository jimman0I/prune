//! What's new (3.x `whatsNew.js`): shown once after an update to a version that
//! has something to say, and again whenever it is asked for in About.

/// Where a card's Show me goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Place {
    Dashboard,
    Applications,
    Quarantine,
    SettingsGeneral,
    /// The shelf of optional tabs.
    Features,
    Appearance,
    DiskMap,
    DeepClean,
    /// Optional tabs: the shelf stands in for one that is not added.
    Organizer,
    FreshSetup,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Card {
    /// `<namespace>.cards.<id>.{title,description}` in the catalog.
    pub id: &'static str,
    pub place: Option<Place>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub version: (u64, u64),
    pub namespace: &'static str,
    pub cards: &'static [Card],
}

const fn card(id: &'static str, place: Option<Place>) -> Card {
    Card { id, place }
}

/// One for each feature release since 4.0.
pub const ENTRIES: [Entry; 2] = [
    Entry {
        version: (4, 0),
        namespace: "whatsNewV40",
        cards: &[
            card("native", None),
            card("simple", Some(Place::SettingsGeneral)),
            card("more", Some(Place::Features)),
            card("drives", Some(Place::Dashboard)),
            card("restore", Some(Place::Applications)),
            card("kept", Some(Place::Quarantine)),
        ],
    },
    Entry {
        version: (4, 1),
        namespace: "whatsNewV41",
        cards: &[
            card("look", Some(Place::Appearance)),
            card("dashboard", Some(Place::Dashboard)),
            card("diskmap", Some(Place::DiskMap)),
            card("check", Some(Place::Organizer)),
            card("clean", Some(Place::DeepClean)),
            card("fresh", Some(Place::FreshSetup)),
        ],
    },
];

/// The first two numbers of a version; what follows the third does not matter.
fn parse(version: &str) -> Option<(u64, u64)> {
    let mut parts = version.split('.');
    let mut next = || parts.next().filter(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()));
    let two = (next()?.parse().ok()?, next()?.parse().ok()?);
    parts.next()?.starts_with(|c: char| c.is_ascii_digit()).then_some(two)
}

pub fn major_minor(version: &str) -> Option<String> {
    parse(version).map(|(a, b)| format!("{a}.{b}"))
}

pub fn entry_for(version: &str) -> Option<&'static Entry> {
    let version = parse(version)?;
    ENTRIES.iter().find(|e| e.version == version)
}

/// Whether to show it unasked. `last_seen` is the version it was last shown for;
/// `None` or something that is no version is a Prune from before there was one.
pub fn is_due(current: &str, last_seen: Option<&str>) -> bool {
    let (Some(now), true) = (parse(current), entry_for(current).is_some()) else { return false };
    last_seen.and_then(parse).is_none_or(|before| now > before)
}
