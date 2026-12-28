//! Similar photos in the app: reading a folder, decoding previews and moving to
//! Quarantine are work for threads.
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Duration;

use iced::Task;
use iced::widget::operation;
use prune_core::disk::exclude::Exclusions;
use prune_core::i18n::count;
use prune_core::similar_photos;

use super::{App, Message, after};
use crate::access::{Laid, lay};
use crate::disk_map::effects::answered;
use crate::duplicates::effects::move_them;
use crate::duplicates::state::Msg as Duplicate;
use crate::modal::PANICKED;
use crate::similar::{Effect, Msg, PREVIEW, access, page};
use crate::toast::{NewToast, ToastAction, Tone};

impl App {
    pub fn similar(&self) -> &crate::similar::Similar {
        &self.similar
    }

    pub(super) fn similar_access(&self) -> Laid<Message> {
        let items = access::page(&self.similar, &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::SimilarPhotos)).collect(), self.screen.key())
    }

    /// Offers the person's Pictures folder; nothing is read until asked.
    pub(super) fn similar_opened(&mut self) -> Task<Message> {
        if self.similar.folder.is_none() {
            let pictures = std::env::var("USERPROFILE").ok().map(|home| format!("{home}\\Pictures"));
            self.similar.folder = pictures.filter(|p| std::path::Path::new(p).is_dir());
        }
        Task::none()
    }

    pub(super) fn similar_update(&mut self, msg: Msg) -> Task<Message> {
        let effects = self.similar.update(msg);
        let tasks: Vec<_> = effects.into_iter().map(|e| self.similar_effect(e)).collect();
        Task::batch(tasks)
    }

    fn similar_effect(&mut self, effect: Effect) -> Task<Message> {
        let task = match effect {
            Effect::Browse => {
                answered(prune_core::dialogs::pick_folder, || Ok(None)).map(|r| Msg::Picked(r.ok().flatten()))
            }
            Effect::Search { run, folder, cancel, reading } => {
                let exclusions = Exclusions::from_settings(&self.settings);
                let work = move || {
                    let told = |done: u64, total: u64| {
                        reading.done.fetch_max(done, Ordering::Relaxed);
                        reading.total.store(total, Ordering::Relaxed);
                    };
                    similar_photos::find(&folder, &exclusions, &cancel, &told).map(Arc::new)
                };
                answered(work, || Err(PANICKED.into())).map(move |done| Msg::Found(run, done))
            }
            Effect::Later(run) => return after(Duration::from_millis(500), Message::SimilarPhotos(Msg::Tick(run))),
            Effect::Thumbs { run, photos } => {
                let work = move || {
                    let made = photos
                        .into_iter()
                        .filter_map(|(i, path)| similar_photos::thumbnail(&path, PREVIEW).map(|picture| (i, picture)));
                    Arc::new(made.collect())
                };
                answered(work, Arc::default).map(move |made| Msg::Thumbs(run, made))
            }
            Effect::Reveal(path) => {
                if let Err(why) = prune_core::programs::hunter::reveal_in_explorer(&path) {
                    self.similar.failed = Some(why);
                }
                return Task::none();
            }
            // Moved as Duplicates moves them: one batch a file, past the same guard.
            Effect::Move(paths) => {
                return move_them(paths).map(|msg| {
                    let how = match msg {
                        Duplicate::Moved(how) => how,
                        _ => Arc::default(),
                    };
                    Message::SimilarPhotos(Msg::Moved(how))
                });
            }
            Effect::SayMoved(n, batches) => {
                let words = self.catalog.t("duplicates.toasts.moved", &[("count", count(n))]);
                let undo = self.catalog.t("dashboardQolV3.undo.action", &[]);
                return self.toast(NewToast {
                    tone: Tone::Success,
                    detail: Some(self.catalog.t("duplicates.toasts.restoreHint", &[])),
                    action: Some((undo, ToastAction::Undo(batches))),
                    ..NewToast::new(words)
                });
            }
            Effect::SayFailed(n) => {
                let words = self.catalog.t("duplicates.toasts.failed", &[("count", count(n))]);
                let detail = Some(self.catalog.t("duplicates.toasts.failedDetail", &[]));
                return self.toast(NewToast { tone: Tone::Danger, detail, ..NewToast::new(words) });
            }
            Effect::ToTop => {
                return operation::scroll_to(page::PAGE_ID, operation::AbsoluteOffset { x: None, y: Some(0.0) });
            }
        };
        task.map(Message::SimilarPhotos)
    }
}
