//! The Organizer in the app: looking at the folder, moving and putting back are
//! work for a thread; what was corrected is kept in the settings.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use iced::Task;
use prune_core::clean::cancel::Cancel;
use prune_core::clean::local_drives::drive_space;
use prune_core::cloud;
use prune_core::data_dirs;
use prune_core::disk::duplicates::{self, Copy as Candidate, Phase};
use prune_core::disk::exclude::Exclusions;
use prune_core::local_model::{self, Model, Unfit};
use prune_core::organizer::{self, Folder, Found, Places};
use prune_core::organizer_check;
use prune_core::programs::running::list_processes;
use prune_core::update_install::over_https;
use prune_model::Chooser;
use serde_json::{Map, Value};

use super::{App, Message};
use crate::access::{Laid, lay};
use crate::disk_map::effects::answered;
use crate::modal::{PANICKED, worker_or};
use crate::organizer::check::{self, Job as Ask, Seen as Six};
use crate::organizer::model::{self, Pc};
use crate::organizer::{Effect, Msg, Problem, Seen, access};
use crate::screen::Screen;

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
        self.organizer.duplicates_screen = Screen::Duplicates.is_on(self.modules());
        self.organizer.cloud_open = !cloud::open_services().is_empty();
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
            Effect::CheckFolders(run) => {
                let cancel = self.organizer.check.cancel.clone();
                let exclusions = Exclusions::from_settings(&self.settings);
                let work = move || check::Msg::Looked(run, Ok(Arc::new(look_at_six(&exclusions, &cancel))));
                let failed = move || check::Msg::Looked(run, Err(PANICKED.into()));
                answered(work, failed).map(Msg::Check)
            }
            Effect::PickCloud => answered(prune_core::dialogs::pick_folder, || Ok(None))
                .map(|r| Msg::Check(check::Msg::CloudPicked(r.ok().flatten()))),
            Effect::LookCloud(run, root) => {
                let cancel = self.organizer.check.cancel.clone();
                let exclusions = Exclusions::from_settings(&self.settings);
                let work = move || {
                    let seen = look_in_cloud(&root, &exclusions, &cancel);
                    check::Msg::Looked(run, Ok(Arc::new(seen)))
                };
                let failed = move || check::Msg::Looked(run, Err(PANICKED.into()));
                answered(work, failed).map(Msg::Check)
            }
            Effect::Compare(files, run) => return compare(files, run, self.organizer.check.cancel.clone()),
            Effect::MoveAll(folders) => {
                let work = move || organizer::apply_many(&folders, &data_dirs::organizer_journal_file());
                answered(work, || Err(PANICKED.into())).map(|r| Msg::Check(check::Msg::Done(r)))
            }
            Effect::UndoAll => {
                let work = || organizer::undo_last(&data_dirs::organizer_journal_file());
                answered(work, || Err(PANICKED.into())).map(|r| Msg::Check(check::Msg::Undone(r)))
            }
            Effect::ShowDuplicates => return self.go(Screen::Duplicates),
            Effect::OpenFolder(path) => {
                crate::applications::open_folder(&path.to_string_lossy());
                return Task::none();
            }
            Effect::ThinkAll { model, jobs, run } => {
                return think_all(model, jobs, run, self.organizer.assist.cancel.clone());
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

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn look_at_six(exclusions: &Exclusions, cancel: &Cancel) -> Six {
    let places = Places::system();
    let folders = organizer_check::user_folders();
    let report = organizer_check::look(&folders, &places, exclusions, now_secs(), organizer_check::MAX_FILES, cancel);
    let inside = |one: &organizer_check::Looked| organizer::folders(&one.root, &places).unwrap_or_default();
    let subfolders = report.folders.iter().map(inside).collect();
    let can_undo = organizer::can_undo(&data_dirs::organizer_journal_file());
    Six { report, subfolders, can_undo, cloud: None }
}

fn look_in_cloud(root: &Path, exclusions: &Exclusions, cancel: &Cancel) -> Six {
    let places = Places::system();
    let (known, open) = (cloud::places(), cloud::open_services());
    let max = organizer_check::MAX_FILES;
    let (report, service) =
        organizer_check::look_picked(root, &places, &known, &open, exclusions, now_secs(), max, cancel);
    let subfolders = vec![organizer::folders_picked(root, &places).unwrap_or_default()];
    let can_undo = organizer::can_undo(&data_dirs::organizer_journal_file());
    let processes = list_processes();
    let running = service.is_none_or(|s| cloud::is_running(s, processes.iter().map(|p| p.name.as_str())));
    Six { report, subfolders, can_undo, cloud: Some(check::CloudNote { running }) }
}

fn checked(msg: check::Msg) -> Message {
    Message::Organizer(Msg::Check(msg))
}

fn compare(files: Vec<Candidate>, run: u64, cancel: Cancel) -> Task<Message> {
    let failed = checked(check::Msg::Compared(run, Arc::default()));
    let work = move |send: &(dyn Fn(Message) + Sync)| {
        let mut progress = |phase| {
            if let Phase::Reading { done, of } = phase {
                send(checked(check::Msg::Comparing(run, done, of)));
            }
        };
        let groups = duplicates::among(files, &cancel, &mut progress);
        send(checked(check::Msg::Compared(run, Arc::new(groups))));
    };
    worker_or(work, Some(failed))
}

/// The same as `think`, a folder at a time.
fn think_all(model: &'static Model, jobs: Vec<Ask>, run: u64, cancel: Cancel) -> Task<Message> {
    let failed = said(model::Msg::Thought(run, Err(PANICKED.into())));
    let work = move |send: &(dyn Fn(Message) + Sync)| {
        let ask = || -> Result<(), String> {
            let mut chooser = Chooser::load(&local_model::folder().join(model.file))?;
            for job in &jobs {
                for file in &job.files {
                    if cancel.is_cancelled() {
                        return Ok(());
                    }
                    let (text, options) = local_model::question(&job.within, &file.name, file.modified, &job.folders);
                    let picked = chooser.choose(&text, options)?;
                    let folder = job.folders.get(picked).cloned();
                    send(checked(check::Msg::Suggested(run, job.folder, file.name.clone(), folder)));
                }
            }
            Ok(())
        };
        send(said(model::Msg::Thought(run, ask())));
    };
    worker_or(work, Some(failed))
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
