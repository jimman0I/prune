//! The More features tab in the app: adding and removing the optional screens,
//! and looking at one with made-up data. A look is drawn from its own state, so
//! the real screen is never touched, and everything on it sends nothing.
use iced::widget::column;
use iced::{Element, Length, Task};
use serde_json::Value;

use super::{App, Message};
use crate::access::{Item, Laid, lay};
use crate::features::{self, Msg, Preview};
use crate::screen::Screen;

impl App {
    pub(super) fn features_update(&mut self, msg: Msg) -> Task<Message> {
        match msg {
            Msg::Preview(screen) => {
                self.preview = Preview::of(screen);
                Task::none()
            }
            Msg::Back => {
                self.preview = None;
                Task::none()
            }
            Msg::Add(screen) => {
                let Some(key) = features::setting(screen) else { return Task::none() };
                // Added from a look at it: on to the real thing.
                let looking = self.preview.is_some();
                self.offer_other(screen);
                let saved = self.switch_module_on(key);
                if looking { Task::batch([saved, self.go(screen)]) } else { saved }
            }
            Msg::Remove(screen) => {
                let Some(key) = features::setting(screen) else { return Task::none() };
                self.settings.set_rest(key, Value::Bool(false));
                self.anchor_mark();
                // The model is the one thing downloaded for a module: it goes with it.
                if screen == Screen::Organizer {
                    self.organizer.assist.stop();
                    let gone = crate::modal::worker_or(
                        |_| prune_core::local_model::remove(&prune_core::local_model::folder()),
                        None,
                    );
                    return Task::batch([gone, self.save_settings()]);
                }
                // Its run stops with it; a schedule set in Settings is not its own.
                self.scheduled_follow();
                if screen == crate::screen::Screen::ScheduledClean && self.scheduled.on() {
                    let off = self.scheduled_update(crate::scheduled::Msg::Turn(false));
                    return Task::batch([off, self.save_settings()]);
                }
                self.save_settings()
            }
        }
    }

    /// Asks once, the first time, about the module that goes with `added`;
    /// having the other one already counts as the once.
    fn offer_other(&mut self, added: Screen) {
        let Some((screen, asked)) = crate::offer::other(added) else { return };
        if self.settings.rest.get(asked) == Some(&Value::Bool(true)) {
            return;
        }
        self.settings.set_rest(asked, Value::Bool(true));
        if !screen.is_on(self.modules()) {
            self.show_modal(crate::modal::Modal::Offer(crate::offer::Offer { screen }));
        }
    }

    pub(super) fn features_view(&self) -> Element<'_, Message> {
        let c = self.disk_map_ctx();
        let Some(preview) = &self.preview else {
            return features::view(c, self.modules()).map(Message::Features);
        };
        let banner = features::banner(&c, preview.screen(), self.modules()).map(Message::Features);
        let screen: Element<'_, Message> = match preview {
            Preview::Duplicates(s) => crate::duplicates::page::view(s, &[], c).map(|_| Message::Inert),
            Preview::Quarantine(s) => {
                crate::quarantine::page::view(s, self.quarantine_rules(), c).map(|_| Message::Inert)
            }
            Preview::Broken(s) => crate::broken_links::page::view(s, c).map(|_| Message::Inert),
            Preview::Installer(s) | Preview::Updates(s) => crate::installer::page::view(s, c).map(|_| Message::Inert),
            Preview::Games(s) => crate::games::page::view(s, c).map(|_| Message::Inert),
            Preview::Restore(s) => crate::restore::page::view(s, c).map(|_| Message::Inert),
            Preview::Organizer(s) => crate::organizer::page::view(s, c).map(|_| Message::Inert),
            Preview::Scheduled(s) => crate::scheduled::page::view(s, c).map(|_| Message::Inert),
            Preview::Watch(s) => crate::watch::page::view(s, c).map(|_| Message::Inert),
            Preview::Sheet(s) => crate::report::page::view(s, c).map(|_| Message::Inert),
            Preview::Similar(s) => crate::similar::page::view(s, c).map(|_| Message::Inert),
            Preview::Analyzer(s) => crate::analyzer::page::view(s, c).map(|_| Message::Inert),
            Preview::Fresh(s) => crate::fresh::page::view(s, c).map(|_| Message::Inert),
        };
        column![banner, screen].width(Length::Fill).height(Length::Fill).into()
    }

    pub(super) fn features_access(&self) -> Laid<Message> {
        let c = self.disk_map_ctx();
        let ours = |items: Vec<Item<Msg>>| items.into_iter().map(|i| i.map(&Message::Features));
        let Some(preview) = &self.preview else {
            return lay(ours(features::access(&c, self.modules())).collect(), self.screen.key());
        };
        let inert = |_| Message::Inert;
        let screen: Vec<Item<Message>> = match preview {
            Preview::Duplicates(s) => {
                let items = crate::duplicates::access::page(s, &[], &c);
                items.into_iter().map(|i| i.map(&inert)).collect()
            }
            Preview::Quarantine(s) => {
                let items = crate::quarantine::access::page(s, self.quarantine_rules(), &c);
                items.into_iter().map(|i| i.map(&|_| Message::Inert)).collect()
            }
            Preview::Broken(s) => {
                let items = crate::broken_links::access::page(s, &c);
                items.into_iter().map(|i| i.map(&|_| Message::Inert)).collect()
            }
            Preview::Installer(s) | Preview::Updates(s) => {
                let items = crate::installer::access::page(s, &c);
                items.into_iter().map(|i| i.map(&|_| Message::Inert)).collect()
            }
            Preview::Games(s) => {
                let items = crate::games::access::page(s, &c);
                items.into_iter().map(|i| i.map(&|_| Message::Inert)).collect()
            }
            Preview::Restore(s) => {
                let items = crate::restore::access::page(s, &c);
                items.into_iter().map(|i| i.map(&|_| Message::Inert)).collect()
            }
            Preview::Organizer(s) => {
                let items = crate::organizer::access::page(s, &c);
                items.into_iter().map(|i| i.map(&|_| Message::Inert)).collect()
            }
            Preview::Scheduled(s) => {
                let items = crate::scheduled::access::page(s, &c);
                items.into_iter().map(|i| i.map(&|_| Message::Inert)).collect()
            }
            Preview::Watch(s) => {
                let items = crate::watch::access::page(s, &c);
                items.into_iter().map(|i| i.map(&|_| Message::Inert)).collect()
            }
            Preview::Sheet(s) => {
                let items = crate::report::access::page(s, &c);
                items.into_iter().map(|i| i.map(&|_| Message::Inert)).collect()
            }
            Preview::Similar(s) => {
                let items = crate::similar::access::page(s, &c);
                items.into_iter().map(|i| i.map(&|_| Message::Inert)).collect()
            }
            Preview::Analyzer(s) => {
                let items = crate::analyzer::access::page(s, &c);
                items.into_iter().map(|i| i.map(&|_| Message::Inert)).collect()
            }
            Preview::Fresh(s) => {
                let items = crate::fresh::access::page(s, &c);
                items.into_iter().map(|i| i.map(&|_| Message::Inert)).collect()
            }
        };
        let mut items: Vec<Item<Message>> = ours(features::banner_access(&c, preview.screen())).collect();
        items.extend(screen);
        lay(items, preview.screen().key())
    }
}
