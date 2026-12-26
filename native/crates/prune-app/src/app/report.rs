//! Storage report in the app: walking the disk, saving the page and listing the
//! drives are work for a thread.
use std::sync::Arc;

use iced::Task;
use prune_core::clean::guards::CleanGuards;
use prune_core::clean::scheduler::{SystemWork, Work};
use prune_core::disk::exclude::{self, Exclusions};
use prune_core::storage_report::{self, html, text};
use prune_core::storage_watch::{self, DriveSize, History};
use prune_core::{data_dirs, dialogs};

use super::{App, Message};
use crate::access::{Laid, lay};
use crate::disk_map::effects::answered;
use crate::modal::PANICKED;
use crate::report::{Effect, Msg, access, page_of};
use crate::screen::Screen;

impl App {
    pub fn report(&self) -> &crate::report::Sheet {
        &self.report
    }

    pub(super) fn report_access(&self) -> Laid<Message> {
        let items = access::page(&self.report, &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::StorageReport)).collect(), self.screen.key())
    }

    pub(super) fn report_opened(&mut self) -> Task<Message> {
        self.report.home = std::env::var("USERPROFILE").ok();
        self.report_effect(Effect::Drives)
    }

    pub(super) fn report_update(&mut self, msg: Msg) -> Task<Message> {
        let effects = self.report.update(msg);
        let tasks: Vec<_> = effects.into_iter().map(|e| self.report_effect(e)).collect();
        Task::batch(tasks)
    }

    fn report_effect(&mut self, effect: Effect) -> Task<Message> {
        let task = match effect {
            Effect::Drives => answered(
                || prune_core::clean::local_drives::list_fixed_drives().into_iter().map(|d| d.drive).collect(),
                Vec::new,
            )
            .map(Msg::Drives),
            Effect::Browse => answered(dialogs::pick_folder, || Ok(None)).map(|r| Msg::Picked(r.ok().flatten())),
            Effect::Make { run, root, cancel } => {
                let settings = self.settings.clone();
                let work = move || {
                    let (folders, extensions) = exclude::lists(&settings);
                    // What Deep Clean would free; a failure to look leaves that part empty.
                    let found = SystemWork.measure(&CleanGuards::from_settings(&settings, None)).unwrap_or_default();
                    let history = History::load(&data_dirs::storage_watch_file());
                    let exclusions = Exclusions::new(&folders, &extensions);
                    let mut report = storage_report::gather(&root, &exclusions, &cancel, &history, &found)?;
                    report.day = storage_watch::today();
                    report.drives = prune_core::clean::local_drives::list_fixed_drives()
                        .into_iter()
                        .map(|d| (d.drive, DriveSize { total: d.total_bytes, free: d.free_bytes }))
                        .collect();
                    Ok(Arc::new(report))
                };
                answered(work, || Err(PANICKED.into())).map(move |done| Msg::Made(run, done))
            }
            Effect::Save => {
                let Some(page) = page_of(&self.report, &self.disk_map_ctx()) else { return Task::none() };
                let day = self.report.report.as_ref().map_or(0, |r| r.day);
                let name = format!("prune-storage-report-{}.html", storage_watch::date(day));
                let work = move || {
                    let Some(path) = dialogs::save_file(&name, &[("HTML", "*.html")])? else { return Ok(None) };
                    std::fs::write(&path, html(&page)).map_err(|e| e.to_string())?;
                    Ok(Some(path))
                };
                answered(work, || Err(PANICKED.into())).map(Msg::Saved)
            }
            Effect::Copy => {
                let Some(page) = page_of(&self.report, &self.disk_map_ctx()) else { return Task::none() };
                return iced::clipboard::write(text(&page));
            }
            Effect::Reveal(path) => {
                if let Err(why) = prune_core::programs::hunter::reveal_in_explorer(&path) {
                    self.report.failed = Some(why);
                }
                return Task::none();
            }
            Effect::DeepClean => return Task::done(Message::Navigate(Screen::DeepClean)),
        };
        task.map(Message::StorageReport)
    }
}
