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
use prune_core::clean::guards::CleanGuards;
use prune_core::i18n::{Catalog, count};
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
use crate::bug_report;
use crate::dashboard::tools;
use crate::deep_clean::{junk_dialog, shred_dialog, wipe_dialog};
use crate::disk_map::dialogs as disk;
use crate::duplicates::confirm;
use crate::shortcuts;
use crate::startup::add;
use crate::uninstall::dialog::{ForcedJob, ScanJob, Uninstall};
use crate::uninstall::source::{Kind, SourceRemove};
use crate::uninstall::view::Ctx;
use crate::uninstall::{batch, dialog, find, forced, hunter, monitor, other_accounts, source};
use crate::whats_new;

pub enum Modal {
    Uninstall(Box<Uninstall>),
    Batch(Box<batch::Batch>),
    Source(Box<SourceRemove>),
    Forced(Box<forced::Forced>),
    Hunter(Box<hunter::Hunter>),
    Monitor(Box<monitor::MonitorDialog>),
    Accounts(Box<other_accounts::OtherAccounts>),
    Find(Box<find::Find>),
    Junk(Box<junk_dialog::Junk>),
    Shred(Box<shred_dialog::Shred>),
    Wipe(Box<wipe_dialog::Wipe>),
    Disk(Box<disk::Dialog>),
    Duplicates(confirm::Confirm),
    AddStartup(Box<add::Add>),
    Tools(Box<tools::Tools>),
    BugReport(Box<bug_report::BugReport>),
    WhatsNew(whats_new::WhatsNew),
    ModeChoice(crate::mode_choice::ModeChoice),
    StartupPicks(crate::startup::picks::Picks),
    StartupCareful(crate::startup::careful::Ask),
    Offer(crate::offer::Offer),
    Shortcuts,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ModalMsg {
    Uninstall(dialog::Msg),
    Batch(batch::Msg),
    Source(source::Msg),
    Forced(forced::Msg),
    Hunter(hunter::Msg),
    Monitor(monitor::Msg),
    Accounts(other_accounts::Msg),
    Find(find::Msg),
    Junk(junk_dialog::Msg),
    Shred(shred_dialog::Msg),
    Wipe(wipe_dialog::Msg),
    Disk(disk::Msg),
    Duplicates(confirm::Msg),
    AddStartup(add::Msg),
    Tools(tools::Msg),
    BugReport(bug_report::Msg),
    WhatsNew(whats_new::Msg),
    ModeChoice(crate::mode_choice::Msg),
    StartupPicks(crate::startup::picks::Msg),
    StartupCareful(crate::startup::careful::Msg),
    Offer(crate::offer::Msg),
    Shortcuts(shortcuts::Msg),
}

impl Modal {
    /// Working: Escape and Close do nothing.
    pub fn busy(&self) -> bool {
        match self {
            Modal::Uninstall(d) => d.busy(),
            Modal::Batch(b) => b.busy(),
            Modal::Source(s) => s.busy(),
            Modal::Forced(f) => f.busy(),
            Modal::Hunter(h) => h.busy(),
            Modal::Monitor(m) => m.busy(),
            Modal::Accounts(a) => a.busy(),
            Modal::Find(f) => f.busy(),
            Modal::Junk(j) => j.busy(),
            Modal::Shred(s) => s.busy(),
            Modal::AddStartup(a) => a.busy,
            Modal::BugReport(b) => b.busy(),
            Modal::Wipe(_) | Modal::Disk(_) | Modal::Duplicates(_) | Modal::StartupCareful(_) => false,
            Modal::Tools(_) | Modal::WhatsNew(_) | Modal::ModeChoice(_) | Modal::StartupPicks(_) | Modal::Shortcuts => {
                false
            }
            Modal::Offer(_) => false,
        }
    }

