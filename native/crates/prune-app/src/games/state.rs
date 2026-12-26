//! What the screen knows and what each message does to it.
use std::collections::HashMap;
use std::sync::Arc;

use iced::widget::image::Handle;
use prune_core::games::{self, Game, Launcher, Order};
use prune_core::programs::model::Program;
use prune_core::similar_photos::Picture;

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    /// What the launchers have, before it is matched to the program list.
    Loaded(u64, Result<Arc<Vec<Game>>, String>),
    /// Poster art, by the game's id.
    Posters(Arc<Vec<(String, Picture)>>),
    Refresh,
    Sort(Order),
    /// One game's own page.
    Open(Launcher, String),
    Back,
    /// The program entry of a game.
    Uninstall(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    Read(u64),
    /// The art of these Steam games.
    Posters(Vec<String>),
    /// The program list's own review.
    Uninstall(String),
}

#[derive(Debug, Default)]
pub struct Games {
    /// The launchers' records; `None` until they were first read.
    pub found: Option<Vec<Game>>,
    /// `found` matched to the program list, in the order asked for.
    pub shelf: Vec<Game>,
    pub error: Option<String>,
    pub order: Order,
    /// The game whose own page is up.
    open: Option<(Launcher, String)>,
    /// What was read of Steam's art, kept while Prune is open.
    pub posters: HashMap<String, Handle>,
    reading: u64,
}

impl Games {
    /// The screen with made-up games, for a look at it before it is added.
    pub fn preview() -> Self {
        let mut shelf = sample();
        games::sort(&mut shelf, Order::Size);
        Games { found: Some(sample()), shelf, ..Games::default() }
    }

    /// Every opening reads again: games come and go while Prune is open.
    pub fn opened(&mut self) -> Vec<Effect> {
        self.close();
        self.read()
    }

    fn read(&mut self) -> Vec<Effect> {
        self.reading += 1;
        vec![Effect::Read(self.reading)]
    }

    /// Puts one game's page away.
    pub fn close(&mut self) {
        self.open = None;
    }

    /// The game whose page is up, while it is still on the shelf.
    pub fn open_game(&self) -> Option<&Game> {
        let (launcher, id) = self.open.as_ref()?;
        self.shelf.iter().find(|g| g.launcher == *launcher && &g.id == id)
    }

    /// Matches what the launchers have to `programs`.
    pub fn shelve(&mut self, programs: &[Program]) {
        if let Some(found) = &self.found {
            self.shelf = games::shelve(found, programs);
            games::sort(&mut self.shelf, self.order);
        }
    }

    /// The Steam games whose art is not in hand yet.
    fn posters_wanted(&self) -> Vec<Effect> {
        let ids: Vec<String> = self
            .found
            .iter()
            .flatten()
            .filter(|g| g.launcher == Launcher::Steam && !self.posters.contains_key(&g.id))
            .map(|g| g.id.clone())
            .collect();
        if ids.is_empty() { Vec::new() } else { vec![Effect::Posters(ids)] }
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Loaded(number, result) => {
                if number == self.reading {
                    match result {
                        Ok(found) => (self.found, self.error) = (Some(found.to_vec()), None),
                        Err(why) => self.error = Some(why),
                    }
                    return self.posters_wanted();
                }
                Vec::new()
            }
            Msg::Posters(pictures) => {
                for (id, p) in pictures.iter() {
                    self.posters.insert(id.clone(), Handle::from_rgba(p.width, p.height, p.rgba.clone()));
                }
                Vec::new()
            }
            Msg::Refresh => self.read(),
            Msg::Sort(order) => {
                self.order = order;
                games::sort(&mut self.shelf, order);
                Vec::new()
            }
            Msg::Open(launcher, id) => {
                self.open = Some((launcher, id));
                Vec::new()
            }
            Msg::Back => {
                self.open = None;
                Vec::new()
            }
            Msg::Uninstall(program) => vec![Effect::Uninstall(program)],
        }
    }
}

/// Made-up games for the preview.
fn sample() -> Vec<Game> {
    const GIB: u64 = 1 << 30;
    [
        ("Sample Quest", Launcher::Steam, 62 * GIB, Some(7_260), Some(1_735_000_000)),
        ("Sample Racer", Launcher::Epic, 38 * GIB, None, None),
        ("Sample Tale", Launcher::Steam, 4 * GIB, Some(19_800), Some(1_690_000_000)),
    ]
    .map(|(name, launcher, size, minutes, last_played)| Game {
        launcher,
        id: name.into(),
        name: name.into(),
        folder: None,
        size: Some(size),
        minutes,
        recent: None,
        last_played,
        program: Some(name.into()),
    })
    .to_vec()
}
