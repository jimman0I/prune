//! The Games screen in the app: what it reads, and the program list's uninstall
//! for a game it has an entry for.
use std::path::PathBuf;
use std::sync::Arc;

use iced::Task;
use prune_core::programs::launchers::steam_root_from;
use prune_core::programs::model::Program;
use prune_core::riot_hours::{self, Riot};
use prune_core::similar_photos::thumbnail;

use super::{App, Message};
use crate::access::{Laid, lay};
use crate::disk_map::effects::answered;
use crate::games::{Effect, Msg, access};
use crate::modal::PANICKED;

impl App {
    pub fn games(&self) -> &crate::games::Games {
        &self.games
    }

    pub(super) fn games_access(&self) -> Laid<Message> {
        let items = access::page(&self.games, &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::Games)).collect(), self.screen.key())
    }

    /// Steam is found through the program list, so that is asked for first.
    pub(super) fn games_opened(&mut self) -> Task<Message> {
        let programs = self.applications.preload().map(Message::Applications);
        let effects = self.games.opened();
        Task::batch([programs, self.games_effects(effects)])
    }

    pub(super) fn games_update(&mut self, msg: Msg) -> Task<Message> {
        let effects = self.games.update(msg);
        self.games.shelve(self.applications.programs());
        self.games_effects(effects)
    }

    /// The program list has news: the shelf is matched to it again, a read that
    /// was waiting for it starts, and a finished load is read after.
    pub(super) fn games_programs_changed(&mut self, finished: bool) -> Task<Message> {
        if finished {
            return self.games_update(Msg::Refresh);
        }
        self.games.shelve(self.applications.programs());
        match self.games_waiting.take() {
            Some(number) => self.games_effects(vec![Effect::Read(number)]),
            None => Task::none(),
        }
    }

    fn games_effects(&mut self, effects: Vec<Effect>) -> Task<Message> {
        Task::batch(effects.into_iter().map(|e| self.games_effect(e)).collect::<Vec<_>>())
    }

    fn games_effect(&mut self, effect: Effect) -> Task<Message> {
        match effect {
            Effect::Read(number) => {
                if !self.applications.list_arrived() {
                    self.games_waiting = Some(number);
                    return Task::none();
                }
                let programs = self.applications.programs();
                let root = steam_root_from(programs);
                Task::batch([read(number, root), count_hours(programs)]).map(Message::Games)
            }
            Effect::Posters(ids) => match steam_root_from(self.applications.programs()) {
                Some(root) => posters(root, ids).map(Message::Games),
                None => Task::none(),
            },
            Effect::SaveHours(game, minutes) => save_hours(game, minutes).map(Message::Games),
            Effect::Uninstall(program) => self.open_removal(&program),
        }
    }
}

/// Reads the launchers on a thread of its own.
fn read(number: u64, steam: Option<String>) -> Task<Msg> {
    let work = move || Ok(Arc::new(prune_core::games::installed(steam.as_deref())));
    answered(work, || Err(PANICKED.into())).map(move |r| Msg::Loaded(number, r))
}

/// Counts the League games whose logs are still there, on a thread of its own.
fn count_hours(programs: &[Program]) -> Task<Msg> {
    let logs: Vec<PathBuf> = programs
        .iter()
        .filter(|p| p.uninstall_string.as_deref().and_then(riot_hours::of_command) == Some(Riot::League))
        .filter_map(|p| Some(PathBuf::from(p.install_location.as_deref()?).join("Logs")))
        .collect();
    let work = move || Arc::new(riot_hours::count(&logs, true));
    answered(work, Arc::default).map(Msg::Hours)
}

fn save_hours(game: Riot, minutes: u64) -> Task<Msg> {
    let work = move || riot_hours::enter(game, minutes).map(Arc::new).map_err(|e| e.to_string());
    answered(work, || Err(PANICKED.into())).map(|saved| match saved {
        Ok(hours) => Msg::Hours(hours),
        Err(why) => Msg::NotSaved(why),
    })
}

/// Tall enough for a poster on a scaled screen, small enough to hold many.
const POSTER_EDGE: u32 = 330;

/// Reads Steam's art, scaled down, on a thread of its own.
fn posters(steam: String, ids: Vec<String>) -> Task<Msg> {
    let work = move || {
        let art = ids.into_iter().filter_map(|id| {
            let path = prune_core::games::poster(&steam, &id)?;
            Some((id, thumbnail(&path.to_string_lossy(), POSTER_EDGE)?))
        });
        art.collect::<Vec<_>>()
    };
    answered(work, Vec::new).map(|found| Msg::Posters(Arc::new(found)))
}
