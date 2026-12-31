//! Prune core: the engine shared by the app and the command-line tool.

pub mod accent;
pub mod advice;
pub mod bug_report;
pub mod clean;
pub mod crash_log;
pub mod data_dirs;
pub mod dialogs;
#[cfg(windows)]
pub mod digest;
pub mod disk;
pub mod fresh_setup;
pub mod game_analyzer;
pub mod games;
pub mod health;
pub mod history;
pub mod http;
pub mod i18n;
pub mod installer_choices;
pub mod installer_quit;
pub mod integration;
pub mod interface;
pub mod leftovers;
pub mod local_model;
pub mod low_disk;
pub mod monitor;
pub mod notify;
pub mod open_request;
pub mod organizer;
pub mod organizer_check;
pub mod popular;
pub mod programs;
#[cfg(windows)]
pub mod redirection_guard;
pub mod relative_time;
pub mod relaunch;
pub mod removal;
pub mod restore_points;
pub mod riot_hours;
pub mod self_test;
pub mod settings;
pub mod shortcuts;
pub mod similar_photos;
pub mod startup;
pub mod stats;
pub mod storage_report;
pub mod storage_watch;
pub mod system;
pub mod uninstall;
pub mod update_install;
pub mod updates;
pub mod whats_new;
pub mod windows_tools;
pub mod winget;
#[cfg(windows)]
pub(crate) mod winreg;
pub mod wmi;
