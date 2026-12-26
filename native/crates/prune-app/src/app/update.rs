//! The update button in the app: what the check found, the download, and closing
//! for the installer.
use iced::Task;
use prune_core::update_install;

use super::{App, KeyInput, Message};
use crate::rail::Stop;
use crate::settings::state::is_true;
use crate::update_button::{self, Effect, Msg, Phase, UpdateButton};

impl App {
    /// The rows of the side bar now.
    pub fn stops(&self) -> Vec<Stop> {
        Stop::order(self.mode(), self.offered_update().is_some(), self.modules())
    }

    pub fn update_is_open(&self) -> bool {
        self.update_button.open
    }

    /// Keys while the update screen is up: Escape leaves it, Enter presses its
    /// main button, and the side bar's own keys work as everywhere.
    pub(super) fn update_key(&mut self, k: &KeyInput) -> Task<Message> {
        let on_a_row = self.focus.is_some_and(|stop| stop != Stop::Update);
        match k.key.as_str() {
            "Escape" => self.update_pressed(Msg::Later),
            "Enter" if !on_a_row => self.update_pressed(Msg::Press),
            _ => self.shell_key(k),
        }
    }

    pub fn offered_update(&self) -> Option<&UpdateButton> {
        self.update_button.found.is_some().then_some(&self.update_button)
    }

    /// For the pictures and the tests: a copy an installer put there, or not.
    pub fn set_installed(&mut self, installed: bool) {
        self.update_button.installed = installed;
    }

    /// For the pictures: a phase that takes a real download to reach.
    pub fn set_update_phase(&mut self, phase: Phase) {
        self.update_button.phase = phase;
    }

    fn updates_by_itself(&self) -> bool {
        is_true(&self.settings, "updateCheck") && is_true(&self.settings, "autoInstallUpdates")
    }

    /// After a check, or a change to either switch about updates.
    pub(super) fn follow_update(&mut self) -> Task<Message> {
        // A check that is under way or failed takes nothing back.
        let found = self.settings_page.found().or(self.update_button.found.as_ref()).cloned();
        let found = found.filter(|_| is_true(&self.settings, "updateCheck"));
        let effects = self.update_button.offer(found, self.updates_by_itself());
        self.update_effects(effects)
    }

    pub(super) fn update_pressed(&mut self, msg: Msg) -> Task<Message> {
        if matches!(msg, Msg::Show) {
            // Nothing of the screen underneath stays open over this one.
            self.applications.menu = None;
            self.disk_map.menu = None;
            self.startup.menu = None;
            self.typing = false;
        }
        let effects = self.update_button.update(msg);
        self.update_effects(effects)
    }

    fn update_effects(&mut self, effects: Vec<Effect>) -> Task<Message> {
        let mut work = Vec::new();
        for effect in effects {
            work.push(match effect {
                Effect::Download(run, version, install) => update_button::download(run, version, install),
                Effect::OpenPage(found) => update_button::open_page(found),
                Effect::Install => self.hand_over(),
            });
        }
        let waits = self.updates_by_itself() && self.update_button.phase == Phase::Ready;
        update_button::install_on_quit(self.update_button.ready.clone().filter(|_| waits));
        Task::batch(work)
    }

    /// Starts the installer, which waits for this process to end, and ends it.
    fn hand_over(&mut self) -> Task<Message> {
        let Some(ready) = self.update_button.ready.clone().filter(|_| self.settings_path.is_some()) else {
            return Task::none();
        };
        match update_install::launch(&ready, true) {
            Ok(()) => {
                self.save_window_state();
                iced::exit()
            }
            Err(why) => {
                self.update_button.stuck(why);
                Task::none()
            }
        }
    }
}
