//! Game analyzer in the app: recording is work for a thread, the tweaks are a
//! few registry values, and the runs are kept in the settings.
use std::sync::Arc;
use std::time::Duration;

use iced::Task;
use prune_core::game_analyzer::{record, tweaks};
use prune_core::relaunch::{RestartOutcome, restart_elevated};

use super::{App, Message, after};
use crate::access::{Laid, lay};
use crate::analyzer::{Effect, JOURNAL, LENGTH, Msg, RUNS, WAIT, access};
use crate::disk_map::effects::answered;
use crate::modal::PANICKED;

impl App {
    pub fn analyzer(&self) -> &crate::analyzer::Analyzer {
        &self.analyzer
    }

    pub(super) fn analyzer_access(&self) -> Laid<Message> {
        let items = access::page(&self.analyzer, &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::GameAnalyzer)).collect(), self.screen.key())
    }

    /// Reads back the recordings and what there is to undo.
    pub(super) fn analyzer_opened(&mut self) -> Task<Message> {
        let kept = |key: &str| self.settings.rest.get(key).cloned();
        if let Some(runs) = kept(RUNS).and_then(|v| serde_json::from_value(v).ok()) {
            self.analyzer.runs = runs;
        }
        if let Some(journal) = kept(JOURNAL).and_then(|v| serde_json::from_value(v).ok()) {
            self.analyzer.journal = journal;
        }
        Task::none()
    }

    pub(super) fn analyzer_update(&mut self, msg: Msg) -> Task<Message> {
        let effects = self.analyzer.update(msg);
        let tasks: Vec<_> = effects.into_iter().map(|e| self.analyzer_effect(e)).collect();
        Task::batch(tasks)
    }

    fn analyzer_effect(&mut self, effect: Effect) -> Task<Message> {
        let task = match effect {
            Effect::Record { run, cancel } => {
                let (wait, length) = (Duration::from_secs(WAIT.into()), Duration::from_secs(LENGTH.into()));
                let work = move || record::capture(wait, length, &cancel).map(Arc::new);
                answered(work, || Err(PANICKED.into())).map(move |done| Msg::Recorded(run, done))
            }
            Effect::Later(run) => return after(Duration::from_secs(1), Message::GameAnalyzer(Msg::Tick(run))),
            Effect::Look { exe } => {
                let exe = exe.unwrap_or_default();
                let on = tweaks::ALL.into_iter().filter(|t| tweaks::is_on("", *t, &exe)).collect();
                return self.analyzer_update(Msg::Looked { on, cards: record::graphics_cards() });
            }
            Effect::Apply { tweak, exe, mut journal } => {
                let done = tweaks::apply("", tweak, &exe, &mut journal);
                // What was noted is kept even when a write failed part way.
                self.analyzer.journal = journal.clone();
                self.keep_analyzer();
                let saved = self.save_settings();
                let changed = self.analyzer_update(Msg::Changed(done.map(|()| journal)));
                return Task::batch([saved, changed]);
            }
            Effect::Undo { tweak, exe, mut journal } => {
                let done = tweaks::undo("", tweak, &exe, &mut journal);
                return self.analyzer_update(Msg::Changed(done.map(|()| journal)));
            }
            Effect::Save => {
                self.keep_analyzer();
                return self.save_settings();
            }
            Effect::RestartAdmin => {
                let answer = |o| Message::GameAnalyzer(Msg::Restarted(o));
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
        task.map(Message::GameAnalyzer)
    }

    fn keep_analyzer(&mut self) {
        let values = [
            (RUNS, serde_json::to_value(&self.analyzer.runs)),
            (JOURNAL, serde_json::to_value(&self.analyzer.journal)),
        ];
        for (key, value) in values {
            if let Ok(value) = value {
                self.settings.set_rest(key, value);
            }
        }
    }
}
