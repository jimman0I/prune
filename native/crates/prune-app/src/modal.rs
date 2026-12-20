//! The dialog over the page (the uninstall, batch and source removal
//! dialogs) and the work their effects start.
//!
//! Every piece of work runs on a thread of its own, started only when the
//! runtime runs its task: a test that counts the tasks `update` hands back
//! never uninstalls, scans or writes anything.
use std::sync::Mutex;

use iced::futures::SinkExt;
use iced::futures::channel::mpsc::Sender;
use iced::{Element, Task};
use prune_core::i18n::{Catalog, FluentValue, count};
use prune_core::leftovers::exclusions::without_excluded;
use prune_core::leftovers::forced::scan_forced_uninstall;
use prune_core::leftovers::scan::{ScanRequest, ScanSources};
use prune_core::leftovers::traces::load_trace_findings;
use prune_core::programs::model::Program;
use prune_core::programs::registry::list_installed_programs;
use prune_core::removal::leftovers::remove_leftovers;
use prune_core::removal::model::RemovalRequest;
use prune_core::uninstall::options::UninstallOptions;
use prune_core::uninstall::run::uninstall_program;
use prune_core::uninstall::sources::{disable_feature, remove_store_app, uninstall_chocolatey, uninstall_update};
use serde_json::Value;

use crate::app::Message;
use crate::uninstall::dialog::{ForcedJob, ScanJob, Uninstall};
use crate::uninstall::source::{Kind, SourceRemove};
use crate::uninstall::view::Ctx;
use crate::uninstall::{batch, dialog, forced, source};

pub enum Modal {
    Uninstall(Box<Uninstall>),
    Batch(Box<batch::Batch>),
    Source(Box<SourceRemove>),
    Forced(Box<forced::Forced>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum ModalMsg {
    Uninstall(dialog::Msg),
    Batch(batch::Msg),
    Source(source::Msg),
    Forced(forced::Msg),
}

impl Modal {
    /// Working: Escape and Close do nothing.
    pub fn busy(&self) -> bool {
        match self {
            Modal::Uninstall(d) => d.busy(),
            Modal::Batch(b) => b.busy(),
            Modal::Source(s) => s.busy(),
            Modal::Forced(f) => f.busy(),
        }
    }

    pub fn close_msg(&self) -> ModalMsg {
        match self {
            Modal::Uninstall(_) => ModalMsg::Uninstall(dialog::Msg::Close),
            Modal::Batch(_) => ModalMsg::Batch(batch::Msg::Close),
            Modal::Source(_) => ModalMsg::Source(source::Msg::Close),
            Modal::Forced(_) => ModalMsg::Forced(forced::Msg::Close),
        }
    }

    /// The dialog's name, as its title reads.
    pub fn label(&self, catalog: &Catalog) -> String {
        match self {
            Modal::Uninstall(d) => {
                catalog.t("uninstallModal.titleNormal", &[("name", FluentValue::from(d.program.name.as_str()))])
            }
            Modal::Batch(b) => catalog.t("batchUninstallModal.title", &[("n", count(b.programs.len()))]),
            Modal::Source(s) => s.program.name.clone(),
            Modal::Forced(_) => catalog.t("uninstallerV3.forced.title", &[]),
        }
    }

    pub fn view<'a>(&'a self, ctx: Ctx<'a>) -> Element<'a, ModalMsg> {
        match self {
            Modal::Uninstall(d) => crate::uninstall::view::view(d, ctx).map(ModalMsg::Uninstall),
            Modal::Batch(b) => batch::view(b, ctx).map(ModalMsg::Batch),
            Modal::Source(s) => source::view(s, ctx).map(ModalMsg::Source),
            Modal::Forced(f) => forced::view(f, ctx).map(ModalMsg::Forced),
        }
    }
}

/// Runs `work` on its own thread once the task runs; `work` answers through
/// the function it is handed, as many times as it likes. A panic in `work`
/// sends `on_panic` instead, so a dialog waiting on this answer is not left
/// in Scanning or Removing for good (busy, so not even closable).
pub fn worker_or<F>(work: F, on_panic: Option<Message>) -> Task<Message>
where
    F: FnOnce(&(dyn Fn(Message) + Sync)) + Send + 'static,
{
    Task::run(
        iced::stream::channel(64, move |out: Sender<Message>| async move {
            std::thread::spawn(move || {
                let out = Mutex::new(out);
                let send = |m: Message| {
                    let mut tx = out.lock().unwrap_or_else(|e| e.into_inner()).clone();
                    let _ = iced::futures::executor::block_on(tx.send(m));
                };
                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| work(&send))).is_err()
                    && let Some(answer) = on_panic
                {
                    send(answer);
                }
            });
        }),
        |m| m,
    )
}

