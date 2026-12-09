//! What a removal takes and reports, in 3.x's shapes (`leftoverRemoval.js`,
//! `quarantine.js`).
use serde::{Deserialize, Serialize};

/// Where an uninstall's leftover files go (`DESTINATIONS`). Anything
/// unrecognised is Quarantine, never the irreversible one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Destination {
    #[default]
    Quarantine,
    Recycle,
    Permanent,
}
