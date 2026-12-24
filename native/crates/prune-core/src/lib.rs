//! Prune core: the engine shared by the app and the command-line tool.

pub mod clean;
pub mod data_dirs;
pub mod dialogs;
pub mod disk;
pub mod history;
pub mod i18n;
pub mod leftovers;
pub mod monitor;
pub mod programs;
pub mod relative_time;
pub mod relaunch;
pub mod removal;
pub mod settings;
pub mod startup;
pub mod stats;
pub mod system;
pub mod uninstall;
#[cfg(windows)]
pub(crate) mod winreg;
