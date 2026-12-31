//! The screens, in the rail's order, and the two typefaces.
use iced::{Font, font};
use prune_core::interface::{Mode, Modules};

use crate::bar::Bar;

/// A place in the app. The order of [`Screen::ORDER`] is 3.x's
/// `SCREEN_ORDER` (`frontend/src/lib/screenOrder.js`): Ctrl+1 to Ctrl+8 go to
/// the Nth entry, and Settings is last because it sits in the rail's footer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Screen {
    #[default]
    Dashboard,
    DiskMap,
    Applications,
    Quarantine,
    Startup,
    Duplicates,
    DeepClean,
    BrokenShortcuts,
    Installer,
    /// Newer versions of the apps on this PC.
    Updates,
    /// Every game the launchers have installed.
    Games,
    /// What System Restore and shadow copies take.
    RestorePoints,
    /// Sorts the files in a folder into folders.
    Organizer,
    /// Clears temporary files once a week.
    ScheduledClean,
    /// Watches how big the drives and chosen folders grow.
    StorageWatch,
    /// One page about the disk, to read or share.
    StorageReport,
    /// Pictures that look alike, side by side.
    SimilarPhotos,
    /// A minute of a game's frames, and what limits it.
    GameAnalyzer,
    /// Windows settings and preinstalled apps, ticked by hand.
    FreshSetup,
    /// Where the optional screens are added.
    Features,
    Settings,
}

impl Screen {
    pub const ORDER: [Screen; 21] = [
        Screen::Dashboard,
        Screen::DiskMap,
        Screen::Applications,
        Screen::Quarantine,
        Screen::Startup,
        Screen::Duplicates,
        Screen::DeepClean,
        Screen::BrokenShortcuts,
        Screen::Installer,
        Screen::Updates,
        Screen::Games,
        Screen::RestorePoints,
        Screen::Organizer,
        Screen::ScheduledClean,
        Screen::StorageWatch,
        Screen::StorageReport,
        Screen::SimilarPhotos,
        Screen::GameAnalyzer,
        Screen::FreshSetup,
        Screen::Features,
        Screen::Settings,
    ];

    /// The screens the side bar lists, in its order. Simple and Full list the
    /// same. `Modules` alone gives Prune's own arrangement.
    pub fn listed(bar: impl Into<Bar>) -> Vec<Screen> {
        bar.into().listed()
    }

    /// The screens Ctrl+digit reaches: More features takes no number, so that
    /// the others keep theirs.
    pub fn numbered(bar: impl Into<Bar>) -> Vec<Screen> {
        Screen::listed(bar).into_iter().filter(|s| *s != Screen::Features).collect()
    }

    /// Not a module, or one that is switched on.
    pub fn is_on(self, on: Modules) -> bool {
        match self {
            Screen::Duplicates => on.duplicates,
            Screen::Quarantine => on.quarantine,
            Screen::BrokenShortcuts => on.broken_shortcuts,
            Screen::Installer => on.installer,
            Screen::Updates => on.updates,
            Screen::Games => on.games,
            Screen::RestorePoints => on.restore_points,
            Screen::Organizer => on.organizer,
            Screen::ScheduledClean => on.scheduled_clean,
            Screen::StorageWatch => on.storage_watch,
            Screen::StorageReport => on.storage_report,
            Screen::SimilarPhotos => on.similar_photos,
            Screen::GameAnalyzer => on.game_analyzer,
            Screen::FreshSetup => on.fresh_setup,
            _ => true,
        }
    }

    /// The catalog key of the screen's name in `mode`: Simple says what Deep
    /// Clean is for.
    pub fn nav_key_in(&self, mode: Mode) -> &'static str {
        match (self, mode) {
            (Screen::DeepClean, Mode::Simple) => "nav.freeUpSpace",
            _ => self.nav_key(),
        }
    }

    /// 3.x's screen id (`'diskmap'`, `'deepclean'`, ...).
    pub fn key(&self) -> &'static str {
        match self {
            Screen::Dashboard => "dashboard",
            Screen::DiskMap => "diskmap",
            Screen::Applications => "applications",
            Screen::Quarantine => "quarantine",
            Screen::Startup => "startup",
            Screen::Duplicates => "duplicates",
            Screen::DeepClean => "deepclean",
            Screen::BrokenShortcuts => "brokenshortcuts",
            Screen::Installer => "installer",
            Screen::Updates => "updates",
            Screen::Games => "games",
            Screen::RestorePoints => "restorepoints",
            Screen::Organizer => "organizer",
            Screen::ScheduledClean => "scheduledClean",
            Screen::StorageWatch => "storageWatch",
            Screen::StorageReport => "storageReport",
            Screen::SimilarPhotos => "similarPhotos",
            Screen::GameAnalyzer => "gameAnalyzer",
            Screen::FreshSetup => "freshSetup",
            Screen::Features => "features",
            Screen::Settings => "settings",
        }
    }

    /// The catalog key of the screen's name (NavRail.jsx's `NAV_KEYS`).
    pub fn nav_key(&self) -> &'static str {
        match self {
            Screen::Dashboard => "nav.dashboard",
            Screen::DiskMap => "nav.diskMap",
            Screen::Applications => "nav.applications",
            Screen::Quarantine => "nav.quarantine",
            Screen::Startup => "nav.startup",
            Screen::Duplicates => "nav.duplicates",
            Screen::DeepClean => "nav.deepClean",
            Screen::BrokenShortcuts => "nav.brokenShortcuts",
            Screen::Installer => "nav.installer",
            Screen::Updates => "nav.updates",
            Screen::Games => "nav.games",
            Screen::RestorePoints => "nav.restorePoints",
            Screen::Organizer => "nav.organizer",
            Screen::ScheduledClean => "nav.scheduledClean",
            Screen::StorageWatch => "nav.storageWatch",
            Screen::StorageReport => "nav.storageReport",
            Screen::SimilarPhotos => "nav.similarPhotos",
            Screen::GameAnalyzer => "nav.gameAnalyzer",
            Screen::FreshSetup => "nav.freshSetup",
            Screen::Features => "nav.features",
            Screen::Settings => "nav.settings",
        }
    }

    /// Position in [`Screen::ORDER`], 0-based.
    pub fn index(&self) -> usize {
        Screen::ORDER.iter().position(|s| s == self).unwrap_or(0)
    }
}

/// Geist, by weight. Registered from `theme::font_bytes()` at startup.
pub fn geist(weight: font::Weight) -> Font {
    Font { weight, ..Font::with_name("Geist") }
}

/// JetBrains Mono, for key chips and other code-like text.
pub fn mono(weight: font::Weight) -> Font {
    Font { weight, ..Font::with_name("JetBrains Mono") }
}
