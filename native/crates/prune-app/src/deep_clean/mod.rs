//! The Deep Clean screen: [`state`] decides, this carries out.
//!
//! A scan and a clean each run on a thread of their own, started only when the
//! runtime runs the task: a test that counts tasks never scans or deletes
//! anything. Leaving the screen stops neither (3.x keeps the screen mounted): a
//! scan takes minutes and a clean's Quarantine batches must not be lost.
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use iced::Task;
use iced::futures::SinkExt;
use iced::futures::channel::mpsc::Sender;
use prune_core::clean::guards::CleanGuards;
use prune_core::clean::jobs::{
    ElevatedClean, JobHandle, JunkEvent, ShredEvent, clean_elevated, start_clean, start_junk_remove, start_junk_scan,
    start_scan, start_shred,
};
use prune_core::clean::junk_patterns::JunkPattern;
use prune_core::clean::rules::load_all;
use prune_core::clean::ui_memory::Memory;
use prune_core::clean::user_rules::load_user_rules;
use prune_core::settings::Settings;
use prune_core::uninstall::options::UninstallOptions;

pub mod access;
pub mod banners;
pub mod biggest;
pub mod ends;
pub mod fixture;
pub mod footer;
pub mod junk_dialog;
pub mod log;
pub mod motion;
pub mod page;
pub mod parts;
pub mod sections;
pub mod shred_dialog;
pub mod simple;
pub mod state;
pub mod tree;
pub mod warning;
pub mod wipe_dialog;
pub mod words;

pub use state::{DeepClean, Effect, Env, Msg};

/// The running job, reachable from the button that stops it. Stop can come
/// before the thread has started; the job is then stopped as it is handed over.
#[derive(Debug, Clone, Default)]
pub struct Stopper(Arc<Mutex<Slot>>);

#[derive(Default)]
struct Slot {
    stop: bool,
    job: Option<JobHandle>,
}

impl std::fmt::Debug for Slot {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Slot").field("stop", &self.stop).field("running", &self.job.is_some()).finish()
    }
}

impl Stopper {
    pub fn stop(&self) {
        let mut slot = self.0.lock().unwrap_or_else(|e| e.into_inner());
        slot.stop = true;
        if let Some(job) = &slot.job {
            job.stop();
        }
    }
    pub fn hold(&self, job: JobHandle) {
        let mut slot = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if slot.stop {
            job.stop();
        }
        slot.job = Some(job);
    }
}

/// Saves to one file from several threads: a save that was asked for earlier
/// never lands on top of a later one.
#[derive(Debug, Clone, Default)]
pub struct Saver {
    asked: u64,
    done: Arc<Mutex<u64>>,
}

impl Saver {
    /// Numbers this save now, on the caller's thread; the returned function does it.
    pub fn save<F: FnOnce() + Send + 'static>(&mut self, write: F) -> impl FnOnce() + Send + use<F> {
        self.asked += 1;
        let (number, done) = (self.asked, self.done.clone());
        move || {
            let mut done = done.lock().unwrap_or_else(|e| e.into_inner());
            if number > *done {
                write();
                *done = number;
            }
        }
    }
}

/// Runs a job and turns its events into messages, in order, until it ends.
fn stream<E: 'static, M: Send + 'static>(
    stopper: Stopper,
    start: impl FnOnce(Box<dyn FnMut(E) + Send>) -> JobHandle + Send + 'static,
    wrap: impl Fn(E) -> M + Send + 'static,
) -> Task<M> {
    Task::run(
        iced::stream::channel(256, move |out: Sender<M>| async move {
            let mut out = out;
            // A window that has closed reads nothing more; the job still ends.
            let sink = move |event| {
                let _ = iced::futures::executor::block_on(out.send(wrap(event)));
            };
            stopper.hold(start(Box::new(sink)));
        }),
        |m| m,
    )
}

/// Reads the rules and what was remembered.
pub fn load(memory: PathBuf) -> Task<Msg> {
    crate::applications::blocking(move || {
        let rules = load_all(load_user_rules()).map_err(|e| e.to_string());
        Msg::Listed(Arc::new(state::Listed { rules, memory: Memory::load(&memory) }))
    })
}

/// Reads the icons of the programs the categories are named after.
pub fn icons() -> Task<Msg> {
    crate::applications::blocking(|| {
        let found = std::panic::catch_unwind(prune_core::clean::category_icons::category_icons);
        // A missing icon is a lettered tile, never an error.
        Msg::Icons(Arc::new(found.unwrap_or_default()))
    })
}

pub fn scan(number: u64, settings: &Settings, stopper: Stopper) -> Task<Msg> {
    let guards = CleanGuards::from_settings(settings, None);
    stream(stopper, move |sink| start_scan(guards, sink), move |event| Msg::Scanning(number, event))
}

pub fn clean(
    number: u64,
    ids: Vec<String>,
    removal: Option<&'static str>,
    settings: &Settings,
    stopper: Stopper,
) -> Task<Msg> {
    let guards = CleanGuards::from_settings(settings, removal);
    stream(stopper, move |sink| start_clean(ids, guards, sink), move |event| Msg::Cleaning(number, event))
}

/// Raises the UAC prompt: only ever from the button that says so.
pub fn elevated(number: u64, ids: Vec<String>, settings: &Settings) -> Task<Msg> {
    let guards = CleanGuards::from_settings(settings, None);
    crate::applications::blocking(move || {
        let done = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| clean_elevated(&ids, &guards)));
        Msg::ElevatedDone(number, done.unwrap_or_else(|_| ElevatedClean::Failed(crate::modal::PANICKED.into())))
    })
}

pub fn junk_scan(
    generation: u64,
    roots: Vec<String>,
    patterns: Vec<JunkPattern>,
    settings: &Settings,
    stopper: Stopper,
) -> Task<junk_dialog::Msg> {
    let guards = CleanGuards::from_settings(settings, None);
    let wrap = move |event: JunkEvent| junk_dialog::Msg::Event(generation, event);
    stream(stopper, move |sink| start_junk_scan(roots, patterns, guards, sink), wrap)
}

pub fn junk_remove(
    generation: u64,
    paths: Vec<String>,
    patterns: Vec<JunkPattern>,
    settings: &Settings,
    limits: UninstallOptions,
) -> Task<junk_dialog::Msg> {
    let guards = CleanGuards::from_settings(settings, None);
    let wrap = move |event: JunkEvent| junk_dialog::Msg::Event(generation, event);
    stream(Stopper::default(), move |sink| start_junk_remove(paths, patterns, guards, limits, sink), wrap)
}

pub fn shred(
    generation: u64,
    paths: Vec<String>,
    passes: u32,
    settings: &Settings,
    stopper: Stopper,
) -> Task<shred_dialog::Msg> {
    use shred_dialog::Msg;
    let guards = CleanGuards::from_settings(settings, None);
    let wrap = move |event| match event {
        ShredEvent::Progress(p) => Msg::Progress(generation, p),
        ShredEvent::Done(report) => Msg::Finished(generation, Ok(report)),
        ShredEvent::Error(why) => Msg::Finished(generation, Err(why)),
    };
    stream(stopper, move |sink| start_shred(paths, passes, guards, sink), wrap)
}
