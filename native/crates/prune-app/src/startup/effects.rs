//! The Startup screen's work, each on a thread of its own.
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use iced::Task;
use prune_core::dialogs::{pick_file, save_file};
use prune_core::programs::registry::list_installed_programs;
use prune_core::removal::leftovers::{RemovalOutcome, remove_leftovers};
use prune_core::removal::model::{Destination, RemovalRequest};
use prune_core::startup::change::{self, Kind};
use prune_core::startup::model::{Batch, Item};
use prune_core::startup::{icons, read};
use prune_core::uninstall::elevate::Elevation;
use prune_core::uninstall::options::UninstallOptions;

use super::add;
use super::state::{Msg, Taken};
use crate::disk_map::effects::answered;
use crate::modal::PANICKED;

fn lost<T>() -> Result<T, Elevation> {
    Err(Elevation::Failed(PANICKED.into()))
}

pub fn list(number: u64) -> Task<Msg> {
    answered(|| Ok(Arc::new(read::list())), || Err(PANICKED.into())).map(move |l| Msg::Loaded(number, l))
}

pub fn load_icons(items: Arc<Vec<Item>>) -> Task<Msg> {
    answered(move || icons::load(&items), HashMap::new).map(|i| Msg::Icons(Arc::new(i)))
}

pub fn switch(id: String, enabled: bool) -> Task<Msg> {
    let named = id.clone();
    answered(move || change::switch(&named, enabled), lost).map(move |r| Msg::Toggled(id.clone(), r))
}

pub fn process(id: String, name: String, run: bool) -> Task<Msg> {
    answered(move || change::process(&id, run), lost).map(move |result| Msg::Processed {
        name: name.clone(),
        run,
        result,
    })
}

pub fn open_location(item: Box<Item>) -> Task<Msg> {
    answered(move || change::open_location(&item), || Err(PANICKED.into())).map(Msg::Done)
}

pub fn open_folder(item: Box<Item>) -> Task<Msg> {
    answered(move || change::open_folder(&item), || Err(PANICKED.into())).map(Msg::Done)
}

/// Into one Quarantine batch, so that one Undo brings all of it back.
pub fn remove(taken: Taken, batch: Batch, name: String, options: UninstallOptions) -> Task<Msg> {
    let work = move || {
        let request = RemovalRequest {
            program_name: name,
            files: batch.files,
            registry_keys: batch.registry_keys,
            destination: Destination::Quarantine,
            ..RemovalRequest::default()
        };
        went(&remove_leftovers(&request, &options, &list_installed_programs()))
    };
    answered(work, || Err(PANICKED.into())).map(move |r| Msg::Removed(taken.clone(), r))
}

fn went(outcome: &RemovalOutcome) -> Result<Option<String>, String> {
    let took = !outcome.files.is_empty() || !outcome.registry_keys.is_empty();
    let refused = outcome.failed_files.first().map(|f| f.reason.clone());
    answer(took, refused, !outcome.failed_registry_keys.is_empty(), outcome.batch_dir.clone())
}

/// The batch, or why nothing was taken away. Where part of it went, that part can
/// come back.
pub fn answer(
    took: bool,
    refused: Option<String>,
    value_kept: bool,
    batch: Option<String>,
) -> Result<Option<String>, String> {
    match refused {
        Some(why) if !took => Err(why),
        None if !took && value_kept => Err("Windows did not let the registry value be removed.".into()),
        _ => Ok(batch),
    }
}

pub fn export(name: String, kind: &'static str, text: String) -> Task<Msg> {
    let work = move || {
        let (word, pattern) = (kind.to_uppercase(), format!("*.{kind}"));
        let Some(path) = save_file(&name, &[(&word, &pattern)])? else { return Ok(()) };
        std::fs::write(Path::new(&path), text).map_err(|e| e.to_string())
    };
    answered(work, || Err(PANICKED.into())).map(Msg::Done)
}

/* ------------------------------------------------------------ the Add dialog */

pub fn pick_program(number: u64) -> Task<add::Msg> {
    let ask = || pick_file(&[("Programs", "*.exe;*.bat;*.cmd"), ("All files", "*.*")]);
    answered(ask, || Err(PANICKED.into())).map(move |p| add::Msg::Picked(number, p))
}

pub fn add_entry(number: u64, name: String, command: String, machine: bool, kind: Kind) -> Task<add::Msg> {
    answered(move || change::add(&name, &command, machine, kind), lost).map(move |r| add::Msg::Added(number, r))
}
