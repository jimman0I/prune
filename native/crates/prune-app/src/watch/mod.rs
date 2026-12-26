//! The Storage watch module: the drives, the folders the person chose, what
//! grew, an estimate of when a drive will be full, and two days side by side.
//! Read-only; its daily look and its notifications both start off.
pub mod access;
pub mod page;
mod words;

use std::sync::Arc;

use prune_core::storage_watch::{Config, DriveSize, FolderSize, History, Sample, Watched};
use serde_json::Value;

/// What a folder may grow by in a week, as offered.
pub const LIMITS: [u64; 4] = [1 << 30, 5 << 30, 10 << 30, 50 << 30];
const USUAL: u64 = LIMITS[1];
/// The newest days offered for comparing.
const DAYS_OFFERED: usize = 8;

#[derive(Debug, Clone)]
pub enum Msg {
    Daily(bool),
    Alerts(bool),
    Add,
    Picked(Option<String>),
    Remove(String),
    Limit(String, u64),
    CheckNow,
    Checked(Result<Arc<History>, String>),
    Loaded(Arc<History>),
    From(i64),
    To(i64),
    AskClear,
    Cancel,
    Clear,
}

#[derive(Debug, Clone)]
pub enum Effect {
    /// The choices to keep in the settings.
    Save(Value),
    Browse,
    Load,
    /// Measure these folders and the drives, and note the day.
    Check(Vec<String>),
    Clear,
}

#[derive(Debug, Default)]
pub struct Watch {
    pub config: Config,
    pub history: Arc<History>,
    pub busy: bool,
    pub asking: bool,
    pub failed: Option<String>,
    from: Option<i64>,
    to: Option<i64>,
}

impl Watch {
    /// What a look at it from More features shows.
    pub fn preview() -> Watch {
        let folder = "C:\\Users\\sample\\Downloads";
        let day = |day: i64, size: u64, free: u64| Sample {
            day,
            drives: [("C:".to_owned(), DriveSize { total: 512 << 30, free: free << 30 })].into(),
            folders: [(
                folder.to_owned(),
                FolderSize { size: size << 30, parts: [("video.mp4".to_owned(), size << 29)].into() },
            )]
            .into(),
        };
        let samples = vec![day(20_810, 8, 96), day(20_811, 9, 94), day(20_812, 12, 90), day(20_813, 15, 86)];
        Watch {
            config: Config { daily: true, alerts: true, folders: vec![Watched { path: folder.into(), limit: USUAL }] },
            history: Arc::new(History { samples, ..History::default() }),
            ..Watch::default()
        }
    }

    pub fn follow(&mut self, saved: Option<&Value>) {
        self.config = Config::read(saved);
    }

    /// The days that can be compared, the oldest first.
    pub fn days(&self) -> Vec<i64> {
        let all = &self.history.samples;
        all[all.len().saturating_sub(DAYS_OFFERED)..].iter().map(|s| s.day).collect()
    }

    /// The two days compared: those chosen, or the newest against the oldest
    /// within a week of it.
    pub fn picked(&self) -> Option<(i64, i64)> {
        let days: Vec<i64> = self.history.samples.iter().map(|s| s.day).collect();
        let (&last, before) = days.split_last()?;
        let usual = before.iter().find(|d| **d >= last - 7).or(before.last())?;
        let there = |day: Option<i64>, or: i64| day.filter(|d| days.contains(d)).unwrap_or(or);
        Some((there(self.from, *usual), there(self.to, last)))
    }

    fn save(&self) -> Vec<Effect> {
        vec![Effect::Save(self.config.value())]
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Daily(on) => self.config.daily = on,
            Msg::Alerts(on) => self.config.alerts = on,
            Msg::Add => return vec![Effect::Browse],
            Msg::Picked(path) => {
                let watched = |p: &str| self.config.folders.iter().any(|f| f.path.eq_ignore_ascii_case(p));
                let Some(path) = path.filter(|p| !watched(p)) else { return Vec::new() };
                self.config.folders.push(Watched { path, limit: USUAL });
            }
            Msg::Remove(path) => self.config.folders.retain(|f| f.path != path),
            Msg::Limit(path, limit) => {
                for folder in self.config.folders.iter_mut().filter(|f| f.path == path) {
                    folder.limit = limit;
                }
            }
            Msg::CheckNow => {
                if self.busy {
                    return Vec::new();
                }
                self.busy = true;
                return vec![Effect::Check(self.config.paths())];
            }
            Msg::Checked(done) => {
                self.busy = false;
                match done {
                    Ok(history) => {
                        self.history = history;
                        self.failed = None;
                    }
                    Err(why) => self.failed = Some(why),
                }
                return Vec::new();
            }
            Msg::Loaded(history) => {
                self.history = history;
                return Vec::new();
            }
            Msg::From(day) => {
                self.from = Some(day);
                return Vec::new();
            }
            Msg::To(day) => {
                self.to = Some(day);
                return Vec::new();
            }
            Msg::AskClear => {
                self.asking = true;
                return Vec::new();
            }
            Msg::Cancel => {
                self.asking = false;
                return Vec::new();
            }
            Msg::Clear => {
                self.asking = false;
                self.history = Arc::default();
                (self.from, self.to) = (None, None);
                return vec![Effect::Clear];
            }
        }
        self.save()
    }
}
