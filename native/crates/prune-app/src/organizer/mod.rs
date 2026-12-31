//! The Organizer module: each move it would make in a folder, shown first; the
//! ticked ones are made on a second press and can be put back.
pub mod access;
mod assist_view;
pub mod check;
mod check_view;
pub mod model;
pub mod page;
pub mod state;
mod words;

pub use state::{Effect, Msg, Organizer, Problem, Seen};
