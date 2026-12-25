//! The Broken shortcuts screen in the app: its messages and the work it asks for.
use iced::Task;
use prune_core::i18n::FluentValue;
use prune_core::interface::BROKEN_SHORTCUTS;
use prune_core::removal::quarantine::QuarantineOptions;
use prune_core::shortcuts::{ignored, set_ignored};
use serde_json::Value;

use super::{App, Message};
use crate::access::{Laid, lay};
use crate::broken_links::{Effect, Msg, Said, access, effects};
use crate::screen::Screen;
use crate::toast::{NewToast, ToastAction, Tone};

impl App {
    pub(super) fn broken_access(&self) -> Laid<Message> {
        let items = access::page(&self.broken, &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::BrokenLinks)).collect(), self.screen.key())
    }

    pub(super) fn broken_opened(&mut self) -> Task<Message> {
        self.broken.ignored = ignored(&self.settings);
        let effects = self.broken.opened();
        self.broken_effects(effects)
    }

    /// The screen with sample shortcuts, from the Modules page.
    pub(super) fn broken_preview(&mut self) -> Task<Message> {
        self.broken.update(Msg::Preview);
        self.go(Screen::BrokenShortcuts)
    }

    /// What is on disk has changed while the list may be showing it.
    pub(super) fn broken_changed(&mut self) -> Task<Message> {
        if self.screen == Screen::BrokenShortcuts { self.broken_update(Msg::Refresh) } else { Task::none() }
    }

    pub(super) fn broken_update(&mut self, msg: Msg) -> Task<Message> {
        let effects = self.broken.update(msg);
        self.broken_effects(effects)
    }

    fn broken_effects(&mut self, effects: Vec<Effect>) -> Task<Message> {
        Task::batch(effects.into_iter().map(|e| self.broken_effect(e)).collect::<Vec<_>>())
    }

    fn broken_effect(&mut self, effect: Effect) -> Task<Message> {
        match effect {
            Effect::Read(n) => effects::read(n).map(Message::BrokenLinks),
            Effect::Remove(paths) => {
                let delete_locked_on_restart = self.uninstall_options().delete_locked_on_restart;
                let options = QuarantineOptions { delete_locked_on_restart, ..QuarantineOptions::default() };
                effects::remove(paths, options).map(Message::BrokenLinks)
            }
            Effect::Pick(path) => effects::pick(path).map(Message::BrokenLinks),
            Effect::SaveIgnored(paths) => {
                set_ignored(&mut self.settings, &paths);
                self.save_settings()
            }
            Effect::SwitchOn => {
                self.settings.set_rest(BROKEN_SHORTCUTS, Value::Bool(true));
                self.save_settings()
            }
            Effect::Say(said) => self.broken_said(said),
        }
    }

    fn broken_said(&mut self, said: Said) -> Task<Message> {
        let undo = |app: &App, batch: String| {
            let word = app.catalog.t("dashboardQolV3.undo.action", &[]);
            Some((word, ToastAction::Undo(vec![batch])))
        };
        let toast = match said {
            Said::Removed { count, batch, kept } => {
                let words = self.catalog.t("brokenShortcuts.removed", &[("count", FluentValue::from(count))]);
                let tone = if kept.is_some() { Tone::Warning } else { Tone::Success };
                NewToast { tone, detail: kept, action: undo(self, batch), ..NewToast::new(words) }
            }
            Said::Changed { name, batch } => {
                let words = self.catalog.t("brokenShortcuts.changed", &[("name", FluentValue::from(name))]);
                NewToast { tone: Tone::Success, action: undo(self, batch), ..NewToast::new(words) }
            }
            Said::Failed(why) => {
                let words = self.catalog.t("brokenShortcuts.failed", &[("error", FluentValue::from(why))]);
                NewToast { tone: Tone::Danger, ..NewToast::new(words) }
            }
        };
        self.toast(toast)
    }
}
