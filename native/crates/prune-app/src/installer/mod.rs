//! The Installer module: apps from winget or from a saved list, ticked by the
//! person and installed by winget.
pub mod access;
pub mod effects;
pub mod icons;
pub mod page;
pub mod state;
mod words;

pub use state::{Done, Effect, Installer, Kind, Msg, Row, Said, Status};
