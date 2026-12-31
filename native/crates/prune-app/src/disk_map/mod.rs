//! The Disk Map (3.x `DiskMap.jsx`): what is using a drive, folder by folder.
//! [`state`] decides, [`effects`] does the work, the rest draws.
pub mod access;
pub mod dialogs;
pub mod effects;
pub mod fixture;
pub mod map;
pub mod menu;
pub mod page;
pub mod scan;
pub mod state;
pub mod table;
pub mod ticks;
pub mod words;

pub use state::{DiskMap, Effect, Env, Msg};
pub use table::Ctx;
