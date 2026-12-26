//! The Installer screen in the app: its messages and the work it asks for.
use iced::Task;
use prune_core::i18n::FluentValue;

use super::{App, Message};
use crate::access::{Laid, lay};
use crate::installer::{Effect, Kind, Msg, Said, access, effects};
use crate::toast::{NewToast, Tone};

impl App {
    pub fn installer(&self) -> &crate::installer::Installer {
        &self.installer
    }

    pub(super) fn installer_access(&self) -> Laid<Message> {
        let items = access::page(&self.installer, &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::Installer)).collect(), self.screen.key())
    }

    pub fn updates(&self) -> &crate::installer::Installer {
        &self.updates
    }

    pub(super) fn updates_access(&self) -> Laid<Message> {
        let items = access::page(&self.updates, &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::Updates)).collect(), self.screen.key())
    }

    fn list_of(&mut self, kind: Kind) -> &mut crate::installer::Installer {
        match kind {
            Kind::Install => &mut self.installer,
            Kind::Update => &mut self.updates,
        }
    }

    pub(super) fn installer_opened(&mut self, kind: Kind) -> Task<Message> {
        let effects = self.list_of(kind).opened();
        self.installer_effects(kind, effects)
    }

    pub(super) fn installer_update(&mut self, kind: Kind, msg: Msg) -> Task<Message> {
        if let Msg::Query(_) = &msg {
            self.typing = true;
        }
        let effects = self.list_of(kind).update(msg);
        self.installer_effects(kind, effects)
    }

    fn installer_effects(&mut self, kind: Kind, effects: Vec<Effect>) -> Task<Message> {
        Task::batch(effects.into_iter().map(|e| self.installer_effect(kind, e)).collect::<Vec<_>>())
    }

    fn installer_effect(&mut self, kind: Kind, effect: Effect) -> Task<Message> {
        // Each list's answers go back to it.
        let back: fn(Msg) -> Message = match kind {
            Kind::Install => Message::Installer,
            Kind::Update => Message::Updates,
        };
        match effect {
            Effect::Look => effects::look().map(back),
            Effect::Search(n, words) => effects::search(n, words).map(back),
            Effect::Show(n, package) => effects::show(n, package).map(back),
            Effect::Check(n) => effects::check(n).map(back),
            Effect::PickList => effects::pick_list().map(back),
            Effect::PickSave => effects::pick_save().map(back),
            Effect::Install(package) => effects::install(package).map(back),
            Effect::Upgrade(package) => effects::upgrade(package).map(back),
            Effect::Say(said) => self.installer_said(kind, said),
        }
    }

    fn installer_said(&mut self, kind: Kind, said: Said) -> Task<Message> {
        let toast = match said {
            Said::Done(done) => {
                let counts =
                    [("installed", FluentValue::from(done.installed)), ("failed", FluentValue::from(done.failed))];
                let key = match kind {
                    Kind::Install => "installer.done",
                    Kind::Update => "updates.done",
                };
                let words = self.catalog.t(key, &counts);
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
