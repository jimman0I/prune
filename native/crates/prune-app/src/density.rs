//! How tall the rows in Prune's lists are: comfortable, as they always were,
//! or compact. One switch for every list, like [`crate::motion`]'s.

use std::sync::atomic::{AtomicBool, Ordering};

use prune_core::settings::Settings;

/// The setting's key, and the word for compact.
pub const KEY: &str = "rowHeight";
pub const COMPACT: &str = "compact";

static TIGHT: AtomicBool = AtomicBool::new(false);

/// Takes the height the settings ask for.
pub fn follow(settings: &Settings) {
    let asked = settings.rest.get(KEY).and_then(|v| v.as_str()) == Some(COMPACT);
    TIGHT.store(asked, Ordering::Relaxed);
}

pub fn compact() -> bool {
    TIGHT.load(Ordering::Relaxed)
}

/// A row of a fixed height.
pub fn row(comfortable: f32) -> f32 {
    if compact() { (comfortable * 0.8).round() } else { comfortable }
}

/// The room above and below a row that is as tall as what is in it.
pub fn pad(comfortable: f32) -> f32 {
    if compact() { (comfortable * 0.5).round() } else { comfortable }
}
