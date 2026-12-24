//! Duplicate files (3.x `Duplicates.jsx`): files in a folder that are the same
//! byte for byte, and moving the spare copies to Quarantine. [`state`] decides,
//! [`effects`] does the work, the rest draws.
pub mod access;
pub mod confirm;
pub mod effects;
pub mod fixture;
pub mod page;
pub mod state;

pub use confirm::Confirm;
pub use state::{Duplicates, Effect, Msg};
