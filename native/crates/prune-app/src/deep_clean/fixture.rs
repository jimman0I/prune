//! Deep Clean in every state worth looking at, for the rendered screens and the
//! tests: Prune's own rules with made-up sizes, never this machine's. Each state
//! is reached the way a person reaches it, through the app's own messages; the
//! work those would start is dropped, so nothing is ever scanned or cleaned.
use std::sync::Arc;

use prune_core::clean::actions::deepscan;
use prune_core::clean::engine::{Event, ExecSummary, RuleProgress, RuleResult, RuleScan, ScanSummary};
use prune_core::clean::guards::Held;
use prune_core::clean::rules::{Rule, load_builtin};
use prune_core::clean::top_files::TopFile;
use prune_core::clean::ui_memory::Memory;
use prune_core::disk::biggest::Folder;

use super::Msg;
use super::state::Listed;
use crate::app::{App, Message};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shot {
    /// The rules, and nothing measured (its first scan was stopped at once).
    Rules,
    Scanning,
    Scanned,
    /// Windows would not let the scan look into some folders.
    NeedsAdmin,
    Confirm,
    ConfirmDelete,
    Cleaning,
    CleanedToQuarantine,
    CleanedDeleted,
    /// The question before a rule that loses something.
    Warning,
    Filtered,
    /// Simple mode's short list, after a scan.
    Short,
    /// Its question, before anything moves.
    ShortConfirm,
    /// Its biggest folders, found.
    ShortFolders,
}

pub const SHOTS: [Shot; 14] = [
    Shot::Rules,
    Shot::Scanning,
    Shot::Scanned,
    Shot::NeedsAdmin,
    Shot::Confirm,
    Shot::ConfirmDelete,
    Shot::Cleaning,
    Shot::CleanedToQuarantine,
    Shot::CleanedDeleted,
    Shot::Warning,
    Shot::Filtered,
    Shot::Short,
    Shot::ShortConfirm,
    Shot::ShortFolders,
];

impl Shot {
    pub fn name(self) -> &'static str {
        match self {
            Shot::Rules => "rules",
            Shot::Scanning => "scanning",
            Shot::Scanned => "scanned",
            Shot::NeedsAdmin => "needs-admin",
            Shot::Confirm => "confirm",
            Shot::ConfirmDelete => "confirm-delete",
            Shot::Cleaning => "cleaning",
            Shot::CleanedToQuarantine => "cleaned-quarantine",
            Shot::CleanedDeleted => "cleaned-deleted",
            Shot::Warning => "warning",
            Shot::Filtered => "filtered",
            Shot::Short => "short",
            Shot::ShortConfirm => "short-confirm",
            Shot::ShortFolders => "short-folders",
        }
    }
}

const MB: u64 = 1_048_576;

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::DeepClean(msg));
}

/// Sizes from nothing to a few gigabytes, dashes, programs that are not here and,
/// where asked for, folders only an administrator can read.
fn measured(i: usize, rule: &Rule, refused: bool) -> RuleScan {
    let size = match i % 7 {
        0 => Some(1_840 * MB / (i as u64 / 7 + 1)),
        1 => Some(312 * MB / (i as u64 / 7 + 1)),
        2 => Some(0),
        3 => Some(9 * MB),
        4 => Some(48 * 1024),
        5 => None,
        _ => Some(77 * MB),
    };
    let present = !matches!(i % 9, 4 | 8);
    let folder = rule.id.replace('.', "-");
    let file = |n: u64| TopFile {
        path: format!(r"C:\Users\Alex\AppData\Local\Example\{folder}\{folder}-{n}.bin"),
        size_bytes: (n * MB).saturating_sub(i as u64 * 40_000),
    };
    RuleScan {
        id: rule.id.clone(),
        size_bytes: size.filter(|_| present),
        file_count: size.map(|s| s / 40_960),
        present,
        accessible: !(refused && i % 11 == 5),
        files: size.filter(|s| *s > 0).map(|_| (1..=6).rev().map(file).collect()),
        ..RuleScan::default()
    }
}

fn rules() -> Vec<Rule> {
    load_builtin().expect("Prune's own rules")
}

/// The rules arrive, with nothing remembered of an earlier scan.
pub fn list(app: &mut App) {
    send(app, Msg::Listed(Arc::new(Listed { rules: Ok(rules()), memory: Memory::default() })));
}

