//! The Storage report module: one summary of the disk, made when asked, saved
//! as a page or copied as text. Read-only, and a shared copy leaves the
//! person's name out unless they say otherwise.
pub mod access;
pub mod page;
mod words;

use std::sync::Arc;

use prune_core::clean::cancel::Cancel;
use prune_core::storage_report::Report;
use prune_core::storage_watch::DriveSize;

pub(crate) use words::page as page_of;

#[derive(Debug, Clone)]
pub enum Msg {
    Drives(Vec<String>),
    Target(String),
    Browse,
    Picked(Option<String>),
    Make,
    Cancel,
    /// Which run it answers, so that a cancelled one is not taken.
    Made(u64, Result<Arc<Report>, String>),
    Hide(bool),
    Save,
    Saved(Result<Option<String>, String>),
    Copy,
    Show,
    DeepClean,
}

#[derive(Debug, Clone)]
pub enum Effect {
    Drives,
    Browse,
    Make { run: u64, root: String, cancel: Cancel },
    Save,
    Copy,
    Reveal(String),
    DeepClean,
}

#[derive(Debug)]
pub struct Sheet {
    pub drives: Vec<String>,
    /// The drive or folder the next report looks at.
    pub root: String,
    pub busy: bool,
    pub report: Option<Arc<Report>>,
    pub failed: Option<String>,
    /// Where the page was last saved.
    pub saved: Option<String>,
    pub copied: bool,
    pub hide: bool,
    /// The person's home folder, whose name a shared copy leaves out.
    pub home: Option<String>,
    run: u64,
    cancel: Cancel,
}

impl Default for Sheet {
    fn default() -> Sheet {
        let drive = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
        Sheet {
            drives: Vec::new(),
            root: format!("{drive}\\"),
            busy: false,
            report: None,
            failed: None,
            saved: None,
            copied: false,
            hide: true,
            home: None,
            run: 0,
            cancel: Cancel::new(),
        }
    }
}

impl Sheet {
    /// What a look at it from More features shows.
    pub fn preview() -> Sheet {
        let folder = |name: &str, gigabytes: u64| (format!("C:\\Users\\sample\\{name}"), gigabytes << 30);
        let report = Report {
            day: 20_813,
            drives: vec![("C:".into(), DriveSize { total: 512 << 30, free: 86 << 30 })],
            root: "C:\\".into(),
            biggest: vec![folder("Videos", 120), folder("Downloads", 41), folder("Pictures", 18)],
            since: Some(20_806),
            grew: vec![("C:\\Users\\sample\\Downloads".into(), 33 << 30, 41 << 30)],
            safe_bytes: 3 << 30,
            safe_places: 9,
        };
        Sheet {
            drives: vec!["C:".into()],
            report: Some(Arc::new(report)),
            home: Some("C:\\Users\\sample".into()),
            ..Sheet::default()
        }
    }

    /// The number of the run under way or last made.
    pub fn run(&self) -> u64 {
        self.run
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Drives(drives) => self.drives = drives,
            Msg::Target(root) => self.root = root,
            Msg::Browse => return vec![Effect::Browse],
            Msg::Picked(folder) => {
                if let Some(folder) = folder {
                    self.root = folder;
                }
            }
            Msg::Make => {
                if self.busy {
                    return Vec::new();
                }
                self.busy = true;
                self.failed = None;
                self.run += 1;
                self.cancel = Cancel::new();
                return vec![Effect::Make { run: self.run, root: self.root.clone(), cancel: self.cancel.clone() }];
            }
            Msg::Cancel => {
                self.cancel.cancel();
                self.busy = false;
            }
            Msg::Made(run, done) => {
                if run != self.run || !self.busy {
                    return Vec::new();
                }
                self.busy = false;
                match done {
                    Ok(report) => {
                        self.report = Some(report);
                        (self.saved, self.copied) = (None, false);
                    }
                    Err(why) => self.failed = Some(why),
                }
            }
            Msg::Hide(on) => {
                self.hide = on;
                self.copied = false;
            }
            Msg::Save if self.report.is_some() => return vec![Effect::Save],
            Msg::Copy if self.report.is_some() => {
                self.copied = true;
                return vec![Effect::Copy];
            }
            Msg::Save | Msg::Copy => {}
            Msg::Saved(done) => match done {
                Ok(Some(path)) => {
                    self.saved = Some(path);
                    self.failed = None;
                }
                Ok(None) => {}
                Err(why) => self.failed = Some(why),
            },
            Msg::Show => return self.saved.clone().map(Effect::Reveal).into_iter().collect(),
            Msg::DeepClean => return vec![Effect::DeepClean],
        }
        Vec::new()
    }
}
