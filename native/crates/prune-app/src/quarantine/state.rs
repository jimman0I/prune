//! What the Quarantine screen knows and what each press on it does. Pure: the
//! reading and the removing are asked for as [`Effect`]s.
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use prune_core::removal::backups::{Backup, RestoreResult};
use prune_core::removal::quarantine::Manifest;
use serde_json::Value;

/// How long a question that cannot be undone stands before its button answers: a
/// double click on "Delete permanently" would otherwise be the answer as well.
pub const ARM_DELAY_MS: u64 = 500;
/// Files of a batch shown until all are asked for.
pub const FILES_COLLAPSED: usize = 5;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Quarantine,
    Backups,
    History,
}

impl Tab {
    pub const ALL: [Tab; 3] = [Tab::Quarantine, Tab::Backups, Tab::History];
}

/// A list read from the disk, and read again after each change. What was read
/// before stays until the new answer; an answer to an older question is dropped.
#[derive(Debug, Clone)]
pub struct List<T> {
    asked: u64,
    got: Option<Result<Arc<Vec<T>>, String>>,
}

impl<T> Default for List<T> {
    fn default() -> Self {
        List { asked: 0, got: None }
    }
}

impl<T: Clone> List<T> {
    pub fn loading(&self) -> bool {
        self.got.is_none()
    }

    pub fn error(&self) -> Option<&str> {
        self.got.as_ref()?.as_ref().err().map(String::as_str)
    }

    pub fn rows(&self) -> &[T] {
        self.got.as_ref().and_then(|r| r.as_ref().ok()).map_or(&[], |rows| rows.as_slice())
    }

    fn ask(&mut self) -> u64 {
        self.asked += 1;
        self.asked
    }

    fn answer(&mut self, number: u64, answer: Result<Arc<Vec<T>>, String>) {
        if number == self.asked {
            self.got = Some(answer);
        }
    }

    /// Out of the list at once, before it is read again.
    fn drop_where(&mut self, gone: impl Fn(&T) -> bool) {
        if let Some(Ok(rows)) = &mut self.got {
            Arc::make_mut(rows).retain(|row| !gone(row));
        }
    }
}

/// What the person is asked before it is done.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Question {
    /// Delete this batch for good.
    Delete(String),
    Empty,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Asking {
    pub what: Question,
    pub armed: bool,
    turn: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Work {
    Restoring,
    Deleting,
}

/// How a backup was put back, and whose it was.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Outcome {
    pub name: String,
    pub result: RestoreResult,
}

#[derive(Debug, Clone, Default)]
pub struct Quarantine {
    pub tab: Tab,
    pub batches: List<Manifest>,
    pub backups: List<Backup>,
    pub history: List<Value>,

    pub asking: Option<Asking>,
    turn: u64,
    /// By batch folder.
    pub busy: BTreeMap<String, Work>,
    pub emptying: bool,
    /// The batches whose files are all shown.
    pub expanded: BTreeSet<String>,
    /// The program whose files came back last.
    pub restored: Option<String>,
    pub error: Option<String>,

    pub backup_asking: Option<(String, Work)>,
    pub backup_busy: Option<(String, Work)>,
    pub outcome: Option<Outcome>,
    pub backup_error: Option<String>,

    /// The history entry whose details show.
    pub selected: Option<String>,
    pub asking_clear: bool,
    pub clearing: bool,

    pub scrolled: f32,
}

#[derive(Debug, Clone)]
pub enum Msg {
    Show(Tab),
    Batches(u64, Result<Arc<Vec<Manifest>>, String>),
    Backups(u64, Result<Arc<Vec<Backup>>, String>),
    History(u64, Result<Arc<Vec<Value>>, String>),
    /// Something changed what is kept: another screen's Undo, an uninstall.
    Refresh,

    AskDelete(String),
    AskEmpty,
    Cancel,
    Arm(u64),
    /// Yes to the question.
    Confirm,
    Restore(String),
    Restored(String, Result<(), String>),
    Deleted(String, Result<(), String>),
    Emptied(Result<(), String>),
    Expand(String),

    AskBackup(String, Work),
    CancelBackup,
    ConfirmBackup,
    BackupRestored(String, Result<Arc<RestoreResult>, String>),
    BackupDeleted(String, Result<(), String>),

    Select(String),
    AskClear,
    CancelClear,
    Clear,
    Cleared,

