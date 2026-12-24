//! The Quarantine screen in every state worth looking at, for the rendered
//! screens and the tests, reached through the app's own messages. Everything in it
//! is made up; the work the messages would start is dropped.
use std::sync::Arc;

use prune_core::removal::backups::{Backup, RestoreFailure, RestoreResult};
use prune_core::removal::model::MovedFile;
use prune_core::removal::quarantine::Manifest;
use serde_json::{Value, json};

use super::state::{Effect, Msg, Tab, Work};
use crate::app::{App, Message};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shot {
    Loading,
    Failed,
    Empty,
    Held,
    /// The first batch's question.
    AskDelete,
    AskEmpty,
    /// One batch is put back, and another could not be deleted.
    After,
    /// Every file of the long batch shows.
    Expanded,
    BackupsEmpty,
    Backups,
    BackupRestore,
    BackupDelete,
    BackupOutcome,
    HistoryEmpty,
    History,
    HistoryChosen,
    HistoryClear,
}

pub const SHOTS: [Shot; 17] = [
    Shot::Loading,
    Shot::Failed,
    Shot::Empty,
    Shot::Held,
    Shot::AskDelete,
    Shot::AskEmpty,
    Shot::After,
    Shot::Expanded,
    Shot::BackupsEmpty,
    Shot::Backups,
    Shot::BackupRestore,
    Shot::BackupDelete,
    Shot::BackupOutcome,
    Shot::HistoryEmpty,
    Shot::History,
    Shot::HistoryChosen,
    Shot::HistoryClear,
];

impl Shot {
    pub fn name(self) -> &'static str {
        match self {
            Shot::Loading => "loading",
            Shot::Failed => "failed",
            Shot::Empty => "empty",
            Shot::Held => "held",
            Shot::AskDelete => "ask-delete",
            Shot::AskEmpty => "ask-empty",
            Shot::After => "after",
            Shot::Expanded => "expanded",
            Shot::BackupsEmpty => "backups-empty",
            Shot::Backups => "backups",
            Shot::BackupRestore => "backup-restore",
            Shot::BackupDelete => "backup-delete",
            Shot::BackupOutcome => "backup-outcome",
            Shot::HistoryEmpty => "history-empty",
            Shot::History => "history",
            Shot::HistoryChosen => "history-chosen",
            Shot::HistoryClear => "history-clear",
        }
    }
}

const DAY: u64 = 86_400_000;
const START: u64 = 1_765_000_000_000;
const ROOT: &str = r"C:\Users\you\AppData\Roaming\Prune\quarantine";

fn batch(name: &str, days_ago: u64, files: Vec<(String, u64)>, measured: bool) -> Manifest {
    let total = files.iter().map(|f| f.1).sum();
    let moved = files.into_iter().map(|(path, size)| MovedFile {
        original_path: path,
        size_bytes: size,
        ..MovedFile::default()
    });
    Manifest {
        program_name: name.into(),
        created_at: Some(START - days_ago * DAY),
        batch_dir: format!(r"{ROOT}\{}_{name}", START - days_ago * DAY),
        files: moved.collect(),
        total_size_bytes: measured.then_some(total),
        ..Manifest::default()
    }
}

pub fn batches() -> Vec<Manifest> {
    let file = |path: &str, size: u64| (path.to_owned(), size);
    let shaders = (1..=1_200).map(|i| {
        let path =
            format!(r"C:\Users\you\AppData\Local\Pixelport\shadercache\pipeline\{i:05}\compiled_{}.bin", i * 7919);
        (path, 4_096 * (i % 90 + 1))
    });
    vec![
        batch(
            "Old Printer Monitor",
            0,
            vec![
                file(r"C:\Program Files (x86)\Old Printer Monitor", 184_549_376),
                file(r"C:\ProgramData\Old Printer Monitor\Logs", 1_258_291),
                file(
                    r"C:\Users\you\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Startup\Old Printer Monitor.lnk",
                    1_204,
                ),
            ],
            true,
        ),
        batch("Pixelport shader cache", 1, shaders.collect(), true),
        batch(
            "Kitchen Planner Professional Edition with a name that goes on for longer than most names do, 2024 update",
            6,
            vec![file(
                r"C:\Users\you\AppData\Local\Packages\KitchenPlannerProfessional_8wekyb3d8bbwe\LocalState\Projects and drawings from the three builders\autosave\a_single_name_without_any_place_to_break_it_that_is_wider_than_the_card_is_at_its_narrowest_and_then_some.plan",
                52_428_800,
            )],
            true,
        ),
        batch("Startup", 40, vec![file(r"C:\Users\you\Tools\sync.exe", 0)], false),
    ]
}

pub fn backups() -> Vec<Backup> {
    let backup = |kind: &str, name: &str, days: u64, size: u64, items: &[&str], count: usize| Backup {
        id: format!("{}:{days}-{name}", if kind == "registry" { "registry" } else { "task" }),
        kind: kind.into(),
        size_bytes: size,
        program_name: name.into(),
        created_at: START - days * DAY,
        item_count: count,
        items: items.iter().map(|i| (*i).to_owned()).collect(),
    };
    vec![
        backup("registry", "Old Printer Monitor", 0, 412_090_368, &["HKLM_SOFTWARE.reg", "HKCU_SOFTWARE.reg"], 3),
        backup(
            "tasks",
            "Game Launcher",
            2,
            9_216,
            &[r"\Game Launcher\Update check", r"\Game Launcher\Crash report"],
            2,
        ),
        backup(
            "registry",
            "Kitchen Planner Professional Edition with a name that goes on and on",
            31,
            398_458_880,
            &[],
            3,
        ),
    ]
}

