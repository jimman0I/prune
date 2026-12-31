//! The Startup screen in the app: its messages, its keys and the work it asks for.
use std::time::Duration;

use iced::Task;
use iced::widget::operation;
use prune_core::i18n::{FluentValue, count};
use prune_core::interface::{self, Mode};
use prune_core::startup::export::{Format, Words, write};
use prune_core::startup::model::Item as Entry;

use super::{App, KeyInput, Message, after, unix_ms};
use crate::access::{Laid, lay};
use crate::applications::RowMove;
use crate::modal::{Modal, ModalMsg};
use crate::startup::add::{self, Add};
use crate::startup::careful::Ask;
use crate::startup::picks::{self, Picks};
use crate::startup::state::{Said, Taken, Which};
use crate::startup::{Effect, Msg, Startup, access, effects, page};
use crate::toast::{NewToast, ToastAction, Tone};

/// How long a program that was started or ended has before the list is read.
const SETTLE: Duration = Duration::from_millis(1200);

impl App {
    pub fn startup(&self) -> &Startup {
        &self.startup
    }

    pub(super) fn startup_access(&self) -> (Option<String>, Laid<Message>) {
        let c = self.disk_map_ctx();
        let map = |items: Vec<crate::access::Item<Msg>>| items.into_iter().map(|i| i.map(&Message::Startup)).collect();
        match &self.startup.menu {
            Some(menu) => (Some(menu.name.clone()), lay(map(access::menu(menu, &c)), &menu.name)),
            None => (
                None,
                lay(
                    map(access::page(&self.startup, &c, self.startup_columns(), &self.startup_order())),
                    self.screen.key(),
                ),
            ),
        }
    }

    pub(super) fn startup_opened(&mut self) -> Task<Message> {
        let effects = self.startup.opened();
        self.startup_effects(effects)
    }

    /// Simple mode says on the Dashboard what can wait, so it reads the list.
    pub(super) fn startup_for_dashboard(&mut self) -> Task<Message> {
        match interface::mode(&self.settings) {
            Mode::Simple => self.startup_opened(),
            Mode::Full => Task::none(),
        }
    }

    pub(super) fn open_picks(&mut self) {
        if let Some(picks) = Picks::of(self.startup.list()) {
            self.modal = Some(Modal::StartupPicks(picks));
        }
    }

    /// Through the same switch as one entry, so each can be turned back on.
    pub(super) fn turn_off_picks(&mut self) -> Task<Message> {
        let Some(Modal::StartupPicks(picks)) = &self.modal else { return Task::none() };
        let on = picks::lines(self.startup.list());
        let ids: Vec<String> = picks.ticked().into_iter().filter(|id| on.iter().any(|l| &l.id == id)).collect();
        let closed = self.close_modal(false);
        let switched = ids.into_iter().map(|id| self.startup_update(Msg::Toggle(id))).collect::<Vec<_>>();
        Task::batch(switched.into_iter().chain([closed]))
    }

    /// The question was answered: this one goes off.
    pub(super) fn turn_off_asked(&mut self) -> Task<Message> {
        let Some(Modal::StartupCareful(ask)) = &self.modal else { return Task::none() };
        let id = ask.id.clone();
        let closed = self.close_modal(false);
        Task::batch([self.startup_update(Msg::TurnOff(id)), closed])
    }

    /// Something elsewhere brought entries back.
    pub(super) fn startup_changed(&mut self) -> Task<Message> {
        self.startup_update(Msg::Refresh)
    }

    pub(super) fn startup_update(&mut self, msg: Msg) -> Task<Message> {
        if let Msg::Search(_) = &msg {
            self.typing = true;
        }
        let catalog = self.catalog;
        let effects = self.startup.update(msg, || catalog.t("startup.export.button", &[]));
        self.startup_effects(effects)
    }

    fn startup_effects(&mut self, effects: Vec<Effect>) -> Task<Message> {
        Task::batch(effects.into_iter().map(|e| self.startup_effect(e)).collect::<Vec<_>>())
    }

    /// The screen's own keys; `None` for one that is not.
    pub(super) fn startup_key(&mut self, k: &KeyInput) -> Option<Task<Message>> {
        if self.startup.menu.is_some() {
            let msg = match k.key.as_str() {
                "Escape" | "Tab" => Msg::CloseMenu,
                "Enter" => Msg::MenuEnter,
                "ArrowUp" => Msg::MenuKey(RowMove::Up),
                "ArrowDown" => Msg::MenuKey(RowMove::Down),
                "Home" => Msg::MenuKey(RowMove::Home),
                "End" => Msg::MenuKey(RowMove::End),
                _ => return None,
            };
            return Some(self.startup_update(msg));
        }
        // The first Escape clears the search and stays in it.
        if self.typing && k.key == "Escape" && !self.startup.query.is_empty() {
            let cleared = self.startup_update(Msg::Search(String::new()));
            return Some(Task::batch([cleared, operation::focus(page::SEARCH_ID)]));
        }
        None
    }

