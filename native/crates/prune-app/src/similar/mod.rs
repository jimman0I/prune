//! The Similar photos module: pairs of pictures that look alike, side by side.
//! Nothing is ticked for the person, both of a pair can never be ticked, and
//! what they tick goes to Quarantine after they have said yes.
pub mod access;
pub mod page;
mod words;

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use iced::widget::image::Handle;
use prune_core::clean::cancel::Cancel;
use prune_core::similar_photos::{Found, Pair, Photo, Picture};

use crate::duplicates::state::Moved;

/// Pairs on one page: what is decoded for previews at once.
pub const PER_PAGE: usize = 20;
/// The long side of a preview.
pub const PREVIEW: u32 = 240;

/// How many pictures have been read, of how many.
#[derive(Debug, Default)]
pub struct Reading {
    pub done: AtomicU64,
    pub total: AtomicU64,
}

#[derive(Debug, Clone)]
pub enum Msg {
    Browse,
    Picked(Option<String>),
    Find,
    Cancel,
    Tick(u64),
    Found(u64, Result<Arc<Found>, String>),
    Thumbs(u64, Arc<Vec<(usize, Picture)>>),
    Page(usize),
    Choose(usize),
    Show(usize),
    AskMove,
    Keep,
    Move,
    Moved(Arc<Moved>),
}

#[derive(Debug, Clone)]
pub enum Effect {
    Browse,
    Search {
        run: u64,
        folder: String,
        cancel: Cancel,
        reading: Arc<Reading>,
    },
    /// Draw again shortly, so the count moves.
    Later(u64),
    Thumbs {
        run: u64,
        photos: Vec<(usize, String)>,
    },
    Reveal(String),
    Move(Vec<String>),
    SayMoved(usize, Vec<String>),
    SayFailed(usize),
    ToTop,
}

#[derive(Debug, Default)]
pub struct Similar {
    pub folder: Option<String>,
    pub busy: bool,
    pub found: Option<Arc<Found>>,
    pub failed: Option<String>,
    pub ticked: BTreeSet<usize>,
    pub asking: bool,
    pub page: usize,
    previews: HashMap<usize, Handle>,
    reading: Arc<Reading>,
    run: u64,
    cancel: Cancel,
}

impl Similar {
    /// What a look at it from More features shows.
    pub fn preview() -> Similar {
        let photo = |name: &str, width: u32, height: u32, bytes: u64| {
            let path = format!("C:\\Users\\sample\\Pictures\\{name}");
            Photo { path, bytes, width, height }
        };
        let found = Found {
            photos: vec![photo("beach.jpg", 4032, 3024, 4 << 20), photo("beach (small).jpg", 1600, 1200, 300 << 10)],
            pairs: vec![Pair { a: 0, b: 1, score: 98 }],
            looked: 214,
            ..Found::default()
        };
        // A drawn stand-in for each: sea under sky, never a real picture.
        let picture = || {
            let (w, h) = (160u32, 120u32);
            let rgba = (0..w * h)
                .flat_map(|i| if i / w < h / 2 { [150, 190, 230, 255] } else { [40, 110, 140, 255] })
                .collect::<Vec<u8>>();
            Handle::from_rgba(w, h, rgba)
        };
        Similar {
            folder: Some("C:\\Users\\sample\\Pictures".into()),
            found: Some(Arc::new(found)),
            previews: [(0, picture()), (1, picture())].into(),
            ..Similar::default()
        }
    }

    pub fn run(&self) -> u64 {
        self.run
    }

    /// How many have been read, of how many.
    pub fn read(&self) -> (u64, u64) {
        (self.reading.done.load(Ordering::Relaxed), self.reading.total.load(Ordering::Relaxed))
    }

    pub fn preview_of(&self, photo: usize) -> Option<&Handle> {
        self.previews.get(&photo)
    }

    pub fn pages(&self) -> usize {
        self.found.as_ref().map_or(0, |f| f.pairs.len().div_ceil(PER_PAGE))
    }

    /// The pairs on the page being shown.
    pub fn shown(&self) -> &[Pair] {
        let all = self.found.as_ref().map_or(&[][..], |f| &f.pairs);
        let from = (self.page * PER_PAGE).min(all.len());
        &all[from..(from + PER_PAGE).min(all.len())]
    }

