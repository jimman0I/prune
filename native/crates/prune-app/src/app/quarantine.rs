//! The Quarantine screen in the app: its messages, the work it asks for, and who
//! else has to hear that something came back.
use iced::Task;
use iced::widget::operation;

use super::{App, Message, after};
use crate::access::{Laid, lay};
use crate::quarantine::state::ARM_DELAY_MS;
use crate::quarantine::words::Rules;
use crate::quarantine::{Effect, Msg, Quarantine, Tab, access, effects, page};
use crate::screen::Screen;

impl App {
    pub fn quarantine(&self) -> &Quarantine {
        &self.quarantine
    }

    pub(super) fn quarantine_rules(&self) -> Rules {
        Rules::from_settings(&self.settings)
    }

    pub(super) fn quarantine_access(&self) -> Laid<Message> {
        let items = access::page(&self.quarantine, self.quarantine_rules(), &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::Quarantine)).collect(), self.screen.key())
    }

    /// The screen, on this tab.
    pub(super) fn open_kept(&mut self, tab: Tab) -> Task<Message> {
        let shown = self.quarantine_update(Msg::Show(tab));
        Task::batch([self.go(Screen::Quarantine), shown])
    }

    pub(super) fn quarantine_opened(&mut self) -> Task<Message> {
        let effects = self.quarantine.opened();
        self.quarantine_effects(effects)
    }

    /// What is kept has changed while the screen may be showing it.
    pub(super) fn quarantine_changed(&mut self) -> Task<Message> {
        if self.screen == Screen::Quarantine { self.quarantine_update(Msg::Refresh) } else { Task::none() }
    }

    pub(super) fn quarantine_update(&mut self, msg: Msg) -> Task<Message> {
        let effects = self.quarantine.update(msg);
        self.quarantine_effects(effects)
    }

    fn quarantine_effects(&mut self, effects: Vec<Effect>) -> Task<Message> {
        Task::batch(effects.into_iter().map(|e| self.quarantine_effect(e)).collect::<Vec<_>>())
    }

    fn quarantine_effect(&mut self, effect: Effect) -> Task<Message> {
        match effect {
            Effect::ReadBatches(n) => effects::batches(n).map(Message::Quarantine),
            Effect::ReadBackups(n) => effects::backups(n).map(Message::Quarantine),
            Effect::ReadHistory(n) => effects::history(n).map(Message::Quarantine),
            Effect::ArmLater(turn) => {
                after(std::time::Duration::from_millis(ARM_DELAY_MS), Message::Quarantine(Msg::Arm(turn)))
            }
            Effect::ToTop => operation::scroll_to(page::PAGE_ID, operation::AbsoluteOffset { x: None, y: Some(0.0) }),
            Effect::Restore(dir) => effects::restore(dir).map(Message::Quarantine),
            Effect::Delete(dir) => effects::delete(dir).map(Message::Quarantine),
            Effect::Empty => effects::empty().map(Message::Quarantine),
            Effect::RestoreBackup(id) => effects::restore_backup(id).map(Message::Quarantine),
            Effect::DeleteBackup(id) => effects::delete_backup(id).map(Message::Quarantine),
            Effect::ClearHistory => effects::clear_history().map(Message::Quarantine),
            Effect::CameBack(dir) => self.came_back(&[dir]),
            // Registry keys and scheduled tasks: programs and startup entries.
            Effect::BackupCameBack => {
                Task::batch([self.startup_changed(), self.applications.refresh().map(Message::Applications)])
            }
        }
    }

    /// These batches are no longer in Quarantine but where they were: whoever had
    /// counted their files as gone counts them again.
    pub(super) fn came_back(&mut self, batches: &[String]) -> Task<Message> {
        let batches = || batches.to_vec();
        // Files a clean had moved: Deep Clean's rows offer them again.
        let rows = self.deep_clean_update(crate::deep_clean::Msg::Restored(batches()));
        // And the Disk Map counts what it had taken out.
        let map = self.disk_map_update(crate::disk_map::Msg::Restored(batches()));
        // And so do the sets of duplicates.
        let copies = self.duplicates_update(crate::duplicates::Msg::Restored(batches()));
        let startup = self.startup_changed();
        // A shortcut that came back may be broken again.
        let shortcuts = self.broken_changed();
        let restored = crate::deep_clean::junk_dialog::Msg::Restored(batches());
        let junk = self.modal_update(crate::modal::ModalMsg::Junk(restored));
        // What came back is installed again: the list is read again.
        let programs = self.applications.refresh().map(Message::Applications);
        Task::batch([rows, map, copies, startup, shortcuts, junk, programs])
    }
}