    fn startup_effect(&mut self, effect: Effect) -> Task<Message> {
        match effect {
            Effect::Read(number) => effects::list(number).map(Message::Startup),
            Effect::ReadSoon => after(SETTLE, Message::Startup(Msg::Refresh)),
            Effect::LoadIcons(items) => effects::load_icons(items).map(Message::Startup),
            Effect::Switch { id, enabled } => effects::switch(id, enabled).map(Message::Startup),
            Effect::AskToTurnOff { id, name, why } => {
                self.modal = Some(Modal::StartupCareful(Ask { id, name, why }));
                Task::none()
            }
            Effect::Process { id, name, run } => effects::process(id, name, run).map(Message::Startup),
            Effect::OpenLocation(item) => effects::open_location(item).map(Message::Startup),
            Effect::OpenFolder(item) => effects::open_folder(item).map(Message::Startup),
            Effect::Copy(path) => iced::clipboard::write(path),
            Effect::Remove(taken, batch) => {
                let name = match &taken {
                    Taken::One { name, .. } => name.clone(),
                    Taken::All { which: Which::Broken, .. } => self.catalog.t("startup.removeInvalid.batchName", &[]),
                    Taken::All { which: Which::Disabled, .. } => {
                        self.catalog.t("startup.removeDisabled.batchName", &[])
                    }
                };
                effects::remove(taken, batch, name, self.uninstall_options()).map(Message::Startup)
            }
            Effect::Export(format) => {
                let kind = format.extension();
                let name = prune_core::disk::export::file_name("startup", kind, unix_ms());
                effects::export(name, kind, self.startup_export(format)).map(Message::Startup)
            }
            Effect::AskToAdd => {
                let number = self.generation();
                self.modal = Some(Modal::AddStartup(Box::new(Add::new(number))));
                operation::focus(add::NAME_ID)
            }
            Effect::Say(said) => self.startup_says(said),
        }
    }

    /// The entries that are showing, as a file.
    pub fn startup_export(&self, format: Format) -> String {
        let t = |key: &str| self.catalog.t(key, &[]);
        let words = Words {
            title: t("startup.export.title"),
            columns: [
                t("startup.columns.name"),
                t("startup.columns.command"),
                t("startup.columns.publisher"),
                t("startup.export.location"),
                t("startup.columns.status"),
            ],
        };
        let list = self.startup.list();
        let shown: Vec<&Entry> = self.startup.shown().into_iter().map(|i| &list[i]).collect();
        write(&shown, format, &words, |item| t(page::status_key(item)))
    }

    fn startup_says(&mut self, said: Said) -> Task<Message> {
        let name = |key: &str, name: &str| self.catalog.t(key, &[("name", FluentValue::from(name.to_owned()))]);
        let toast = match said {
            Said::Copied => NewToast::new(self.catalog.t("startup.pathCopied", &[])),
            Said::Started(who) => NewToast::new(name("startup.menu.started", &who)),
            Said::Ended(who) => NewToast::new(name("startup.menu.ended", &who)),
            Said::Failed(why) => {
                let words = self.catalog.t("startup.menu.failed", &[("error", FluentValue::from(why))]);
                NewToast { tone: Tone::Danger, ..NewToast::new(words) }
            }
            Said::Removed(taken, batch) => {
                let many = |key: &str, n: usize| self.catalog.t(key, &[("n", count(n))]);
                let words = match taken {
                    Taken::One { name: who, .. } => name("startup.remove.toast", &who),
                    Taken::All { which: Which::Broken, count } => many("startup.removeInvalid.toast", count),
                    Taken::All { which: Which::Disabled, count } => many("startup.removeDisabled.toast", count),
                };
                let undo = self.catalog.t("dashboardQolV3.undo.action", &[]);
                let action = batch.map(|b| (undo, ToastAction::Undo(vec![b])));
                NewToast { tone: Tone::Success, action, ..NewToast::new(words) }
            }
        };
        self.toast(toast)
    }

    pub(super) fn add_startup_update(&mut self, effect: add::Effect) -> Task<Message> {
        let dialog = |m: add::Msg| Message::Modal(ModalMsg::AddStartup(m));
        match effect {
            add::Effect::Browse(number) => effects::pick_program(number).map(dialog),
            add::Effect::Add { number, name, command, machine, kind } => {
                effects::add_entry(number, name, command, machine, kind).map(dialog)
            }
            add::Effect::Close => self.close_modal(false),
            add::Effect::Added(name) => {
                let closed = self.close_modal(false);
                let words = self.catalog.t("startup.add.added", &[("name", FluentValue::from(name))]);
                Task::batch([closed, self.toast(NewToast::new(words)), self.startup_changed()])
            }
        }
    }
}
