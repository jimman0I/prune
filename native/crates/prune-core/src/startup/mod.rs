//! What runs at sign-in (3.x `services/startup*.js`): reading it, switching an
//! entry on and off, running, ending, adding.
//!
//! 3.x did all of it through PowerShell; here it is the registry, Task
//! Scheduler and the Service Control Manager directly. What needs an
//! administrator is a [`change::Change`] handed to a second, elevated Prune.
pub mod approved;
pub mod appx;
pub mod careful;
pub mod change;
pub mod export;
pub mod icons;
pub mod model;
pub mod places;
pub mod processes;
pub mod read;
pub mod recommended;
pub mod shortcut;
