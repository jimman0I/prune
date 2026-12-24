//! Report a bug, and What's new after an update (3.x `useWhatsNew.js`).
use std::time::Duration;

use iced::Task;
use iced::widget::operation;
use prune_core::bug_report as report;
use prune_core::whats_new::{Place, entry_for, is_due};
use serde_json::Value;

use super::{App, Message, after};
use crate::bug_report::{self, BugReport, DETAILS_ID, TITLE_ID};
use crate::deep_clean::state::VERSION;
use crate::modal::{Modal, ModalMsg, PANICKED, worker_or};
use crate::screen::Screen;
use crate::settings::Tab;
use crate::whats_new::{self, WhatsNew};

/// Long enough for the window to be drawn and looked at.
const SETTLE: Duration = Duration::from_millis(700);
const SEEN: &str = "lastSeenVersion";

impl App {
    pub(super) fn open_bug_report(&mut self) -> Task<Message> {
        if self.modal.is_some() {
            return Task::none();
        }
        let programs = self.applications.list_arrived().then(|| self.applications.programs().len());
        let dialog = BugReport::new(self.generation(), report::info(VERSION), programs);
        self.modal = Some(Modal::BugReport(Box::new(dialog)));
        operation::focus(TITLE_ID)
    }

    pub(super) fn bug_report_effect(&mut self, effect: bug_report::Effect) -> Task<Message> {
        use bug_report::{Effect, Msg};
        match effect {
            Effect::Open { number, url } => {
                let answer = move |a| Message::Modal(ModalMsg::BugReport(Msg::Opened(number, a)));
                worker_or(move |send| send(answer(report::open(&url))), Some(answer(Err(PANICKED.into()))))
            }
            Effect::Copy(text) => iced::clipboard::write(text),
            Effect::ToDetails => operation::focus(DETAILS_ID),
            Effect::Close => self.close_modal(false),
        }
    }

    fn whats_new_due(&self) -> bool {
        !self.whats_new_settled && is_due(VERSION, self.settings.rest.get(SEEN).and_then(Value::as_str))
    }

    /// Has What's new come by itself soon, if it still has to. Not for a window
    /// that saves nothing (the renders, the tests).
    pub(super) fn whats_new_soon(&self) -> Task<Message> {
        if self.settings_path.is_none() || !self.whats_new_due() {
            return Task::none();
        }
        after(SETTLE, Message::WhatsNewDue)
    }

    /// Its moment came. Behind a dialog or in the tray it waits for another one.
    pub(super) fn whats_new_comes(&mut self) {
        if self.whats_new_due() && !self.hidden_to_tray && self.modal.is_none() && !self.warning_is_open() {
            self.open_whats_new(true);
        }
    }

    pub(super) fn open_whats_new(&mut self, unasked: bool) {
        let Some(entry) = entry_for(VERSION).filter(|_| self.modal.is_none()) else { return };
        // Read by hand, it need not come by itself this time.
        self.whats_new_settled = true;
        self.modal = Some(Modal::WhatsNew(WhatsNew { entry, unasked }));
    }

    pub(super) fn whats_new_answer(&mut self, unasked: bool, msg: whats_new::Msg) -> Task<Message> {
        let mut saved = Task::none();
        if unasked {
            self.settings.set_rest(SEEN, Value::String(VERSION.into()));
            saved = self.save_settings();
        }
        let closed = self.close_modal(false);
        let gone = match msg {
            whats_new::Msg::Close => Task::none(),
            whats_new::Msg::Show(Place::Dashboard) => self.go(Screen::Dashboard),
            whats_new::Msg::Show(Place::Applications) => self.go(Screen::Applications),
            whats_new::Msg::Show(Place::Quarantine) => self.go(Screen::Quarantine),
            whats_new::Msg::Show(Place::SettingsGeneral) => {
                let shown = self.settings_update(crate::settings::Msg::Show(Tab::General));
                Task::batch([shown, self.go(Screen::Settings)])
            }
        };
        Task::batch([saved, closed, gone])
    }
}
