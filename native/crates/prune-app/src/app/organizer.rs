//! The Organizer in the app: looking at the folder, moving and putting back are
//! work for a thread; what was corrected is kept in the settings.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use iced::Task;
use prune_core::clean::cancel::Cancel;
use prune_core::clean::local_drives::drive_space;
use prune_core::data_dirs;
use prune_core::local_model::{self, Model, Unfit};
use prune_core::organizer::{self, Folder, Found, Places};
use prune_core::update_install::over_https;
use prune_model::Chooser;
use serde_json::{Map, Value};

use super::{App, Message};
use crate::access::{Laid, lay};
use crate::disk_map::effects::answered;
use crate::modal::{PANICKED, worker_or};
use crate::organizer::model::{self, Pc};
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
        let mut effects = self.organizer.show(PathBuf::from(&self.downloads));
        effects.push(Effect::CheckPc);
        self.organizer_effects(effects)
    }

    pub(super) fn organizer_update(&mut self, msg: Msg) -> Task<Message> {
        let looked = matches!(msg, Msg::Seen(Ok(_)));
        let mut effects = self.organizer.update(msg);
        // Another folder has other folders in it.
        if looked {
            effects.push(Effect::CheckPc);
        }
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
            Effect::CheckPc => {
                let root = self.organizer.root.clone();
                let nothing = || Pc { installed: None, fits: Err(Unfit::Memory), folders: Vec::new() };
                answered(move || check(root.as_deref()), nothing).map(|pc| Msg::Model(model::Msg::Looked(pc)))
            }
            Effect::Download(wanted, run) => return download(wanted, run, self.organizer.assist.cancel.clone()),
            Effect::RemoveModel => {
                let root = self.organizer.root.clone();
                let work = move || {
                    local_model::remove(&local_model::folder());
                    check(root.as_deref())
                };
                let nothing = || Pc { installed: None, fits: Err(Unfit::Memory), folders: Vec::new() };
                answered(work, nothing).map(|pc| Msg::Model(model::Msg::Looked(pc)))
            }
            Effect::Think { model, files, folders, run } => {
                let within = self.organizer.root.as_ref().and_then(|r| r.file_name());
                let within = within.map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let job = Job { model, within, files, folders, run };
                return think(job, self.organizer.assist.cancel.clone());
            }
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

fn check(root: Option<&Path>) -> Pc {
    let memory = prune_core::system::memory().map_or(0, |(_, total)| total);
    let models = local_model::folder();
    // The folder may not exist yet: its drive is what counts.
    let there = models.ancestors().find(|a| a.is_dir());
    let free = there.and_then(|a| drive_space(a).ok()).map_or(0, |(free, _)| free);
    let folders = root.and_then(|r| organizer::folders(r, &Places::system()).ok()).unwrap_or_default();
    Pc { installed: local_model::installed(&models), fits: local_model::fitting(memory, free), folders }
}

fn said(msg: model::Msg) -> Message {
    Message::Organizer(Msg::Model(msg))
}

fn download(wanted: &'static Model, run: u64, cancel: Cancel) -> Task<Message> {
    let failed = said(model::Msg::Got(run, Err(PANICKED.into())));
    let work = move |send: &(dyn Fn(Message) + Sync)| {
        let percent = |p| send(said(model::Msg::Percent(run, p)));
        let done = local_model::download(wanted, &local_model::folder(), &over_https, &cancel, &percent);
        send(said(model::Msg::Got(run, done)));
    };
    worker_or(work, Some(failed))
}

struct Job {
    model: &'static Model,
    within: String,
    files: Vec<Found>,
    folders: Vec<String>,
    run: u64,
}

/// One question a file; each answer is sent as it comes.
fn think(job: Job, cancel: Cancel) -> Task<Message> {
    let run = job.run;
    let failed = said(model::Msg::Thought(run, Err(PANICKED.into())));
    let work = move |send: &(dyn Fn(Message) + Sync)| {
        let ask = || -> Result<(), String> {
            let mut chooser = Chooser::load(&local_model::folder().join(job.model.file))?;
            for file in &job.files {
                if cancel.is_cancelled() {
                    break;
                }
                let (text, options) = local_model::question(&job.within, &file.name, file.modified, &job.folders);
                let picked = chooser.choose(&text, options)?;
                let folder = job.folders.get(picked).cloned();
                send(said(model::Msg::Suggested(run, file.name.clone(), folder)));
            }
            Ok(())
        };
        send(said(model::Msg::Thought(run, ask())));
    };
    worker_or(work, Some(failed))
}

fn panicked() -> Problem {
    Problem::Failed(PANICKED.into())
}

fn look(root: &Path) -> Result<Arc<Seen>, Problem> {
    let files = organizer::scan(root, &Places::system()).map_err(Problem::Refused)?;
    let can_undo = organizer::can_undo(&data_dirs::organizer_journal_file());
    Ok(Arc::new(Seen { files, can_undo }))
}
