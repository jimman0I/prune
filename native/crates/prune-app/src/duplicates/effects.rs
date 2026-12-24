//! The Duplicates screen's work: choosing a folder, reading it, and moving copies
//! to Quarantine. Each runs on a thread of its own, once the runtime runs its task.
use std::sync::Arc;

use iced::Task;
use prune_core::clean::cancel::Cancel;
use prune_core::clean::path_guard::PathGuard;
use prune_core::disk::duplicates::{MAX_FILES, find_duplicates};
use prune_core::disk::exclude::Exclusions;
use prune_core::disk::paths::quarantine;
use prune_core::removal::quarantine::Store;
use prune_core::settings::Settings;

use super::state::{Moved, Msg};
use crate::disk_map::effects::answered;
use crate::modal::PANICKED;

pub fn pick() -> Task<Msg> {
    answered(prune_core::dialogs::pick_folder, || Err(PANICKED.into())).map(Msg::Picked)
}

pub fn search(number: u64, folder: String, cancel: Cancel, settings: &Settings) -> Task<Msg> {
    let exclusions = Exclusions::from_settings(settings);
    let work = move || {
        find_duplicates(&folder, &PathGuard::from_env(), &exclusions, MAX_FILES, &cancel, &mut |_| {}).map(Arc::new)
    };
    answered(work, || Err(PANICKED.into())).map(move |found| Msg::Found(number, found))
}

/// One batch for each file, as 3.x: any of them can be put back by itself.
pub fn move_them(paths: Vec<String>) -> Task<Msg> {
    let work = move || move_files(&Store::system(), &PathGuard::from_env(), paths);
    answered(work, Moved::default).map(|how| Msg::Moved(Arc::new(how)))
}

pub fn move_files(store: &Store, guard: &PathGuard, paths: Vec<String>) -> Moved {
    let mut how = Moved::default();
    for path in paths {
        // A panic over one file must not lose what is known of the others.
        match std::panic::catch_unwind(|| quarantine(store, guard, &path)) {
            Ok(Ok(manifest)) => how.moved.push((path, manifest.batch_dir)),
            _ => how.failed += 1,
        }
    }
    how
}
