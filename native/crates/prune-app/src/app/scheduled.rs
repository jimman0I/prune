//! The Scheduled clean in the app. The schedule is the one Settings has, so a
//! change here is saved and followed the same way.
use iced::Task;

use super::{App, Message};
use crate::access::{Laid, lay};
use crate::scheduled::{Effect, Msg, access};

impl App {
    pub fn scheduled(&self) -> &crate::scheduled::Scheduled {
        &self.scheduled
    }

    pub(super) fn scheduled_access(&self) -> Laid<Message> {
        let items = access::page(&self.scheduled, &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::ScheduledClean)).collect(), self.screen.key())
    }

    pub(super) fn scheduled_follow(&mut self) {
        self.scheduled.follow(self.settings.rest.get("automation"));
    }

    pub(super) fn scheduled_opened(&mut self) -> Task<Message> {
        self.scheduled_follow();
        Task::none()
    }

    pub(super) fn scheduled_update(&mut self, msg: Msg) -> Task<Message> {
        let effects = self.scheduled.update(msg);
        let tasks: Vec<_> = effects.into_iter().map(|Effect::Automation(value)| self.set_automation(value)).collect();
        Task::batch(tasks)
    }
}