/// A worker nothing waits on (a history line).
pub fn worker<F>(work: F) -> Task<Message>
where
    F: FnOnce(&(dyn Fn(Message) + Sync)) + Send + 'static,
{
    worker_or(work, None)
}

const PANICKED: &str = "Something went wrong inside Prune. Nothing more was changed by this step.";

fn single(m: dialog::Msg) -> Message {
    Message::Modal(ModalMsg::Uninstall(m))
}
fn many(m: batch::Msg) -> Message {
    Message::Modal(ModalMsg::Batch(m))
}

/// The program's own uninstaller, its events as they happen.
pub fn run_uninstall(program_id: String, opts: UninstallOptions, generation: u64) -> Task<Message> {
    worker_or(
        move |send| {
            let result = uninstall_program(&program_id, &opts, &|e| send(single(dialog::Msg::Event(generation, e))));
            send(single(dialog::Msg::Uninstalled(generation, result)));
        },
        Some(single(dialog::Msg::Uninstalled(generation, Err(PANICKED.into())))),
    )
}

fn scan_request(job: &ScanJob) -> ScanRequest {
    ScanRequest {
        name: job.name.clone(),
        publisher: job.publisher.clone(),
        mode: job.mode,
        anchors: job.anchors.clone(),
        self_id: job.self_id.clone(),
        trace: job.trace.as_deref().and_then(load_trace_findings),
    }
}

pub fn scan(job: ScanJob, opts: UninstallOptions, generation: u64) -> Task<Message> {
    worker_or(
        move |send| {
            let result = prune_core::leftovers::scan::run(&scan_request(&job), &opts);
            send(single(dialog::Msg::Scanned(generation, Ok(Box::new(result)))));
        },
        Some(single(dialog::Msg::Scanned(generation, Err(PANICKED.into())))),
    )
}

pub fn forced_scan(job: ForcedJob, opts: UninstallOptions, generation: u64) -> Task<Message> {
    let panicked = single(dialog::Msg::Scanned(generation, Err(PANICKED.into())));
    worker_or(
        move |send| {
            let installed = list_installed_programs();
            let result = scan_forced_uninstall(
                &job.name,
                &job.publisher,
                job.registry_key.as_deref(),
                job.mode,
                &job.anchors,
                &installed,
                &ScanSources::system(),
            )
            .map(|r| Box::new(without_excluded(r, &opts.exclude_folders, &opts.exclude_registry_keys)));
            send(single(dialog::Msg::Scanned(generation, result)));
        },
        Some(panicked),
    )
}

pub fn remove(
    request: RemovalRequest,
    opts: UninstallOptions,
    answer: fn(u64, Result<Box<prune_core::removal::leftovers::RemovalOutcome>, String>) -> Message,
    generation: u64,
) -> Task<Message> {
    worker_or(
        move |send| {
            let installed = list_installed_programs();
            let outcome = remove_leftovers(&request, &opts, &installed);
            send(answer(generation, Ok(Box::new(outcome))));
        },
        Some(answer(generation, Err(PANICKED.into()))),
    )
}