    Scrolled(f32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    ReadBatches(u64),
    ReadBackups(u64),
    ReadHistory(u64),
    ArmLater(u64),
    ToTop,
    Restore(String),
    Delete(String),
    Empty,
    RestoreBackup(String),
    DeleteBackup(String),
    ClearHistory,
    /// Files are back where they were: the other screens count them again.
    CameBack(String),
    /// So are registry keys or scheduled tasks.
    BackupCameBack,
}

pub fn entry_id(entry: &Value) -> &str {
    entry.get("id").and_then(Value::as_str).unwrap_or_default()
}

impl Quarantine {
    /// Made-up batches, for a look at the screen before it is added.
    pub fn preview() -> Self {
        let mut s = Quarantine::default();
        if let Some(Effect::ReadBatches(number)) = s.opened().first() {
            let _ = s.update(Msg::Batches(*number, Ok(Arc::new(super::fixture::batches()))));
        }
        s
    }

    pub fn opened(&mut self) -> Vec<Effect> {
        self.read()
    }

    /// A question left standing is not one to come back to.
    pub fn left(&mut self) {
        self.asking = None;
        self.backup_asking = None;
        self.asking_clear = false;
    }

    /// The list that shows, read again.
    fn read(&mut self) -> Vec<Effect> {
        vec![match self.tab {
            Tab::Quarantine => Effect::ReadBatches(self.batches.ask()),
            Tab::Backups => Effect::ReadBackups(self.backups.ask()),
            Tab::History => Effect::ReadHistory(self.history.ask()),
        }]
    }

    pub fn selected_entry(&self) -> Option<&Value> {
        let id = self.selected.as_deref()?;
        self.history.rows().iter().find(|e| entry_id(e) == id)
    }

    pub fn asks_delete(&self, dir: &str) -> bool {
        matches!(&self.asking, Some(Asking { what: Question::Delete(d), .. }) if d == dir)
    }

    pub fn asks_empty(&self) -> bool {
        matches!(&self.asking, Some(Asking { what: Question::Empty, .. }))
    }

    pub fn armed(&self) -> bool {
        self.asking.as_ref().is_some_and(|a| a.armed)
    }

    /// Emptying takes every batch, so it waits for the ones being worked on, and
    /// they wait for it.
    pub fn can_empty(&self) -> bool {
        !self.batches.rows().is_empty() && !self.emptying && self.busy.is_empty()
    }

    pub fn is_free(&self, dir: &str) -> bool {
        !self.emptying && !self.busy.contains_key(dir)
    }

    fn ask(&mut self, what: Question) -> Vec<Effect> {
        self.turn += 1;
        self.asking = Some(Asking { what, armed: false, turn: self.turn });
        vec![Effect::ArmLater(self.turn)]
    }

