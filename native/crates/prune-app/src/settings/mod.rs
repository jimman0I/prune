//! Settings (3.x `SettingsPage.jsx` and its parts). [`state`] decides, [`effects`]
//! does the work, [`blocks`] says what is on each tab, once, for the page that
//! draws it and the screen reader that reads it.
pub mod access;
pub mod blocks;
pub mod effects;
pub mod fixture;
pub mod page;
pub mod state;
pub mod switch;
pub mod tabs;

pub use state::{Effect, Msg, SettingsPage, Tab};
