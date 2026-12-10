//! Answering an uninstaller's own wizard, for the programs Prune has no
//! silent switch for (3.x `wizardAutomation.js`, off unless Settings >
//! Uninstall turns it on).
//!
//! The shape: attach to the uninstaller's windows, press the button whose
//! name is on a list of "go" words, never one on the "stop" list, pick
//! "restart later", and give up when the same page comes back. Stricter
//! about when NOT to answer: when the wizard asks something only the person
//! can know (keep your settings? tell us why? a field to type in, a button
//! that is neither go nor stop) it is handed back, brought to the front, and
//! the person is told why.
pub mod decide;
pub mod observe;

use serde::Serialize;

pub use decide::Handover;

/// What the automation did, for the uninstall dialog.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "state", rename_all = "camelCase")]
pub enum WizardEvent {
    /// A press went through: `act` is "invoke", "select" or "toggle".
    Answered { act: String, label: String, window: String },
    /// The person has to take over, and why.
    Handover { reason: Handover, window: String },
}
