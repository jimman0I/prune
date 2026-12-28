//! Running uninstallers: silent modes, wizard answering, restore points,
//! elevation, and removing Store apps, Chocolatey packages, features and
//! updates.

pub mod elevate;
pub mod family;
pub mod foreground;
pub mod model;
pub mod options;
pub mod pre;
pub mod restore_point;
pub mod run;
pub mod silent;
pub mod sources;
pub mod wizard;
