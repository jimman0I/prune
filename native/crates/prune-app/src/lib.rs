//! Prune's native UI. The window itself is the `Prune` binary; everything
//! it runs on lives here so tests can reach it.

pub mod access;
pub mod admin_restart;
pub mod app;
pub mod applications;
pub mod aurora;
pub mod breath;
pub mod bug_report;
pub mod dashboard;
pub mod deep_clean;
pub mod dialog;
pub mod disk_map;
pub mod drop_zone;
pub mod duplicates;
#[cfg(windows)]
pub mod hunter_widget;
pub mod into_view;
pub mod listener;
pub mod lit;
pub mod low_disk_watch;
pub mod measure;
pub mod modal;
pub mod motion;
pub mod notices_fixture;
pub mod overflow;
pub mod quarantine;
pub mod rail;
pub mod render;
pub mod render_dialogs;
pub mod schedule;
pub mod screen;
pub mod settings;
pub mod shortcut;
pub mod shortcuts;
pub mod single_instance;
pub mod soft;
pub mod startup;
pub mod theme;
pub mod titlebar;
pub mod toast;
pub mod tray;
pub mod uninstall;
pub mod update_button;
pub mod whats_new;
pub mod window_state;
pub mod zoom;
