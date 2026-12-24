//! The kinds of step a Deep Clean rule is made of, one module each (3.x
//! `lib/cleanerActions/`), and what they share.
use std::io;

use super::guards::Held;
use super::path_guard::PathGuard;
use crate::removal::model::{FailedFile, MovedFile};
use crate::removal::permanent::{Candidate, remove_permanently};
use crate::removal::quarantine::{Store, schedule_delete_on_reboot};
use crate::removal::recycle::{RecycleOutcome, send_to_recycle_bin};

pub mod delete;
pub mod shell;
pub mod winreg;

/// What one action did when it ran.
///
/// **Freed and moved are two numbers on purpose.** `freed_bytes` is space that is
/// back on the drive (something was deleted, or a database was compacted in
/// place); `moved_bytes` is what left its folder but still exists, in Quarantine
/// or the Recycle Bin, and comes back as free space only when that is emptied.
/// Summing them into one "freed" figure once told someone 15.7 GB was free while
/// the drive had not changed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActionResult {
    pub freed_bytes: u64,
    pub moved_bytes: u64,
    /// Everything held back or failed, each with its reason.
    pub skipped: Vec<Held>,
    /// Locked files handed to Windows to delete at the next restart: not
    /// skipped (they will go) and not freed (they have not yet).
    pub scheduled_for_restart: Vec<String>,
    pub recycled: bool,
    /// The Quarantine batch the files went into, when they did.
    pub quarantine_batch: Option<String>,
    /// Registry keys and values removed (a registry action only).
    pub registry_keys_removed: u64,
    /// A command was run (a shell action only), and how it failed if it did.
    pub ran_command: bool,
    pub error: Option<String>,
}

/// Why opening a file for writing failed, in the two ways that mean "another
/// program has it" and the rest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lock {
    /// A sharing or lock violation: another program has the file open (`EBUSY`).
    Busy,
    /// Access denied (`EPERM`): also what an open file or a read-only one says.
    Denied,
    /// Anything else (a gone file, a failing drive): never worth scheduling a delete for.
    Other,
}

impl Lock {
    /// The codes 3.x hands to Windows to delete at the next boot.
    pub fn is_lock_like(self) -> bool {
        matches!(self, Lock::Busy | Lock::Denied)
    }
}

/// What a permanent removal reports: what went, and what could not.
pub type Removed = (Vec<MovedFile>, Vec<FailedFile>);

/// Whether `path` can be opened for reading and writing right now: Windows
/// enforces exclusive locks for a file another process has open, so this doubles
/// as a real "is this file free to move" check. `None` means free.
fn real_lock(path: &str) -> Option<Lock> {
    match std::fs::OpenOptions::new().read(true).write(true).open(path) {
        Ok(_) => None,
        Err(e) => Some(match e.raw_os_error() {
            // ERROR_SHARING_VIOLATION, ERROR_LOCK_VIOLATION.
            Some(32 | 33) => Lock::Busy,
            // ERROR_ACCESS_DENIED.
            Some(5) => Lock::Denied,
            _ => Lock::Other,
        }),
    }
}

fn real_schedule(path: &str) -> io::Result<()> {
    schedule_delete_on_reboot(path)
}

fn real_recycle(paths: &[String]) -> RecycleOutcome {
    send_to_recycle_bin(paths)
}

fn real_remove(candidates: &[Candidate], passes: u32) -> Removed {
    remove_permanently(candidates, passes)
}

/// The things an action does to the machine, behind names a test can replace:
/// the lock probe, the "delete at restart" registry write, the Recycle Bin and
/// the permanent remover. A test never schedules a real deletion, writes the real
/// registry or fills the real Recycle Bin; the defaults use the real ones, which
/// 2b's own tests cover.
pub struct Hooks<'a> {
    pub store: &'a Store,
    pub lock: &'a dyn Fn(&str) -> Option<Lock>,
    pub schedule: &'a dyn Fn(&str) -> io::Result<()>,
    pub recycle: &'a dyn Fn(&[String]) -> RecycleOutcome,
    pub remove: &'a dyn Fn(&[Candidate], u32) -> Removed,
    /// What may never be deleted outright (`deleteRefusal`).
    pub delete_guard: PathGuard,
}

impl<'a> Hooks<'a> {
    pub fn new(store: &'a Store) -> Hooks<'a> {
        Hooks {
            store,
            lock: &real_lock,
            schedule: &real_schedule,
            recycle: &real_recycle,
            remove: &real_remove,
            delete_guard: PathGuard::from_env().without_windows_and_program_files(),
        }
    }
}
