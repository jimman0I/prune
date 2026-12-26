//! The Games module: every game the launchers have installed, with its size,
//! the time Steam recorded and the program list's own uninstall.
pub mod access;
pub mod page;
pub mod state;
mod words;

pub use state::{Effect, Games, Msg, minutes_typed};
