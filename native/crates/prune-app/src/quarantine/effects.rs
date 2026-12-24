//! The Quarantine screen's work: reading the three lists, and putting back or
//! removing for good. Each runs on a thread of its own, once the runtime runs its
//! task.
use std::sync::Arc;

use iced::Task;
use prune_core::removal::backups::{Backups, RestoreResult};
use prune_core::removal::quarantine::Store;
use prune_core::removal::regexe::import_file;
use prune_core::removal::tasks::restore_scheduled_task;
use prune_core::uninstall::elevate;

use super::state::Msg;
use crate::disk_map::effects::answered;
use crate::modal::PANICKED;

type Answer<T> = Result<T, String>;

fn run<T: Send + 'static>(work: impl FnOnce() -> Answer<T> + Send + 'static) -> Task<Answer<T>> {
    answered(work, || Err(PANICKED.into()))
}

pub fn batches(number: u64) -> Task<Msg> {
    let read = || Store::system().try_list_batches().map(Arc::new).map_err(|e| e.to_string());
    run(read).map(move |got| Msg::Batches(number, got))
}

pub fn backups(number: u64) -> Task<Msg> {
    run(|| Ok(Arc::new(Backups::system().list()))).map(move |got| Msg::Backups(number, got))
}

pub fn history(number: u64) -> Task<Msg> {
    run(|| Ok(Arc::new(prune_core::history::all()))).map(move |got| Msg::History(number, got))
}

pub fn restore(dir: String) -> Task<Msg> {
    let name = dir.clone();
    run(move || restore_batch(&Store::system(), &name)).map(move |how| Msg::Restored(dir.clone(), how))
}

pub fn delete(dir: String) -> Task<Msg> {
    let name = dir.clone();
    run(move || delete_batch(&Store::system(), &name)).map(move |how| Msg::Deleted(dir.clone(), how))
}

pub fn empty() -> Task<Msg> {
    run(|| empty_all(&Store::system())).map(Msg::Emptied)
}

pub fn restore_backup(id: String) -> Task<Msg> {
    let name = id.clone();
    let work = move || {
        let how: RestoreResult =
            Backups::system().restore(&name, &import_file, &elevate::run, &restore_scheduled_task)?;
        Ok(Arc::new(how))
    };
    run(work).map(move |how| Msg::BackupRestored(id.clone(), how))
}

pub fn delete_backup(id: String) -> Task<Msg> {
    let name = id.clone();
    let work = move || {
        let gone = Backups::system().delete(&name).deleted;
        if gone { Ok(()) } else { Err("There is no such backup.".to_owned()) }
    };
    run(work).map(move |how| Msg::BackupDeleted(id.clone(), how))
}

pub fn clear_history() -> Task<Msg> {
    answered(prune_core::history::clear, || 0).map(|_| Msg::Cleared)
}

fn no_batch(dir: &str) -> String {
    format!("No quarantine batch found at \"{dir}\".")
}

pub fn restore_batch(store: &Store, dir: &str) -> Answer<()> {
    let batch = store.resolve_batch_dir(dir).ok_or_else(|| no_batch(dir))?;
    store.restore(&batch).map(|_| ()).map_err(|e| e.to_string())
}

pub fn delete_batch(store: &Store, dir: &str) -> Answer<()> {
    let batch = store.resolve_batch_dir(dir).ok_or_else(|| no_batch(dir))?;
    match store.try_delete_permanently(&batch) {
        Ok(how) if how.deleted => Ok(()),
        Ok(_) => Err(no_batch(dir)),
        Err(e) => Err(e.to_string()),
    }
}

/// Every batch goes that can; the first one that would not says why.
pub fn empty_all(store: &Store) -> Answer<()> {
    let mut why = None;
    for batch in store.try_list_batches().map_err(|e| e.to_string())? {
        if let Err(e) = delete_batch(store, &batch.batch_dir) {
            why.get_or_insert(format!("{}: {e}", batch.program_name));
        }
    }
    // And what is left of a batch whose list cannot be read.
    store.empty();
    why.map_or(Ok(()), Err)
}