pub fn history() -> Vec<Value> {
    let mut out = vec![
        json!({
            "id": "a1", "programName": "Old Printer Monitor", "publisher": "Example Devices Ltd.", "version": "4.2.1",
            "timestamp": START, "kind": "uninstall", "outcome": "removed", "scanMode": "moderate",
            "leftoversFound": 8, "leftoversRemoved": 7, "bytesFreed": 185_808_871u64, "destination": "quarantine",
            "tasksRemoved": 1, "restorePoint": { "created": false, "reason": "System Protection is off" },
            "registryBackup": r"C:\Users\you\AppData\Roaming\Prune\registry-backups\1765000000000-Old_Printer_Monitor",
            "quarantineBatch": format!(r"{ROOT}\1765000000000_Old_Printer_Monitor"),
        }),
        json!({ "id": "b2", "programName": "Game Launcher", "timestamp": START - DAY, "kind": "forced", "outcome": "partial" }),
        json!({ "id": "legacy-0", "programName": "A trial of something with a name that goes on for longer than most names do" }),
    ];
    out.extend((3..60).map(|i: u64| {
        json!({
            "id": format!("n{i}"), "programName": format!("Example program {i}"), "publisher": "Example Software",
            "timestamp": START - i * DAY, "kind": "uninstall", "outcome": "uninstalled",
        })
    }));
    out
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Quarantine(msg));
}

/// The number the screen gave its latest question for this tab's list.
fn asked(app: &App, tab: Tab) -> u64 {
    // Asking once more on a copy says what the last number was.
    let mut q = app.quarantine().clone();
    q.tab = tab;
    match q.opened()[..] {
        [Effect::ReadBatches(n) | Effect::ReadBackups(n) | Effect::ReadHistory(n)] => n - 1,
        _ => unreachable!("one list is read"),
    }
}

pub fn list_batches(app: &mut App, answer: Result<Vec<Manifest>, String>) {
    let n = asked(app, Tab::Quarantine);
    send(app, Msg::Batches(n, answer.map(Arc::new)));
}

pub fn list_backups(app: &mut App, rows: Vec<Backup>) {
    let n = asked(app, Tab::Backups);
    send(app, Msg::Backups(n, Ok(Arc::new(rows))));
}

pub fn list_history(app: &mut App, rows: Vec<Value>) {
    let n = asked(app, Tab::History);
    send(app, Msg::History(n, Ok(Arc::new(rows))));
}

pub fn show(app: &mut App, shot: Shot) {
    match shot {
        Shot::Loading => {}
        Shot::Failed => list_batches(app, Err("Access is denied. (os error 5)".into())),
        Shot::Empty => list_batches(app, Ok(Vec::new())),
        Shot::Held | Shot::AskDelete | Shot::AskEmpty | Shot::After | Shot::Expanded => {
            list_batches(app, Ok(batches()));
            let dirs: Vec<String> = batches().into_iter().map(|b| b.batch_dir).collect();
            match shot {
                Shot::AskDelete => send(app, Msg::AskDelete(dirs[0].clone())),
                Shot::AskEmpty => send(app, Msg::AskEmpty),
                Shot::Expanded => send(app, Msg::Expand(dirs[1].clone())),
                Shot::After => {
                    send(app, Msg::Restored(dirs[0].clone(), Ok(())));
                    send(app, Msg::Deleted(dirs[3].clone(), Err("The process cannot access the file because it is being used by another process. (os error 32)".into())));
                }
                _ => {}
            }
        }
        Shot::BackupsEmpty | Shot::Backups | Shot::BackupRestore | Shot::BackupDelete | Shot::BackupOutcome => {
            send(app, Msg::Show(Tab::Backups));
            list_backups(app, if shot == Shot::BackupsEmpty { Vec::new() } else { backups() });
            let id = |i: usize| backups()[i].id.clone();
            match shot {
                Shot::BackupRestore => send(app, Msg::AskBackup(id(0), Work::Restoring)),
                Shot::BackupDelete => send(app, Msg::AskBackup(id(1), Work::Deleting)),
                Shot::BackupOutcome => {
                    let failed = vec![RestoreFailure {
                        what: "HKLM_SOFTWARE.reg".into(),
                        reason: "Restoring it needs administrator approval, which was declined.".into(),
                        cancelled: true,
                    }];
                    let how = RestoreResult { kind: "registry".into(), restored: 2, failed, elevated: true };
                    send(app, Msg::BackupRestored(id(0), Ok(Arc::new(how))));
                }
                _ => {}
            }
        }
        Shot::HistoryEmpty | Shot::History | Shot::HistoryChosen | Shot::HistoryClear => {
            send(app, Msg::Show(Tab::History));
            list_history(app, if shot == Shot::HistoryEmpty { Vec::new() } else { history() });
            match shot {
                Shot::HistoryChosen => send(app, Msg::Select("a1".into())),
                Shot::HistoryClear => send(app, Msg::AskClear),
                _ => {}
            }
        }
    }
}