    /// Asks for the previews of this page that are not held, and lets go of the
    /// rest.
    fn previews_wanted(&mut self) -> Vec<Effect> {
        let on: BTreeSet<usize> = self.shown().iter().flat_map(|p| [p.a, p.b]).collect();
        self.previews.retain(|photo, _| on.contains(photo));
        let Some(found) = &self.found else { return Vec::new() };
        let photos: Vec<(usize, String)> = on
            .into_iter()
            .filter(|i| !self.previews.contains_key(i))
            .map(|i| (i, found.photos[i].path.clone()))
            .collect();
        if photos.is_empty() { Vec::new() } else { vec![Effect::Thumbs { run: self.run, photos }] }
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Browse => return vec![Effect::Browse],
            Msg::Picked(folder) => {
                if let Some(folder) = folder {
                    self.folder = Some(folder);
                }
            }
            Msg::Find => {
                let Some(folder) = self.folder.clone().filter(|_| !self.busy) else { return Vec::new() };
                self.busy = true;
                self.failed = None;
                self.run += 1;
                self.cancel = Cancel::new();
                self.reading = Arc::default();
                let (run, cancel, reading) = (self.run, self.cancel.clone(), self.reading.clone());
                return vec![Effect::Search { run, folder, cancel, reading }, Effect::Later(run)];
            }
            Msg::Cancel => {
                self.cancel.cancel();
                self.busy = false;
            }
            Msg::Tick(run) if run == self.run && self.busy => return vec![Effect::Later(run)],
            Msg::Tick(_) => {}
            Msg::Found(run, done) => {
                if run != self.run || !self.busy {
                    return Vec::new();
                }
                self.busy = false;
                match done {
                    Ok(found) => {
                        self.found = Some(found);
                        self.page = 0;
                        self.ticked.clear();
                        self.previews.clear();
                        self.asking = false;
                        return self.previews_wanted();
                    }
                    Err(why) => self.failed = Some(why),
                }
            }
            Msg::Thumbs(run, pictures) => {
                if run == self.run {
                    let made = pictures.iter().map(|(i, p)| (*i, Handle::from_rgba(p.width, p.height, p.rgba.clone())));
                    self.previews.extend(made);
                }
            }
            Msg::Page(page) => {
                self.page = page.min(self.pages().saturating_sub(1));
                let mut out = vec![Effect::ToTop];
                out.extend(self.previews_wanted());
                return out;
            }
            Msg::Choose(photo) => {
                if !self.ticked.remove(&photo) {
                    self.ticked.insert(photo);
                    // One of every pair it is in is always left.
                    for pair in self.found.iter().flat_map(|f| &f.pairs) {
                        if pair.a == photo {
                            self.ticked.remove(&pair.b);
                        } else if pair.b == photo {
                            self.ticked.remove(&pair.a);
                        }
                    }
                }
                self.asking = false;
            }
            Msg::Show(photo) => {
                let path = self.found.as_ref().and_then(|f| f.photos.get(photo)).map(|p| p.path.clone());
                return path.map(Effect::Reveal).into_iter().collect();
            }
            Msg::AskMove => self.asking = !self.ticked.is_empty(),
            Msg::Keep => self.asking = false,
            Msg::Move => {
                if !std::mem::take(&mut self.asking) {
                    return Vec::new();
                }
                let Some(found) = &self.found else { return Vec::new() };
                let paths = self.ticked.iter().filter_map(|i| found.photos.get(*i)).map(|p| p.path.clone()).collect();
                return vec![Effect::Move(paths)];
            }
            Msg::Moved(how) => {
                let mut out = Vec::new();
                if let Some(found) = &self.found {
                    let gone: BTreeSet<&str> = how.moved.iter().map(|(path, _)| path.as_str()).collect();
                    let mut left = Found::clone(found);
                    let there = |i: usize| !gone.contains(found.photos[i].path.as_str());
                    left.pairs.retain(|p| there(p.a) && there(p.b));
                    self.found = Some(Arc::new(left));
                }
                self.ticked.clear();
                self.page = self.page.min(self.pages().saturating_sub(1));
                if !how.moved.is_empty() {
                    let batches = how.moved.iter().map(|(_, batch)| batch.clone()).collect();
                    out.push(Effect::SayMoved(how.moved.len(), batches));
                }
                if how.failed > 0 {
                    out.push(Effect::SayFailed(how.failed));
                }
                out.extend(self.previews_wanted());
                return out;
            }
        }
        Vec::new()
    }
}