    pub fn close_msg(&self) -> ModalMsg {
        match self {
            Modal::Uninstall(_) => ModalMsg::Uninstall(dialog::Msg::Close),
            Modal::Batch(_) => ModalMsg::Batch(batch::Msg::Close),
            Modal::Source(_) => ModalMsg::Source(source::Msg::Close),
            Modal::Forced(_) => ModalMsg::Forced(forced::Msg::Close),
            Modal::Hunter(_) => ModalMsg::Hunter(hunter::Msg::Close),
            Modal::Monitor(_) => ModalMsg::Monitor(monitor::Msg::Close),
            Modal::Accounts(_) => ModalMsg::Accounts(other_accounts::Msg::Close),
            Modal::Find(_) => ModalMsg::Find(find::Msg::Close),
            Modal::Junk(_) => ModalMsg::Junk(junk_dialog::Msg::Close),
            Modal::Shred(_) => ModalMsg::Shred(shred_dialog::Msg::Close),
            Modal::Wipe(_) => ModalMsg::Wipe(wipe_dialog::Msg::Cancel),
            Modal::Disk(_) => ModalMsg::Disk(disk::Msg::Close),
            Modal::Duplicates(_) => ModalMsg::Duplicates(confirm::Msg::Close),
            Modal::AddStartup(_) => ModalMsg::AddStartup(add::Msg::Close),
            Modal::Tools(_) => ModalMsg::Tools(tools::Msg::Close),
            Modal::BugReport(_) => ModalMsg::BugReport(bug_report::Msg::Close),
            Modal::WhatsNew(_) => ModalMsg::WhatsNew(whats_new::Msg::Close),
            Modal::ModeChoice(_) => ModalMsg::ModeChoice(crate::mode_choice::Msg::Close),
            Modal::StartupPicks(_) => ModalMsg::StartupPicks(crate::startup::picks::Msg::Close),
            Modal::StartupCareful(_) => ModalMsg::StartupCareful(crate::startup::careful::Msg::Close),
            Modal::Offer(_) => ModalMsg::Offer(crate::offer::Msg::Close),
            Modal::Shortcuts => ModalMsg::Shortcuts(shortcuts::Msg::Close),
        }
    }

    /// A click beside it closes it: nothing is asked and nothing would be lost.
    pub fn closes_beside(&self) -> bool {
        matches!(
            self,
            Modal::Tools(_) | Modal::WhatsNew(_) | Modal::ModeChoice(_) | Modal::StartupPicks(_) | Modal::Shortcuts
        )
    }

    /// The dialog's name, as its title reads.
    pub fn label(&self, catalog: &Catalog) -> String {
        match self {
            Modal::Uninstall(d) => crate::uninstall::view::title(d, catalog),
            Modal::Batch(b) => catalog.t("batchUninstallModal.title", &[("n", count(b.programs.len()))]),
            Modal::Source(s) => source::title(s, catalog),
            Modal::Forced(_) => catalog.t("uninstallerV3.forced.title", &[]),
            Modal::Hunter(_) => catalog.t("uninstallerV3.hunter.title", &[]),
            Modal::Monitor(_) => catalog.t("uninstallerV3.monitor.title", &[]),
            Modal::Accounts(_) => catalog.t("otherV7.title", &[]),
            Modal::Find(_) => catalog.t("explorerV3.find.title", &[]),
            Modal::Junk(_) => catalog.t("junkFiles.title", &[]),
            Modal::Shred(_) => catalog.t("deepCleanV3.shred.title", &[]),
            Modal::Wipe(_) => catalog.t("deepClean.wipe.title", &[]),
            Modal::Disk(d) => d.label(catalog),
            Modal::Duplicates(d) => d.label(catalog),
            Modal::AddStartup(_) => catalog.t("startup.add.title", &[]),
            Modal::Tools(_) => catalog.t("windowsToolsV1.title", &[]),
            Modal::BugReport(_) => catalog.t("bugReport.title", &[]),
            Modal::WhatsNew(w) => w.title(catalog),
            Modal::ModeChoice(_) => catalog.t("modeChoice.title", &[]),
            Modal::StartupPicks(_) => catalog.t("startup.recommended.title", &[]),
            Modal::StartupCareful(d) => d.title(catalog),
            Modal::Offer(o) => o.title(catalog),
            Modal::Shortcuts => shortcuts::title(catalog),
        }
    }

