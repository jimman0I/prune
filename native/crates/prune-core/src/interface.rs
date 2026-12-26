//! Simple or Full: how much of Prune is shown. The mode changes what is shown,
//! its wording and its defaults, never what is reviewed, quarantined or
//! confirmed.
use serde_json::Value;

use crate::settings::Settings;

/// What the person chose; absent until they answer.
const KEY: &str = "interfaceMode";
/// The answer already selected when asking: written at a first start only.
const OFFER: &str = "interfaceModeOffer";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Simple,
    Full,
}

impl Mode {
    fn word(self) -> &'static str {
        match self {
            Mode::Simple => "simple",
            Mode::Full => "full",
        }
    }
    /// A value that is neither shows everything.
    fn from_word(value: &Value) -> Mode {
        if value.as_str() == Some("simple") { Mode::Simple } else { Mode::Full }
    }
}

pub fn chosen(s: &Settings) -> Option<Mode> {
    s.rest.get(KEY).map(Mode::from_word)
}

/// What the app shows now: everything until they say otherwise.
pub fn mode(s: &Settings) -> Mode {
    chosen(s).unwrap_or(Mode::Full)
}

/// A first start is offered Simple. Someone updating is offered Full, so that
/// nothing disappears unless they choose it.
pub fn offered(s: &Settings) -> Mode {
    s.rest.get(OFFER).map_or(Mode::Full, Mode::from_word)
}

pub fn choose(s: &mut Settings, mode: Mode) {
    s.set_rest(KEY, Value::String(mode.word().into()));
}

/// Screens Simple has explained by itself.
const EXPLAINED: &str = "explainedScreens";

/// Whether this is the first visit to `screen`, which after this it is not.
pub fn first_visit(s: &mut Settings, screen: &str) -> bool {
    let mut seen = s.rest.get(EXPLAINED).and_then(Value::as_array).cloned().unwrap_or_default();
    if seen.iter().any(|v| v.as_str() == Some(screen)) {
        return false;
    }
    seen.push(Value::String(screen.into()));
    s.set_rest(EXPLAINED, Value::Array(seen));
    true
}

/// Marks settings as those of a first start: Simple offered, no modules yet.
pub(crate) fn offer_simple(s: &mut Settings) {
    s.set_rest(OFFER, Value::String(Mode::Simple.word().into()));
    s.set_rest(DUPLICATES, Value::Bool(false));
    s.set_rest(QUARANTINE, Value::Bool(false));
}

pub const DUPLICATES: &str = "moduleDuplicates";
pub const QUARANTINE: &str = "moduleQuarantine";
pub const BROKEN_SHORTCUTS: &str = "moduleBrokenShortcuts";
pub const INSTALLER: &str = "moduleInstaller";
pub const UPDATES: &str = "moduleUpdates";
pub const GAMES: &str = "moduleGames";
pub const RESTORE_POINTS: &str = "moduleRestorePoints";
pub const ORGANIZER: &str = "moduleOrganizer";
pub const SCHEDULED_CLEAN: &str = "moduleScheduledClean";
pub const STORAGE_WATCH: &str = "moduleStorageWatch";
pub const STORAGE_REPORT: &str = "moduleStorageReport";
pub const SIMILAR_PHOTOS: &str = "moduleSimilarPhotos";
pub const GAME_ANALYZER: &str = "moduleGameAnalyzer";
pub const FRESH_SETUP: &str = "moduleFreshSetup";

/// The screens a person switches on. A switch only lists a screen in the side
/// bar: files are set aside and can be put back either way.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Modules {
    pub duplicates: bool,
    pub quarantine: bool,
    pub broken_shortcuts: bool,
    pub installer: bool,
    pub updates: bool,
    pub games: bool,
    pub restore_points: bool,
    pub organizer: bool,
    pub scheduled_clean: bool,
    pub storage_watch: bool,
    pub storage_report: bool,
    pub similar_photos: bool,
    pub game_analyzer: bool,
    pub fresh_setup: bool,
}

impl Modules {
    pub const ALL: Modules = Modules {
        duplicates: true,
        quarantine: true,
        broken_shortcuts: true,
        installer: true,
        updates: true,
        games: true,
        restore_points: true,
        organizer: true,
        scheduled_clean: true,
        storage_watch: true,
        storage_report: true,
        similar_photos: true,
        game_analyzer: true,
        fresh_setup: true,
    };
}

/// Duplicates and Quarantine are on unless switched off, so that someone
/// updating keeps what they had; what 4.0 adds is off until switched on.
pub fn modules(s: &Settings) -> Modules {
    let on = |key| s.rest.get(key) != Some(&Value::Bool(false));
    let added = |key| s.rest.get(key) == Some(&Value::Bool(true));
    Modules {
        duplicates: on(DUPLICATES),
        quarantine: on(QUARANTINE),
        broken_shortcuts: added(BROKEN_SHORTCUTS),
        installer: added(INSTALLER),
        updates: added(UPDATES),
        games: added(GAMES),
        restore_points: added(RESTORE_POINTS),
        organizer: added(ORGANIZER),
        scheduled_clean: added(SCHEDULED_CLEAN),
        storage_watch: added(STORAGE_WATCH),
        storage_report: added(STORAGE_REPORT),
        similar_photos: added(SIMILAR_PHOTOS),
        game_analyzer: added(GAME_ANALYZER),
        fresh_setup: added(FRESH_SETUP),
    }
}
