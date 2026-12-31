//! What runs at sign-in (3.x `StartupItems.jsx`): the entries by the place they
//! are kept in, switched on and off, run, ended, taken away and added. [`state`]
//! decides, [`effects`] does the work, the rest draws.
pub mod access;
pub mod add;
pub mod careful;
pub mod effects;
pub mod fixture;
pub mod menu;
pub mod page;
pub mod picks;
pub mod state;

pub use state::{Effect, Msg, Startup};
