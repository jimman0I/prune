//! The Duplicates screen in the app: its messages and the work it asks for. The
//! folders it looked through last are kept in the Disk Map's own small file.
use std::time::Duration;

use iced::Task;
use iced::widget::operation;
use prune_core::i18n::count;

use super::{App, Message, after, unix_ms};
use crate::access::{Laid, lay};
use crate::duplicates::{Duplicates, Effect, Msg, access, confirm, effects, page};
use crate::modal::Modal;
use crate::toast::{NewToast, ToastAction, Tone};

impl App {
    pub fn duplicates(&self) -> &Duplicates {
        &self.duplicates
    }

    pub fn recent_folders(&self) -> &[String] {
        &self.disk_map.memory.duplicate_folders
    }

    pub(super) fn duplicates_access(&self) -> Laid<Message> {
        let items = access::page(&self.duplicates, self.recent_folders(), &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::Duplicates)).collect(), self.screen.key())
    }

    pub(super) fn duplicates_update(&mut self, msg: Msg) -> Task<Message> {
        if let Msg::Folder(_) = &msg {
            self.typing = true;
        }
        let effects = self.duplicates.update(msg, unix_ms());
        Task::batch(effects.into_iter().map(|e| self.duplicates_effect(e)).collect::<Vec<_>>())
    }

    fn duplicates_effect(&mut self, effect: Effect) -> Task<Message> {
        match effect {
            Effect::Pick => effects::pick().map(Message::Duplicates),
            Effect::Search { number, folder, cancel } => {
                effects::search(number, folder, cancel, &self.settings).map(Message::Duplicates)
            }
            Effect::SecondLater(number) => after(Duration::from_secs(1), Message::Duplicates(Msg::Second(number))),
            Effect::Remember(folder) => {
                self.disk_map.memory.remember_folder(&folder);
                self.save_disk_memory()
            }
            Effect::ToTop => operation::scroll_to(page::PAGE_ID, operation::AbsoluteOffset { x: None, y: Some(0.0) }),
            Effect::Ask(question) => {
                self.modal = Some(Modal::Duplicates(question));
                Task::none()
            }
            Effect::Move(paths) => effects::move_them(paths).map(Message::Duplicates),
            Effect::SayMoved(n, batches) => {
                let words = self.catalog.t("duplicates.toasts.moved", &[("count", count(n))]);
                let undo = self.catalog.t("dashboardQolV3.undo.action", &[]);
                self.toast(NewToast {
                    tone: Tone::Success,
                    detail: Some(self.catalog.t("duplicates.toasts.restoreHint", &[])),
                    action: Some((undo, ToastAction::Undo(batches))),
                    ..NewToast::new(words)
                })
            }
            Effect::SayFailed(n) => {
                let words = self.catalog.t("duplicates.toasts.failed", &[("count", count(n))]);
                let detail = Some(self.catalog.t("duplicates.toasts.failedDetail", &[]));
                self.toast(NewToast { tone: Tone::Danger, detail, ..NewToast::new(words) })
            }
        }
    }

    pub(super) fn duplicates_answer(&mut self, msg: confirm::Msg) -> Task<Message> {
        let closed = self.close_modal(false);
        match msg {
            confirm::Msg::Close => closed,
            confirm::Msg::Confirm => Task::batch([closed, self.duplicates_update(Msg::MoveThem)]),
        }
    }
}
