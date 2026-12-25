//! Report a bug, and What's new after an update (3.x `useWhatsNew.js`).
use std::time::Duration;

use iced::Task;
use iced::widget::operation;
use prune_core::bug_report as report;
use prune_core::interface::{self, Mode};
use prune_core::whats_new::{Place, entry_for, is_due};
use serde_json::Value;

use super::{App, Message, after};
use crate::bug_report::{self, BugReport, DETAILS_ID, TITLE_ID};
use crate::deep_clean::state::VERSION;
use crate::modal::{Modal, ModalMsg, PANICKED, worker_or};
use crate::mode_choice::ModeChoice;
use crate::screen::Screen;
use crate::settings::Tab;
use crate::whats_new::{self, WhatsNew};

/// Long enough for the window to be drawn and looked at.
const SETTLE: Duration = Duration::from_millis(700);
const SEEN: &str = "lastSeenVersion";

/// A dialog that comes by itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Notice {
    ModeQuestion,
    WhatsNew,
}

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

    /// What still has to come by itself. The Simple or Full question goes
    /// first, so that What's new leads through the side bar they chose.
    pub fn next_notice(&self) -> Option<Notice> {
        match interface::chosen(&self.settings) {
            None => Some(Notice::ModeQuestion),
            Some(_) => self.whats_new_due().then_some(Notice::WhatsNew),
        }
    }

    /// Has the next notice come soon. Not for a window that saves nothing (the
    /// renders, the tests).
    pub(super) fn notices_soon(&self) -> Task<Message> {
        match self.next_notice().filter(|_| self.settings_path.is_some()) {
            Some(Notice::ModeQuestion) => after(SETTLE, Message::ModeQuestionDue),
            Some(Notice::WhatsNew) => after(SETTLE, Message::WhatsNewDue),
            None => Task::none(),
        }
    }

    /// Its moment came. Like What's new, it waits its turn.
    pub(super) fn mode_question_comes(&mut self) {
        let unanswered = interface::chosen(&self.settings).is_none();
        if unanswered && !self.hidden_to_tray && self.modal.is_none() && !self.warning_is_open() {
            let picked = interface::offered(&self.settings);
            self.modal = Some(Modal::ModeChoice(ModeChoice { picked }));
        }
    }

    pub(super) fn answer_mode(&mut self, mode: Mode) -> Task<Message> {
        interface::choose(&mut self.settings, mode);
        let saved = self.save_settings();
        self.anchor_mark();
        let closed = self.close_modal(false);
        let startup = match self.screen {
            Screen::Dashboard if self.settings_path.is_some() => self.startup_for_dashboard(),
            _ => Task::none(),
        };
        Task::batch([saved, closed, startup])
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
