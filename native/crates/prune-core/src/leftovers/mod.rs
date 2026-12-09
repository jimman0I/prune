//! The leftover scan: what an uninstall left behind, and how sure Prune is
//! that each item is the program's. One module per 3.x service.

pub mod anchors;
pub mod crash;
pub mod exclusions;
pub mod files;
pub mod forced;
pub mod model;
pub mod modes;
pub mod pattern;
pub mod registry;
pub mod scan;
pub mod services;
pub mod tasks;
pub mod traces;
pub mod walk;
