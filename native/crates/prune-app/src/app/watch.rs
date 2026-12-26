//! Storage watch in the app: its choices are kept in the settings, and reading,
//! measuring and clearing the history are work for a thread.
use std::sync::Arc;

use iced::Task;
use prune_core::data_dirs;
use prune_core::storage_watch::{self, History, SETTING};

use super::{App, Message};
use crate::access::{Laid, lay};
use crate::disk_map::effects::answered;
use crate::modal::PANICKED;
use crate::watch::{Effect, Msg, access};

impl App {
    pub fn watch(&self) -> &crate::watch::Watch {
        &self.watch
    }

    pub(super) fn watch_access(&self) -> Laid<Message> {
        let items = access::page(&self.watch, &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::StorageWatch)).collect(), self.screen.key())
    }

    pub(super) fn watch_opened(&mut self) -> Task<Message> {
        self.watch.follow(self.settings.rest.get(SETTING));
        self.watch_effect(Effect::Load)
    }

    pub(super) fn watch_update(&mut self, msg: Msg) -> Task<Message> {
        let effects = self.watch.update(msg);
        let tasks: Vec<_> = effects.into_iter().map(|e| self.watch_effect(e)).collect();
        Task::batch(tasks)
    }

    fn watch_effect(&mut self, effect: Effect) -> Task<Message> {
        let file = data_dirs::storage_watch_file;
        let task = match effect {
            Effect::Save(value) => {
                self.settings.set_rest(SETTING, value);
                return self.save_settings();
            }
            Effect::Browse => {
                answered(prune_core::dialogs::pick_folder, || Ok(None)).map(|r| Msg::Picked(r.ok().flatten()))
            }
            Effect::Load => answered(move || Arc::new(History::load(&file())), Arc::default).map(Msg::Loaded),
            Effect::Check(folders) => {
                let work = move || {
                    let mut history = History::load(&file());
                    history.add(storage_watch::take(&folders, storage_watch::today()));
                    history.save(&file()).map_err(|e| e.to_string())?;
                    Ok(Arc::new(history))
                };
                answered(work, || Err(PANICKED.into())).map(Msg::Checked)
            }
            Effect::Clear => {
                let work = move || {
                    let _ = std::fs::remove_file(file());
                    Arc::default()
                };
                answered(work, Arc::default).map(Msg::Loaded)
            }
        };
        task.map(Message::StorageWatch)
    }
}
