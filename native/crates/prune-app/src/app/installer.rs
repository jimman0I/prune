//! The Installer screen in the app: its messages and the work it asks for.
use iced::Task;
use prune_core::i18n::FluentValue;
use prune_core::interface::INSTALLER;

use super::{App, Message};
use crate::access::{Laid, lay};
use crate::installer::{Effect, Msg, Said, access, effects};
use crate::screen::Screen;
use crate::toast::{NewToast, Tone};

impl App {
    pub fn installer(&self) -> &crate::installer::Installer {
        &self.installer
    }

    pub(super) fn installer_access(&self) -> Laid<Message> {
        let items = access::page(&self.installer, &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::Installer)).collect(), self.screen.key())
    }

    pub(super) fn installer_opened(&mut self) -> Task<Message> {
        let effects = self.installer.opened();
        self.installer_effects(effects)
    }

    /// The screen with sample apps, from the Modules page.
    pub(super) fn installer_preview(&mut self) -> Task<Message> {
        self.installer.update(Msg::Preview);
        self.go(Screen::Installer)
    }

    pub(super) fn installer_update(&mut self, msg: Msg) -> Task<Message> {
        if let Msg::Query(_) = &msg {
            self.typing = true;
        }
        let effects = self.installer.update(msg);
        self.installer_effects(effects)
    }

    fn installer_effects(&mut self, effects: Vec<Effect>) -> Task<Message> {
        Task::batch(effects.into_iter().map(|e| self.installer_effect(e)).collect::<Vec<_>>())
    }

    fn installer_effect(&mut self, effect: Effect) -> Task<Message> {
        match effect {
            Effect::Look => effects::look().map(Message::Installer),
            Effect::Search(n, words) => effects::search(n, words).map(Message::Installer),
            Effect::Show(n, package) => effects::show(n, package).map(Message::Installer),
            Effect::PickList => effects::pick_list().map(Message::Installer),
            Effect::PickSave => effects::pick_save().map(Message::Installer),
            Effect::Install(package) => effects::install(package).map(Message::Installer),
            Effect::SwitchOn => self.switch_module_on(INSTALLER),
            Effect::Say(said) => self.installer_said(said),
        }
    }

    fn installer_said(&mut self, said: Said) -> Task<Message> {
        let toast = match said {
            Said::Done(done) => {
                let counts =
                    [("installed", FluentValue::from(done.installed)), ("failed", FluentValue::from(done.failed))];
                let words = self.catalog.t("installer.done", &counts);
                let tone = if done.failed > 0 { Tone::Warning } else { Tone::Success };
                NewToast { tone, ..NewToast::new(words) }
            }
            Said::Saved { name, count } => {
                let parts = [("name", FluentValue::from(name)), ("count", FluentValue::from(count))];
                let words = self.catalog.t("installer.saved", &parts);
                NewToast { tone: Tone::Success, ..NewToast::new(words) }
            }
            Said::Failed(why) => {
                let words = self.catalog.t("installer.error", &[("error", FluentValue::from(why))]);
                NewToast { tone: Tone::Danger, ..NewToast::new(words) }
            }
        };
        self.toast(toast)
    }
}