    /// What it says to a screen reader.
    pub fn access(&self, ctx: &Ctx) -> Vec<crate::access::Item<ModalMsg>> {
        use crate::deep_clean::access;
        use crate::uninstall::access as removal;
        fn all<M>(items: Vec<crate::access::Item<M>>, f: fn(M) -> ModalMsg) -> Vec<crate::access::Item<ModalMsg>> {
            items.into_iter().map(|i| i.map(&f)).collect()
        }
        match self {
            Modal::Uninstall(d) => all(removal::single(d, ctx), ModalMsg::Uninstall),
            Modal::Batch(b) => all(removal::several(b, ctx), ModalMsg::Batch),
            Modal::Source(s) => all(removal::source(s, ctx), ModalMsg::Source),
            Modal::Forced(f) => all(removal::forced(f, ctx), ModalMsg::Forced),
            Modal::Hunter(h) => all(removal::hunter(h, ctx), ModalMsg::Hunter),
            Modal::Monitor(m) => all(removal::monitor(m, ctx), ModalMsg::Monitor),
            Modal::Accounts(a) => all(removal::accounts(a, ctx), ModalMsg::Accounts),
            Modal::Find(f) => all(removal::find(f, ctx), ModalMsg::Find),
            Modal::Junk(j) => all(access::junk(j, ctx), ModalMsg::Junk),
            Modal::Shred(s) => all(access::shred(s, ctx), ModalMsg::Shred),
            Modal::Wipe(w) => all(access::wipe(w, ctx), ModalMsg::Wipe),
            Modal::Disk(d) => all(crate::disk_map::access::dialog(d, ctx), ModalMsg::Disk),
            Modal::Duplicates(d) => all(crate::duplicates::access::dialog(d, ctx), ModalMsg::Duplicates),
            Modal::AddStartup(d) => all(crate::startup::access::dialog(d, ctx), ModalMsg::AddStartup),
            Modal::Tools(d) => all(tools::access(d, ctx), ModalMsg::Tools),
            Modal::BugReport(d) => all(bug_report::access(d, ctx), ModalMsg::BugReport),
            Modal::WhatsNew(d) => all(whats_new::access(d, ctx), ModalMsg::WhatsNew),
            Modal::ModeChoice(d) => all(crate::mode_choice::access(d, ctx), ModalMsg::ModeChoice),
            Modal::StartupPicks(d) => all(crate::startup::picks::access(d, ctx), ModalMsg::StartupPicks),
            Modal::StartupCareful(d) => all(crate::startup::careful::access(d, ctx), ModalMsg::StartupCareful),
            Modal::Offer(d) => all(crate::offer::access(d, ctx), ModalMsg::Offer),
            Modal::Shortcuts => all(shortcuts::access(ctx), ModalMsg::Shortcuts),
        }
    }