    fn starts(&mut self) {
        self.error = None;
        self.restored = None;
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Show(tab) => {
                if tab == self.tab {
                    return Vec::new();
                }
                self.left();
                self.tab = tab;
                self.scrolled = 0.0;
                let mut effects = self.read();
                effects.push(Effect::ToTop);
                return effects;
            }
            Msg::Refresh => return self.read(),
            Msg::Batches(n, answer) => {
                self.batches.answer(n, answer);
                // A batch that went some other way takes its question with it.
                if let Some(Asking { what: Question::Delete(dir), .. }) = &self.asking
                    && !self.batches.rows().iter().any(|b| &b.batch_dir == dir)
                {
                    self.asking = None;
                }
                if self.asks_empty() && self.batches.rows().is_empty() {
                    self.asking = None;
                }
            }
            Msg::Backups(n, answer) => self.backups.answer(n, answer),
            Msg::History(n, answer) => self.history.answer(n, answer),

            Msg::AskDelete(dir) if self.is_free(&dir) => return self.ask(Question::Delete(dir)),
            Msg::AskEmpty if self.can_empty() => return self.ask(Question::Empty),
            Msg::Cancel => self.asking = None,
            Msg::Arm(turn) => {
                if let Some(asking) = self.asking.as_mut().filter(|a| a.turn == turn) {
                    asking.armed = true;
                }
            }
            Msg::Confirm => {
                let Some(asking) = self.asking.clone() else { return Vec::new() };
                if !asking.armed {
                    // Too early to have been read: the wait begins again.
                    return self.ask(asking.what);
                }
                match asking.what {
                    Question::Delete(dir) if self.is_free(&dir) => {
                        self.starts();
                        self.busy.insert(dir.clone(), Work::Deleting);
                        return vec![Effect::Delete(dir)];
                    }
                    Question::Empty if self.can_empty() => {
                        self.starts();
                        self.emptying = true;
                        return vec![Effect::Empty];
                    }
                    _ => {}
                }
            }
            Msg::Restore(dir) if self.is_free(&dir) => {
                self.starts();
                if self.asks_delete(&dir) {
                    self.asking = None;
                }
                self.busy.insert(dir.clone(), Work::Restoring);
                return vec![Effect::Restore(dir)];
            }
            Msg::Restored(dir, answer) => {
                self.busy.remove(&dir);
                match answer {
                    Ok(()) => {
                        let name = self.batches.rows().iter().find(|b| b.batch_dir == dir);
                        self.restored = name.map(|b| b.program_name.clone());
                        self.batches.drop_where(|b| b.batch_dir == dir);
                        let mut effects = vec![Effect::CameBack(dir)];
                        effects.extend(self.read_batches());
                        return effects;
                    }
                    Err(why) => self.error = Some(why),
                }
                return self.read_batches();
            }
            Msg::Deleted(dir, answer) => {
                self.busy.remove(&dir);
                if self.asks_delete(&dir) {
                    self.asking = None;
                }
                match answer {
                    Ok(()) => self.batches.drop_where(|b| b.batch_dir == dir),
                    Err(why) => self.error = Some(why),
                }
                return self.read_batches();
            }
            Msg::Emptied(answer) => {
                self.emptying = false;
                self.asking = None;
                self.error = answer.err();
                if self.error.is_none() {
                    self.batches.drop_where(|_| true);
                }
                return self.read_batches();
            }
            Msg::Expand(dir) => {
                if !self.expanded.remove(&dir) {
                    self.expanded.insert(dir);
                }
            }

            Msg::AskBackup(id, what) if self.backup_busy.is_none() => self.backup_asking = Some((id, what)),
            Msg::CancelBackup => self.backup_asking = None,
            Msg::ConfirmBackup if self.backup_busy.is_none() => {
                let Some((id, what)) = self.backup_asking.take() else { return Vec::new() };
                self.backup_error = None;
                self.outcome = None;
                self.backup_busy = Some((id.clone(), what));
                return vec![match what {
                    Work::Restoring => Effect::RestoreBackup(id),
                    Work::Deleting => Effect::DeleteBackup(id),
                }];
            }
            Msg::BackupRestored(id, answer) => {
                self.backup_busy = None;
                let mut effects = Vec::new();
                match answer {
                    Ok(result) => {
                        let name = self.backups.rows().iter().find(|b| b.id == id);
                        let name = name.map(|b| b.program_name.clone()).unwrap_or_default();
                        if result.restored > 0 {
                            effects.push(Effect::BackupCameBack);
                        }
                        self.outcome = Some(Outcome { name, result: result.as_ref().clone() });
                        // It says so at the top of the page.
                        effects.push(Effect::ToTop);
                    }
                    Err(why) => {
                        self.backup_error = Some(why);
                        effects.push(Effect::ToTop);
                    }
                }
                effects.push(Effect::ReadBackups(self.backups.ask()));
                return effects;
            }
            Msg::BackupDeleted(id, answer) => {
                self.backup_busy = None;
                match answer {
                    Ok(()) => self.backups.drop_where(|b| b.id == id),
                    Err(why) => self.backup_error = Some(why),
                }
                return vec![Effect::ReadBackups(self.backups.ask())];
            }

            Msg::Select(id) => self.selected = Some(id),
            Msg::AskClear if !self.history.rows().is_empty() => self.asking_clear = true,
            Msg::CancelClear => self.asking_clear = false,
            Msg::Clear if self.asking_clear && !self.clearing => {
                self.clearing = true;
                return vec![Effect::ClearHistory];
            }
            Msg::Cleared => {
                self.clearing = false;
                self.asking_clear = false;
                self.selected = None;
                return vec![Effect::ReadHistory(self.history.ask())];
            }

            Msg::Scrolled(y) => self.scrolled = y,
            // Asked for while something else is being done.
            Msg::AskDelete(_)
            | Msg::AskEmpty
            | Msg::Restore(_)
            | Msg::AskBackup(..)
            | Msg::ConfirmBackup
            | Msg::AskClear
            | Msg::Clear => {}
        }
        Vec::new()
    }

    fn read_batches(&mut self) -> Vec<Effect> {
        vec![Effect::ReadBatches(self.batches.ask())]
    }
}
