//! The Dashboard (3.x `Dashboard.jsx` and the cards it is made of): where the
//! space went, what can be cleaned, how the drive is doing. [`state`] decides,
//! [`effects`] reads, the rest draws. What can be cleaned is Deep Clean's own
//! scan, so both screens always say the same.
pub mod access;
pub mod effects;
pub mod fixture;
pub mod gauge;
pub mod page;
pub mod state;
pub mod tools;
pub mod words;

pub use state::{Dashboard, Effect, Msg};