/// The first scan (number 1) runs: part of it, or all of it.
pub fn scan(app: &mut App, half: bool, refused: bool) {
    let rules = rules();
    let total = rules.len();
    let scans = rules.iter().enumerate().map(|(i, rule)| measured(i, rule, refused));
    let some = if half { 34 } else { total };
    send(app, Msg::Scanning(1, Event::Start { total }));
    for scan in scans.take(some) {
        send(app, Msg::Scanning(1, Event::Scanned(Box::new(scan))));
    }
    if half {
        let walk = deepscan::Progress { entries: 48_210, ..Default::default() };
        let progress = Event::Progress { id: rules[some].id.clone(), progress: RuleProgress::Walk(walk) };
        send(app, Msg::Scanning(1, progress));
        return;
    }
    send(app, Msg::Scanning(1, Event::ScanDone(ScanSummary { aborted: false, total, scanned: total })));
}

/// The clean after it (number 2) of `ticked` runs: part of it, or all of it.
pub fn clean(app: &mut App, ticked: &[(String, u64)], half: bool, delete: bool) {
    send(app, Msg::Cleaning(2, Event::Start { total: ticked.len() }));
    let results: Vec<RuleResult> = ticked
        .iter()
        .enumerate()
        .map(|(i, (id, bytes))| RuleResult {
            id: id.clone(),
            freed_bytes: if delete { *bytes } else { 0 },
            moved_bytes: if delete { 0 } else { *bytes },
            quarantine_batch: (!delete && *bytes > 0).then(|| format!(r"C:\made-up\quarantine\{i}")),
            skipped: (i == 1)
                .then(|| Held { path: r"C:\Users\Alex\AppData\Local\Example\LOCK".into(), reason: "in use".into() })
                .into_iter()
                .collect(),
            ..RuleResult::default()
        })
        .collect();
    let some = if half { results.len() / 2 } else { results.len() };
    for one in results.iter().take(some) {
        let event = Event::Cleaned { name: None, category: None, result: Box::new(one.clone()) };
        send(app, Msg::Cleaning(2, event));
    }
    if !half {
        let done = ExecSummary { results, ..ExecSummary::default() };
        send(app, Msg::Cleaning(2, Event::CleanDone(done)));
    }
}

/// Takes the open screen to `shot`.
pub fn show(app: &mut App, shot: Shot) {
    if matches!(shot, Shot::Short | Shot::ShortConfirm | Shot::ShortFolders) {
        let simple = crate::settings::Msg::Set("interfaceMode", "simple".into());
        let _ = app.update(Message::Settings(simple));
    }
    list(app);
    if shot == Shot::Rules {
        send(app, Msg::StopScan);
        return;
    }
    scan(app, shot == Shot::Scanning, shot == Shot::NeedsAdmin);
    match shot {
        Shot::Rules | Shot::Scanning | Shot::Scanned | Shot::NeedsAdmin => return,
        Shot::Warning => {
            let known = &app.deep_clean().selected;
            let risky = app
                .deep_clean()
                .rows()
                .find(|r| r.rule.risky && !r.rule.confirm_every_time && r.present() && !known.contains(&r.rule.id));
            if let Some(id) = risky.map(|r| r.rule.id.clone()) {
                send(app, Msg::Toggle(id));
            }
            return;
        }
        Shot::Filtered => return send(app, Msg::Filter("cache".into())),
        Shot::Short => return,
        Shot::ShortConfirm => return send(app, Msg::AskRecommended),
        Shot::ShortFolders => {
            send(app, Msg::FindBiggest);
            let folder = |path: &str, mb: u64| Folder { path: path.into(), size: mb * MB };
            let found = vec![
                folder(r"C:\Games\Starforge", 95_232),
                folder(r"C:\Program Files (x86)\Steam", 61_440),
                folder(r"C:\Windows", 31_744),
                folder(r"C:\Users\Alex\Videos", 12_288),
                folder(r"C:\Users\Alex\Downloads", 7_168),
                folder(r"C:\Program Files\Example Studio", 4_096),
                folder(r"C:\Users\Alex\AppData\Local\Example", 3_072),
                folder(r"C:\Users\Alex\Pictures", 2_048),
                folder(r"C:\ProgramData\Example", 900),
                folder(r"C:\Users\Alex\Documents", 512),
            ];
            // The made-up one is the first look.
            return send(app, Msg::BiggestFound(1, Ok(found)));
        }
        _ => {}
    }
    send(app, Msg::Ask);
    let delete = matches!(shot, Shot::ConfirmDelete | Shot::CleanedDeleted);
    if delete {
        send(app, Msg::DeleteNow(true));
    }
    if matches!(shot, Shot::Confirm | Shot::ConfirmDelete) {
        return;
    }
    let ticked: Vec<(String, u64)> = {
        let s = app.deep_clean();
        s.rows()
            .filter(|r| s.selected.contains(&r.rule.id))
            .map(|r| (r.rule.id.clone(), r.size().unwrap_or(0)))
            .collect()
    };
    send(app, Msg::Clean);
    clean(app, &ticked, shot == Shot::Cleaning, delete);
}
