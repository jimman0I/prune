//! What Prune kept (3.x `QuarantineManager.jsx`, `BackupManager.jsx`,
//! `HistoryView.jsx`): the files it moved aside, what it saved of the registry and
//! the scheduled tasks, and the uninstalls it did. [`state`] decides, [`effects`]
//! does the work, the rest draws.
pub mod access;
pub mod backups;
pub mod effects;
pub mod fixture;
pub mod history;
pub mod page;
pub mod state;
pub mod words;

pub use state::{Effect, Msg, Quarantine, Tab};
