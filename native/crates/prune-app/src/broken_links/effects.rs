//! The screen's work, each on a thread of its own.
use std::path::{Path, PathBuf};
use std::sync::Arc;

use iced::Task;
use prune_core::dialogs::pick_file;
use prune_core::removal::quarantine::{Edit, QuarantineOptions, Store};
use prune_core::shortcuts::{find, retarget, roots, this_machine};

use super::state::{Gone, Msg};
use crate::disk_map::effects::answered;
use crate::modal::PANICKED;

/// The name its Quarantine batch is listed under.
const BATCH: &str = "Broken shortcuts";

pub fn read(number: u64) -> Task<Msg> {
    let scan = || Ok(Arc::new(find(&roots(), &this_machine())));
    answered(scan, || Err(PANICKED.into())).map(move |r| Msg::Loaded(number, r))
}

/// Into one Quarantine batch, so that one Undo brings all of it back.
pub fn remove(paths: Vec<String>, options: QuarantineOptions) -> Task<Msg> {
    let asked = paths.clone();
    let work = move || {
        let manifest = Store::system().quarantine_and_delete(BATCH, &paths, &[], &options);
        let went: Vec<String> = paths.iter().filter(|p| !Path::new(p).exists()).cloned().collect();
        let kept = manifest.failed_files.first().map(|f| f.reason.clone());
        match kept {
            Some(why) if went.is_empty() => Err(why),
            kept => Ok(Gone { batch: manifest.batch_dir, went, kept }),
        }
    };
    answered(work, || Err(PANICKED.into())).map(move |r| Msg::Removed(asked.clone(), r))
}

/// Asks for a file and points the shortcut at it, keeping the old one.
pub fn pick(link: String) -> Task<Msg> {
    let named = link.clone();
    let work = move || {
        let Some(target) = pick_file(&[("Programs", "*.exe;*.bat;*.cmd"), ("All files", "*.*")])? else {
            return Ok(None);
        };
        let mut change = |file: &Path| retarget(file, &target).map_err(std::io::Error::other);
        let manifest = Store::system()
            .quarantine_file_edit(BATCH, &PathBuf::from(&link), Edit::Run(&mut change))
            .map_err(|e| e.to_string())?;
        Ok(Some(manifest.batch_dir))
    };
    answered(work, || Err(PANICKED.into())).map(move |r| Msg::Changed(named.clone(), r))
}
