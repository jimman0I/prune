//! The eight screens, in the rail's order, and the two typefaces.
use iced::{Font, font};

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
    Settings,
}

impl Screen {
    pub const ORDER: [Screen; 8] = [
        Screen::Dashboard,
        Screen::DiskMap,
        Screen::Applications,
        Screen::Quarantine,
        Screen::Startup,
        Screen::Duplicates,
        Screen::DeepClean,
        Screen::Settings,
    ];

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
