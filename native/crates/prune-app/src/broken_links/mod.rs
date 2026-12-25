//! The Broken shortcuts module: shortcuts whose program is gone, to remove,
//! point elsewhere or ignore.
pub mod access;
pub mod effects;
pub mod page;
pub mod state;
mod words;

pub use state::{BrokenLinks, Effect, Gone, Msg, Said};