    pub fn view<'a>(&'a self, ctx: Ctx<'a>) -> Element<'a, ModalMsg> {
        match self {
            Modal::Uninstall(d) => crate::uninstall::view::view(d, ctx).map(ModalMsg::Uninstall),
            Modal::Batch(b) => batch::view(b, ctx).map(ModalMsg::Batch),
            Modal::Source(s) => source::view(s, ctx).map(ModalMsg::Source),
            Modal::Forced(f) => forced::view(f, ctx).map(ModalMsg::Forced),
            Modal::Hunter(h) => hunter::view(h, ctx).map(ModalMsg::Hunter),
            Modal::Monitor(m) => monitor::view(m, ctx).map(ModalMsg::Monitor),
            Modal::Accounts(a) => other_accounts::view(a, ctx).map(ModalMsg::Accounts),
            Modal::Find(f) => find::view(f, ctx).map(ModalMsg::Find),
            Modal::Junk(j) => junk_dialog::view(j, ctx).map(ModalMsg::Junk),
            Modal::Shred(s) => shred_dialog::view(s, ctx).map(ModalMsg::Shred),
            Modal::Wipe(w) => wipe_dialog::view(w, ctx).map(ModalMsg::Wipe),
            Modal::Disk(d) => disk::view(d, ctx).map(ModalMsg::Disk),
            Modal::Duplicates(d) => confirm::view(d, ctx).map(ModalMsg::Duplicates),
            Modal::AddStartup(d) => add::view(d, ctx).map(ModalMsg::AddStartup),
            Modal::Tools(d) => tools::view(d, ctx).map(ModalMsg::Tools),
            Modal::BugReport(d) => bug_report::view(d, ctx).map(ModalMsg::BugReport),
            Modal::WhatsNew(d) => whats_new::view(d, ctx).map(ModalMsg::WhatsNew),
            Modal::ModeChoice(d) => crate::mode_choice::view(d, ctx).map(ModalMsg::ModeChoice),
            Modal::StartupPicks(d) => crate::startup::picks::view(d, ctx).map(ModalMsg::StartupPicks),
            Modal::StartupCareful(d) => crate::startup::careful::view(d, ctx).map(ModalMsg::StartupCareful),
            Modal::Offer(d) => crate::offer::view(d, ctx).map(ModalMsg::Offer),
            Modal::Shortcuts => shortcuts::view(ctx).map(ModalMsg::Shortcuts),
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

pub(crate) const PANICKED: &str = "Something went wrong inside Prune. Nothing more was changed by this step.";

fn single(m: dialog::Msg) -> Message {
    Message::Modal(ModalMsg::Uninstall(m))
}
fn many(m: batch::Msg) -> Message {
    Message::Modal(ModalMsg::Batch(m))
}

/// System Protection, turned on because the person pressed for it.
pub fn turn_on_protection(answer: impl Fn(Result<(), String>) -> Message + Send + 'static) -> Task<Message> {
    worker_or(move |send| send(answer(prune_core::uninstall::restore_point::enable())), None)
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
            .map(|r| without_excluded(r, &opts.exclude_folders, &opts.exclude_registry_keys))
            .map(|r| Box::new(prune_core::leftovers::scan::without_nested(r)));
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

fn junk_msg(m: junk_dialog::Msg) -> Message {
    Message::Modal(ModalMsg::Junk(m))
}
fn shred_msg(m: shred_dialog::Msg) -> Message {
    Message::Modal(ModalMsg::Shred(m))
}
fn wipe_msg(m: wipe_dialog::Msg) -> Message {
    Message::Modal(ModalMsg::Wipe(m))
}

/// The drives a junk scan can look through. A list that cannot be read is an
/// empty one: a folder can still be typed.
pub fn junk_drives(generation: u64) -> Task<Message> {
    let answer = move |drives| junk_msg(junk_dialog::Msg::Drives(generation, drives));
    worker(move |send| send(answer(prune_core::clean::local_drives::list_local_drives())))
}

pub fn junk_pick(generation: u64) -> Task<Message> {
    let answer = move |picked| junk_msg(junk_dialog::Msg::Picked(generation, picked));
    worker_or(move |send| send(answer(prune_core::dialogs::pick_folder())), Some(answer(Err(PANICKED.into()))))
}

/// Opens the folder a junk file is in; says why when Windows will not.
pub fn junk_reveal(path: String) -> Task<Message> {
    worker(move |send| {
        if let Err(why) = prune_core::programs::hunter::reveal_in_explorer(&path) {
            send(junk_msg(junk_dialog::Msg::RevealFailed(why)));
        }
    })
}

pub fn shred_pick(generation: u64, folders: bool) -> Task<Message> {
    let answer = move |picked| shred_msg(shred_dialog::Msg::Picked(generation, picked));
    worker_or(move |send| send(answer(prune_core::dialogs::pick_many(folders))), Some(answer(Err(PANICKED.into()))))
}

/// Counts what would be destroyed. Reads only.
pub fn shred_preview(generation: u64, paths: Vec<String>, guards: CleanGuards) -> Task<Message> {
    let answer = move |counted| shred_msg(shred_dialog::Msg::Previewed(generation, counted));
    worker_or(
        move |send| send(answer(prune_core::clean::shred_tool::preview(&paths, &guards))),
        Some(answer(Err(PANICKED.into()))),
    )
}

pub fn wipe_drives(generation: u64) -> Task<Message> {
    use prune_core::clean::local_drives::{list_fixed_drives, profile_drive};
    let answer = move |drives, profile| wipe_msg(wipe_dialog::Msg::Drives(generation, drives, profile));
    worker_or(
        move |send| send(answer(list_fixed_drives(), profile_drive())),
        // The profile's own drive still works, without a choice.
        Some(answer(Vec::new(), String::new())),
    )
}

/// The one-second write test.
pub fn wipe_measure(generation: u64, ask: u64, drive: Option<String>, passes: u32) -> Task<Message> {
    let answer = move |measured| wipe_msg(wipe_dialog::Msg::Measured(generation, ask, measured));
    worker_or(
        move |send| {
            let measured = prune_core::clean::actions::wipe::estimate(drive.as_deref(), passes);
            send(answer(measured.map_err(|e| e.to_string())));
        },
        Some(answer(Err(PANICKED.into()))),
    )
}

/// The elevated copy of the other accounts' registry files, and the read of
/// the copies: one administrator prompt, a minute at most.
pub fn scan_accounts(generation: u64, profiles: Vec<prune_core::programs::accounts::Profile>) -> Task<Message> {
    let panicked = Message::Modal(ModalMsg::Accounts(other_accounts::Msg::Scanned(
        generation,
        Err(prune_core::programs::other_accounts::Refused::Failed(PANICKED.into())),
    )));
    worker_or(
        move |send| {
            let answer = prune_core::programs::other_accounts::scan_other_accounts(&profiles);
            send(Message::Modal(ModalMsg::Accounts(other_accounts::Msg::Scanned(generation, answer))));
        },
        Some(panicked),
    )
}

/// What a dropped program file or shortcut belongs to: which installed
/// program owns it, found off the UI thread (reading a shortcut and walking
/// the program list take a moment).
pub fn find_lookup(generation: u64, path: String, programs: Vec<Program>) -> Task<Message> {
    use prune_core::programs::find::{find_program_for_file, resolve_shortcut_target};
    use prune_core::programs::protection::Env;
    let answer = move |outcome: find::Outcome| Message::Modal(ModalMsg::Find(find::Msg::Found(generation, outcome)));
    let panicked = answer(find::Outcome::Failed(PANICKED.into()));
    worker_or(
        move |send| {
            let found = find_program_for_file(
                &path,
                &programs,
                &Env::from_env(),
                |p| std::path::Path::new(p).is_file(),
                resolve_shortcut_target,
            );
            send(answer(find::outcome_of(found, &programs)));
        },
        Some(panicked),
    )
}

/// Asks Windows to start Prune again as administrator. Blocks on the prompt,
/// so it runs on a worker; the answer goes to Hunter, which asks the app to
/// quit when the elevated copy is starting.
pub fn restart_admin() -> Task<Message> {
    use prune_core::relaunch::{RestartOutcome, restart_elevated};
    let answer = |o: RestartOutcome| Message::Modal(ModalMsg::Hunter(hunter::Msg::AdminRestarted(o)));
    worker_or(
        move |send| send(answer(restart_elevated(std::process::id()))),
        Some(answer(RestartOutcome::Failed(PANICKED.into()))),
    )
}

fn monitor_msg(m: monitor::Msg) -> Message {
    Message::Modal(ModalMsg::Monitor(m))
}

/// Where the monitor is.
pub fn monitor_poll(monitor: prune_core::monitor::session::Monitor, generation: u64) -> Task<Message> {
    worker(move |send| send(monitor_msg(monitor::Msg::Polled(generation, monitor.status()))))
}

pub fn monitor_traces(generation: u64) -> Task<Message> {
    worker(move |send| {
        send(monitor_msg(monitor::Msg::Traces(generation, prune_core::monitor::traces::Store::system().list())));
    })
}

pub fn monitor_pick(generation: u64) -> Task<Message> {
    worker_or(
        move |send| {
            let answer = prune_core::dialogs::pick_file(&[("Installers", "*.exe;*.msi"), ("All files", "*.*")]);
            send(monitor_msg(monitor::Msg::Picked(generation, answer)));
        },
        Some(monitor_msg(monitor::Msg::Picked(generation, Err(PANICKED.into())))),
    )
}

/// Takes the "before" snapshot and starts the installer: a minute, off the UI thread.
pub fn monitor_start(monitor: prune_core::monitor::session::Monitor, generation: u64, path: String) -> Task<Message> {
    worker_or(
        move |send| send(monitor_msg(monitor::Msg::Started(generation, monitor.start(&path)))),
        Some(monitor_msg(monitor::Msg::Started(generation, Err(PANICKED.into())))),
    )
}

pub fn monitor_finish(monitor: prune_core::monitor::session::Monitor, generation: u64) -> Task<Message> {
    worker_or(
        move |send| {
            monitor.finish();
            send(monitor_msg(monitor::Msg::Acted(generation, monitor.status())));
        },
        None,
    )
}

pub fn monitor_cancel(monitor: prune_core::monitor::session::Monitor, generation: u64) -> Task<Message> {
    worker(move |send| {
        monitor.cancel();
        send(monitor_msg(monitor::Msg::Acted(generation, monitor.status())));
    })
}

pub fn monitor_delete(generation: u64, id: String) -> Task<Message> {
    worker(move |send| {
        let store = prune_core::monitor::traces::Store::system();
        store.delete(&id);
        send(monitor_msg(monitor::Msg::Traces(generation, store.list())));
    })
}

/// Saves the records to a `.prunetraces` file the person names.
pub fn monitor_export(generation: u64, id: Option<String>, file_name: String) -> Task<Message> {
    use prune_core::monitor::tracefile::{EXTENSION, build_trace_file};
    worker_or(
        move |send| {
            let answer = (|| -> Result<bool, String> {
                let store = prune_core::monitor::traces::Store::system();
                let now = prune_core::monitor::session::now_ms();
                let built = build_trace_file(&store, id.as_deref(), now, env!("CARGO_PKG_VERSION"))
                    .ok_or("That record no longer exists.")?;
                let spec = format!("*{EXTENSION}");
                let Some(path) = prune_core::dialogs::save_file(&file_name, &[("Install traces", spec.as_str())])?
                else {
                    return Ok(false);
                };
                // Compact, not indented: the import's size cap is on the text,
                // and an export should always fit back through it.
                std::fs::write(&path, built.to_string()).map_err(|e| e.to_string())?;
                Ok(true)
            })();
            send(monitor_msg(monitor::Msg::Exported(generation, answer)));
        },
        Some(monitor_msg(monitor::Msg::Exported(generation, Err(PANICKED.into())))),
    )
}

/// Reads a `.prunetraces` file the person picks and saves what passes.
pub fn monitor_import(generation: u64, programs: Vec<Program>) -> Task<Message> {
    use prune_core::monitor::tracefile::{FileError, MAX_BYTES, import_trace_file};
    worker_or(
        move |send| {
            let answer = (|| -> Result<Option<prune_core::monitor::tracefile::Imported>, FileError> {
                let other = |m: String| FileError { code: "import", message: m };
                let Some(path) =
                    prune_core::dialogs::pick_file(&[("Install traces", "*.prunetraces;*.json"), ("All files", "*.*")])
                        .map_err(other)?
                else {
                    return Ok(None);
                };
                // Checked first, so a huge file is never read to be refused.
                if std::fs::metadata(&path).is_ok_and(|m| m.len() as usize > MAX_BYTES) {
                    return Err(FileError { code: "tooLarge", message: String::new() });
                }
                let text = std::fs::read_to_string(&path).map_err(|e| other(e.to_string()))?;
                let store = prune_core::monitor::traces::Store::system();
                let now = prune_core::monitor::session::now_ms();
                import_trace_file(&text, &store, Some(&programs), now).map(Some)
            })();
            send(monitor_msg(monitor::Msg::Imported(generation, answer)));
        },
        Some(monitor_msg(monitor::Msg::Imported(
            generation,
            Err(prune_core::monitor::tracefile::FileError { code: "import", message: PANICKED.into() }),
        ))),
    )
}

fn hunter_msg(m: hunter::Msg) -> Message {
    Message::Modal(ModalMsg::Hunter(m))
}

/// The crosshair: its own window and message loop on a thread of its own,
/// reporting a drop or a cancel to the dialog.
pub fn hunt_widget(handle: crate::hunter_widget::Handle, hunt: u64, hint: String) -> Task<Message> {
    use crate::hunter_widget::{Event, run};
    worker_or(
        move |send| {
            run(&hint, &handle, &|event| {
                send(hunter_msg(match event {
                    Event::Dropped { x, y } => hunter::Msg::Dropped(hunt, x, y),
                    Event::Cancelled => hunter::Msg::WidgetCancelled(hunt),
                    Event::Failed => hunter::Msg::WidgetFailed(hunt),
                }));
            });
        },
        Some(hunter_msg(hunter::Msg::WidgetFailed(hunt))),
    )
}

/// What is at the point, once the crosshair has had time to leave the screen
/// (3.x waited 120 ms), and which installed program that is.
pub fn hunt_lookup(hunt: u64, x: i32, y: i32, programs: Vec<Program>) -> Task<Message> {
    use prune_core::programs::hunter::{Hunt, SelfInfo, hunt_at_point};
    use prune_core::programs::protection::Env;
    worker_or(
        move |send| {
            std::thread::sleep(std::time::Duration::from_millis(120));
            let hunt_answer = hunt_at_point(x, y);
            // Read only when there is a program to look for in it.
            let startup: Vec<_> = match &hunt_answer {
                Hunt::Picked(_) => prune_core::startup::read::list().into_iter().map(Into::into).collect(),
                _ => Vec::new(),
            };
            let (me, env) = (SelfInfo::current(), Env::from_env());
            let outcome = hunter::describe(hunt_answer, &programs, &startup, &me, &env);
            send(hunter_msg(hunter::Msg::Looked(hunt, outcome)));
        },
        Some(hunter_msg(hunter::Msg::Looked(hunt, hunter::Outcome::NoWindow))),
    )
}

/// One startup entry off, for Hunter. An entry for everyone needs administrator
/// rights, so it can ask Windows for them.
pub fn hunt_startup_off(hunt: u64, id: String) -> Task<Message> {
    let answer = move |id, result| hunter_msg(hunter::Msg::StartupDisabled(hunt, id, result));
    let panicked = answer(id.clone(), Err(prune_core::uninstall::elevate::Elevation::Failed(PANICKED.into())));
    worker_or(
        move |send| {
            let result = prune_core::startup::change::switch(&id, false);
            send(answer(id, result));
        },
        Some(panicked),
    )
}

pub fn end_process(hunt: u64, pid: u32, exe: String) -> Task<Message> {
    worker_or(
        move |send| {
            let result = prune_core::programs::hunter::end_hunted_process(pid, &exe);
            send(hunter_msg(hunter::Msg::Ended(hunt, result)));
        },
        Some(hunter_msg(hunter::Msg::Ended(hunt, Err(PANICKED.into())))),
    )
}

pub fn reveal(path: String) -> Task<Message> {
    worker(move |_| {
        let _ = prune_core::programs::hunter::reveal_in_explorer(&path);
    })
}

pub fn properties(hunt: u64, path: String) -> Task<Message> {
    worker_or(
        move |send| {
            let result = prune_core::programs::hunter::show_file_properties(&path);
            // The sheet takes about a second to come up: held busy till then,
            // so a second click does not open a second sheet.
            std::thread::sleep(std::time::Duration::from_millis(1200));
            send(hunter_msg(hunter::Msg::PropertiesDone(hunt, result)));
        },
        Some(hunter_msg(hunter::Msg::PropertiesDone(hunt, Err(PANICKED.into())))),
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
