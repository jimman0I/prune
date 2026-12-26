//! The Organizer in the app: looking at the folder, moving and putting back are
//! work for a thread; what was corrected is kept in the settings.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use iced::Task;
use prune_core::data_dirs;
use prune_core::organizer::{self, Folder, Places};
use serde_json::{Map, Value};

use super::{App, Message};
use crate::access::{Laid, lay};
use crate::disk_map::effects::answered;
use crate::modal::PANICKED;
use crate::organizer::{Effect, Msg, Problem, Seen, access};

/// Where the corrections are kept in the settings.
const LEARNED: &str = "organizerLearned";

impl App {
    pub fn organizer(&self) -> &crate::organizer::Organizer {
        &self.organizer
    }

    pub(super) fn organizer_access(&self) -> Laid<Message> {
        let items = access::page(&self.organizer, &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::Organizer)).collect(), self.screen.key())
    }

    fn learned(&self) -> Map<String, Value> {
        self.settings.rest.get(LEARNED).and_then(Value::as_object).cloned().unwrap_or_default()
    }

    pub(super) fn organizer_opened(&mut self) -> Task<Message> {
        let learned: BTreeMap<String, String> =
            self.learned().into_iter().filter_map(|(k, v)| Some((k, v.as_str()?.to_owned()))).collect();
        let names = |folder: Folder| {
            let key = match folder {
                Folder::Pictures => "organizer.folder.pictures",
                Folder::Screenshots => "organizer.folder.screenshots",
                Folder::Videos => "organizer.folder.videos",
                Folder::Music => "organizer.folder.music",
                Folder::Documents => "organizer.folder.documents",
                Folder::Invoices => "organizer.folder.invoices",
                Folder::Archives => "organizer.folder.archives",
                Folder::Installers => "organizer.folder.installers",
            };
            self.catalog.t(key, &[])
        };
        self.organizer.names_from(&names, learned);
        if self.downloads.is_empty() && self.organizer.root.is_none() {
            return Task::none();
        }
        let effects = self.organizer.show(PathBuf::from(&self.downloads));
        self.organizer_effects(effects)
    }

    pub(super) fn organizer_update(&mut self, msg: Msg) -> Task<Message> {
        let effects = self.organizer.update(msg);
        self.organizer_effects(effects)
    }

    fn organizer_effects(&mut self, effects: Vec<Effect>) -> Task<Message> {
        let tasks: Vec<_> = effects.into_iter().map(|e| self.organizer_effect(e)).collect();
        Task::batch(tasks)
    }

    fn organizer_effect(&mut self, effect: Effect) -> Task<Message> {
        let task = match effect {
            Effect::Browse => {
                answered(prune_core::dialogs::pick_folder, || Ok(None)).map(|r| Msg::Picked(r.ok().flatten()))
            }
            Effect::Scan(root) => answered(move || look(&root), || Err(panicked())).map(Msg::Seen),
            Effect::Move(root, moves) => {
                let work = move || {
                    let done = organizer::apply(&root, &moves, &data_dirs::organizer_journal_file());
                    Ok((done.map_err(Problem::Failed)?, look(&root)?))
                };
                answered(work, || Err(panicked())).map(Msg::Done)
            }
            Effect::Undo(root) => {
                let work = move || {
                    let done = organizer::undo_last(&data_dirs::organizer_journal_file());
                    Ok((done.map_err(Problem::Failed)?, look(&root)?))
                };
                answered(work, || Err(panicked())).map(Msg::Undone)
            }
            Effect::Learn(key, folder) => return self.learn(|all| all.insert(key, Value::String(folder))),
            Effect::Forget(key) => return self.learn(|all| all.remove(&key)),
        };
        task.map(Message::Organizer)
    }

    fn learn(&mut self, change: impl FnOnce(&mut Map<String, Value>) -> Option<Value>) -> Task<Message> {
        let mut all = self.learned();
        change(&mut all);
        self.settings.set_rest(LEARNED, Value::Object(all));
        self.save_settings()
    }
}

fn panicked() -> Problem {
    Problem::Failed(PANICKED.into())
}

fn look(root: &Path) -> Result<Arc<Seen>, Problem> {
    let files = organizer::scan(root, &Places::system()).map_err(Problem::Refused)?;
    let can_undo = organizer::can_undo(&data_dirs::organizer_journal_file());
    Ok(Arc::new(Seen { files, can_undo }))
}