pub fn single_removed(
    generation: u64,
    outcome: Result<Box<prune_core::removal::leftovers::RemovalOutcome>, String>,
) -> Message {
    single(dialog::Msg::Removed(generation, outcome))
}

pub fn batch_removed(
    generation: u64,
    outcome: Result<Box<prune_core::removal::leftovers::RemovalOutcome>, String>,
) -> Message {
    many(batch::Msg::Removed(generation, outcome))
}

/// A history line; the uninstall dialog wants the new entry's id back.
pub fn record_history(fields: Value, keep: bool, id_for: Option<u64>) -> Task<Message> {
    worker(move |send| {
        let id = prune_core::history::record(&fields, keep).ok().flatten();
        if let Some(generation) = id_for {
            send(single(dialog::Msg::HistoryId(generation, id)));
        }
    })
}

pub fn patch_history(id: String, fields: Value) -> Task<Message> {
    worker(move |_| {
        prune_core::history::update(&id, &fields);
    })
}

/// One program of a batch: a Store app through Windows, anything else
/// through its own uninstaller.
pub fn run_batch_program(program: Program, opts: UninstallOptions, generation: u64) -> Task<Message> {
    let panicked = many(batch::Msg::ProgramDone(generation, program.id.clone(), Err(PANICKED.into())));
    worker_or(
        move |send| {
            let id = program.id.clone();
            let result = if program.source == prune_core::programs::model::Source::Store {
                let out = remove_store_app(program.package_full_name.as_deref().unwrap_or(""));
                if out.ok { Ok(()) } else { Err(out.error.unwrap_or_default()) }
            } else {
                let events = |e| send(many(batch::Msg::Event(generation, id.clone(), e)));
                uninstall_program(&program.id, &opts, &events)
            };
            send(many(batch::Msg::ProgramDone(generation, id, result)));
        },
        Some(panicked),
    )
}

pub fn scan_all(jobs: Vec<(String, ScanJob)>, opts: UninstallOptions, generation: u64) -> Task<Message> {
    worker_or(
        move |send| {
            let scans = jobs
                .iter()
                .map(|(name, job)| (name.clone(), prune_core::leftovers::scan::run(&scan_request(job), &opts)))
                .collect();
            send(many(batch::Msg::Scanned(generation, Ok(scans))));
        },
        Some(many(batch::Msg::Scanned(generation, Err(PANICKED.into())))),
    )
}

/// The folder dialog, off the UI thread: it blocks until the person answers.
pub fn pick_folder(generation: u64) -> Task<Message> {
    let panicked = Message::Modal(ModalMsg::Forced(forced::Msg::Picked(generation, Err(PANICKED.into()))));
    worker_or(
        move |send| {
            let answer = prune_core::dialogs::pick_folder();
            send(Message::Modal(ModalMsg::Forced(forced::Msg::Picked(generation, answer))));
        },
        Some(panicked),
    )
}

/// A Store app, a Chocolatey package, a feature or an update.
pub fn remove_source(program: Program, allow: bool, generation: u64) -> Task<Message> {
    let panicked = Message::Modal(ModalMsg::Source(source::Msg::Removed(
        generation,
        prune_core::uninstall::sources::SourceOutcome { error: Some(PANICKED.into()), ..Default::default() },
    )));
    worker_or(
        move |send| {
            let outcome = match Kind::of(&program) {
                Kind::Store => remove_store_app(program.package_full_name.as_deref().unwrap_or("")),
                Kind::Feature => disable_feature(program.feature_name.as_deref().unwrap_or(""), allow),
                Kind::Update => uninstall_update(&format!("KB{}", program.kb.as_deref().unwrap_or("")), allow),
                Kind::Chocolatey => uninstall_chocolatey(program.chocolatey_id.as_deref().unwrap_or("")),
            };
            send(Message::Modal(ModalMsg::Source(source::Msg::Removed(generation, outcome))));
        },
        Some(panicked),
    )
}
