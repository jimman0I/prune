//! Fresh PC setup in the app: looking, the restore point and every change are
//! work for a thread; the notes for undoing are kept in the settings.
use iced::Task;
use prune_core::bug_report::windows_build;
use prune_core::fresh_setup::{self, Journal, TWEAKS};
use prune_core::programs::store;
use prune_core::relaunch::{RestartOutcome, restart_elevated};
use prune_core::uninstall::restore_point;
use prune_core::uninstall::sources::remove_store_app;

use super::{App, Message};
use crate::access::{Laid, lay};
use crate::disk_map::effects::answered;
use crate::fresh::{Effect, JOURNAL, Msg, access};
use crate::modal::PANICKED;

impl App {
    pub(super) fn fresh_access(&self) -> Laid<Message> {
        let items = access::page(&self.fresh, &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::FreshSetup)).collect(), self.screen.key())
    }

    /// Reads back what there is to undo, then looks at the PC.
    pub(super) fn fresh_opened(&mut self) -> Task<Message> {
        let kept = self.settings.rest.get(JOURNAL).cloned();
        if let Some(journal) = kept.and_then(|v| serde_json::from_value(v).ok()) {
            self.fresh.journal = journal;
        }
        self.fresh.older = windows_build().is_some_and(|build| build < 22000);
        self.fresh_effect(Effect::Look)
    }

    pub(super) fn fresh_update(&mut self, msg: Msg) -> Task<Message> {
        let effects = self.fresh.update(msg);
        let tasks: Vec<_> = effects.into_iter().map(|e| self.fresh_effect(e)).collect();
        Task::batch(tasks)
    }

    fn fresh_effect(&mut self, effect: Effect) -> Task<Message> {
        let task = match effect {
            Effect::Look => answered(look, || Msg::Looked { done: Vec::new(), extras: Vec::new() }),
            Effect::Point => {
                let work = || restore_point::guard("Prune: Fresh PC setup");
                let failed = || restore_point::Guard { reason: PANICKED.into(), ..Default::default() };
                answered(work, failed).map(Msg::Point)
            }
            Effect::Apply { tweaks, apps, journal } => {
                let names: Vec<(String, String)> = (self.fresh.extras.iter().flatten())
                    .filter(|e| apps.contains(&e.full_name))
                    .map(|e| (e.full_name.clone(), e.name.clone()))
                    .collect();
                let before = journal.clone();
                let work = move || apply(&tweaks, &names, journal);
                answered(work, move || Msg::Done { journal: before, failed: vec![PANICKED.into()] })
            }
            Effect::Undo { id, mut journal } => {
                let before = journal.clone();
                let work = move || {
                    let failed = fresh_setup::undo(&id, &mut journal).err().into_iter().collect();
                    Msg::Done { journal, failed }
                };
                answered(work, move || Msg::Done { journal: before, failed: vec![PANICKED.into()] })
            }
            Effect::Save => {
                if let Ok(value) = serde_json::to_value(&self.fresh.journal) {
                    self.settings.set_rest(JOURNAL, value);
                }
                return self.save_settings();
            }
            Effect::RestartAdmin => {
                let answer = |o| Message::FreshSetup(Msg::Restarted(o));
                return crate::modal::worker_or(
                    move |send| send(answer(restart_elevated(std::process::id()))),
                    Some(answer(RestartOutcome::Failed(PANICKED.into()))),
                );
            }
            Effect::Quit => {
                // The elevated copy is starting and waits for this process to end.
                crate::update_button::install_on_quit(None);
                self.save_window_state();
                return iced::exit();
            }
        };
        task.map(Message::FreshSetup)
    }
}

fn look() -> Msg {
    let done = TWEAKS.iter().filter(|t| fresh_setup::is_done(t.id)).map(|t| t.id.to_owned()).collect();
    let packages = store::read_packages();
    let apps: Vec<_> = packages.iter().filter_map(|raw| Some((raw, store::normalize_store_app(raw)?.name))).collect();
    let extras = fresh_setup::extras(
        apps.iter().map(|(raw, name)| (raw.name.as_str(), raw.package_full_name.as_str(), name.as_str())),
    );
    Msg::Looked { done, extras }
}

/// Each on its own: one that fails does not stop the rest.
fn apply(tweaks: &[String], apps: &[(String, String)], mut journal: Journal) -> Msg {
    let mut failed = Vec::new();
    for id in tweaks {
        if let Err(why) = fresh_setup::apply(id, &mut journal) {
            failed.push(why);
        }
    }
    for (full_name, name) in apps {
        let removed = remove_store_app(full_name);
        if !removed.ok {
            failed.push(format!("{name}: {}", removed.error.unwrap_or_default()));
        }
    }
    Msg::Done { journal, failed }
}
