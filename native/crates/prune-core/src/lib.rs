//! Prune core: the engine shared by the app and the command-line tool.

pub mod i18n;
pub mod programs;
pub mod settings;
#[cfg(windows)]
pub(crate) mod winreg;
