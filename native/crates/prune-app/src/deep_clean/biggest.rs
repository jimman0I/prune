//! Simple mode's "Biggest folders": a walk of Windows' own drive on its own
//! thread, which ends in ten names. Nothing is deleted from that list.
use std::path::Path;

use iced::Task;
use iced::futures::SinkExt;
use iced::futures::channel::mpsc::Sender;
use prune_core::clean::cancel::Cancel;
use prune_core::clean::local_drives::drive_space;
use prune_core::disk::Tree;
use prune_core::disk::biggest::{Folder, folders};
use prune_core::disk::exclude::{Exclusions, lists};
use prune_core::disk::fast::scan_drives;
use prune_core::disk::walk::{Progress, percent, scan_folder};
use prune_core::settings::Settings;
use prune_core::uninstall::elevate::is_elevated;

use super::Msg;
use crate::dashboard::effects::system_letter;

const LISTED: usize = 10;

#[derive(Debug, Default)]
pub enum Biggest {
    /// The drive is only read when somebody asks.
    #[default]
    Unasked,
    Looking {
        number: u64,
        /// Of what is in use; `None` where that cannot be said.
        percent: Option<u8>,
    },
    Found(Vec<Folder>),
    Failed(String),
}

/// The drive's own file index, which takes seconds. Only where Prune already is
/// administrator: a list of folders is no reason to ask for that.
fn from_the_index(letter: char, settings: &(Vec<String>, Vec<String>)) -> Option<Tree> {
    if !is_elevated() {
        return None;
    }
    let drive = scan_drives(&[letter], &settings.0, &settings.1).ok()?.pop()?;
    drive.result.ok().map(|(tree, _)| tree)
}

/// Finds them from the index, or else by walking every folder, which takes
/// minutes. The folders the person told scans to skip are skipped either way.
pub fn find(number: u64, cancel: Cancel, settings: &Settings) -> Task<Msg> {
    let lists = lists(settings);
    let exclusions = Exclusions::from_settings(settings);
    let letter = system_letter();
    let drive = format!("{letter}:\\");
    Task::run(
        iced::stream::channel(64, move |out: Sender<Msg>| async move {
            std::thread::spawn(move || {
                // A window that has closed reads nothing more.
                let send = |mut out: Sender<Msg>, msg| {
                    let _ = iced::futures::executor::block_on(out.send(msg));
                };
                let progress_out = out.clone();
                let in_use = drive_space(Path::new(&drive)).ok().map(|(free, total)| total.saturating_sub(free));
                let mut progress = move |p: Progress| {
                    send(progress_out.clone(), Msg::BiggestSoFar(number, percent(p.bytes, in_use)));
                };
                let read = || match from_the_index(letter, &lists) {
                    Some(tree) => Ok(tree),
                    None => scan_folder(&drive, &exclusions, &cancel, &mut progress).map(|walked| walked.tree),
                };
                let found = std::panic::catch_unwind(std::panic::AssertUnwindSafe(read))
                    .unwrap_or_else(|_| Err(crate::modal::PANICKED.into()))
                    // The tree stays on this thread: only the ten names leave it.
                    .map(|tree| folders(&tree, &drive, LISTED));
                send(out, Msg::BiggestFound(number, found));
            });
        }),
        |m| m,
    )
}
