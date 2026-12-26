//! The Restore points module: what System Restore and shadow copies take, the
//! points there are, and deleting the ticked ones.
pub mod access;
pub mod page;
pub mod state;
mod words;

pub use state::{Effect, Msg, Problem, Restore};
