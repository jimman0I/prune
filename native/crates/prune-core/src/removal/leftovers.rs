//! Removing an uninstall's leftovers to the chosen destination (3.x
//! `removeLeftovers` + `removeFilesAndKeys` + `POST /api/quarantine/remove`).
//!
//! Three destinations: Prune's Quarantine (the default), the Recycle Bin, or
//! permanently. The choice is about FILES. A registry key has no Recycle Bin,
//! so whichever is picked, keys go through Quarantine (exported to a `.reg`
//! file, then deleted) and can still be put back; scheduled tasks always go
//! through the task backup. Reports rather than fails: one locked file is a
//! partial success with a name attached.
use std::io;
use std::path::Path;

use serde::Serialize;

use super::limits::{LimitsOutcome, enforce};
use super::model::{Counts, Destination, FailedFile, MovedFile, RegistryTarget, RemovalRequest, TaskRef};
use super::permanent::{Candidate, remove_permanently};
use super::quarantine::{QuarantineOptions, Store, schedule_delete_on_reboot};
use super::recycle::{RecycleOutcome, send_to_recycle_bin};
use super::tally::{removal_counts, tally_path};
use super::tasks::{TaskRemoval, remove_scheduled_tasks};
use crate::programs::model::Program;
use crate::programs::protection::{
    Env, build_footprints, canonical, footprint_refusal, os_component_refusal, permanent_deletion_refusal,
};
use crate::uninstall::model::RestorePointResult;
use crate::uninstall::options::UninstallOptions;

/// Everything outside the request the removal reaches for; the app's real
/// ones are in `remove_leftovers`, a test hands in its own.
pub struct RemovalEnv<'a> {
    pub store: Store,
    pub env: Env,
    pub restore_point: &'a dyn Fn(&str) -> RestorePointResult,
    pub recycle: &'a dyn Fn(&[String]) -> RecycleOutcome,
    pub remove_tasks: &'a dyn Fn(&str, &[TaskRef]) -> TaskRemoval,
    pub schedule: fn(&str) -> io::Result<()>,
    pub now_ms: u64,
}

/// 3.x's route response: the batch's fields for Quarantine (the plain
/// object for the other two), then where the files went, the tasks, the
/// restore point, and what the Quarantine limits did afterward.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RemovalOutcome {
    pub program_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub created_at: Option<u64>,
    /// The Quarantine batch, which for the other two destinations exists
    /// only when registry keys were sent.
    pub batch_dir: Option<String>,
    pub files: Vec<MovedFile>,
    pub failed_files: Vec<FailedFile>,
    pub scheduled_for_reboot: Vec<String>,
    pub registry_keys: Vec<RegistryTarget>,
    pub failed_registry_keys: Vec<RegistryTarget>,
    pub reg_files: Vec<String>,
    pub total_size_bytes: u64,
    #[serde(flatten)]
    pub counts: Counts,
    pub destination: Destination,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scheduled_tasks: Option<TaskRemoval>,
    pub restore_point: RestorePointResult,
    pub limits: LimitsOutcome,
}

/// Why this path must not be removed, whatever the destination: the same
/// protections the scan applies, applied again because this is the last
/// step before the disk. Checked as written and in its full long form, so a
/// short name (`C:\PROGRA~1`) is refused like the folder it names.
fn refusal(path: &str, env: &Env, footprints: &[crate::programs::protection::Footprint]) -> Option<String> {
    let check = |p: &str| {
        permanent_deletion_refusal(p, env)
            .or_else(|| os_component_refusal(p, env))
            .map(str::to_owned)
            .or_else(|| footprint_refusal(p, footprints, false))
    };
    check(path).or_else(|| check(&canonical(path)))
}

pub fn remove_leftovers_with(
    req: &RemovalRequest,
    opts: &UninstallOptions,
    installed: &[Program],
    renv: &RemovalEnv<'_>,
) -> RemovalOutcome {
    let name = req.program_name.as_str();
    // A System Restore point first, on by default, whatever the destination.
    let restore_point = if opts.restore_point_before_removal {
        (renv.restore_point)(&format!("Prune: forced removal of {name}"))
    } else {
        RestorePointResult { created: false, reason: Some("turned off in Settings".into()) }
    };

    let footprints = build_footprints(installed, &renv.env);
    let mut refused = Vec::new();
    let mut allowed = Vec::new();
    for path in &req.files {
        // Something already gone is nothing to refuse; the removal skips it.
        if !Path::new(path).exists() {
            allowed.push(path.clone());
            continue;
        }
        match refusal(path, &renv.env, &footprints) {
            Some(reason) => refused.push(FailedFile { path: path.clone(), reason }),
            None => allowed.push(path.clone()),
        }
    }

    let mut out = if req.destination == Destination::Quarantine {
        let m = renv.store.quarantine_and_delete(
            name,
            &allowed,
            &req.registry_keys,
            &QuarantineOptions { delete_locked_on_restart: opts.delete_locked_on_restart, schedule: renv.schedule },
        );
        let mut failed_files = refused;
        failed_files.extend(m.failed_files);
        RemovalOutcome {
            program_name: m.program_name,
            created_at: m.created_at,
            batch_dir: Some(m.batch_dir),
            total_size_bytes: m.total_size_bytes.unwrap_or_else(|| m.files.iter().map(|f| f.size_bytes).sum()),
            counts: m.counts.unwrap_or_else(|| removal_counts(&m.files, &m.registry_keys)),
            files: m.files,
            failed_files,
            scheduled_for_reboot: m.scheduled_for_reboot,
            registry_keys: m.registry_keys,
            failed_registry_keys: m.failed_registry_keys,
            reg_files: m.reg_files,
            destination: Destination::Quarantine,
            scheduled_tasks: None,
            restore_point: restore_point.clone(),
            limits: LimitsOutcome::default(),
        }
    } else {
        remove_elsewhere(req, opts, allowed, refused, renv, restore_point.clone())
    };

    // Independent of the destination: a task has no Recycle Bin, so its
    // definition is always saved first. A failure here never undoes the
    // files and keys.
    if !req.scheduled_tasks.is_empty() {
        let tasks: Vec<TaskRef> = req.scheduled_tasks.iter().take(500).cloned().collect();
        out.scheduled_tasks = Some((renv.remove_tasks)(name, &tasks));
    }
    // The moment the quarantine grows is the moment it can pass what the
    // user allowed it to hold, so the limits are applied here and reported:
    // something kept may have just gone as a consequence of this removal.
    out.limits = enforce(&renv.store, opts, renv.now_ms);
    out
}

fn remove_elsewhere(
    req: &RemovalRequest,
    opts: &UninstallOptions,
    allowed: Vec<String>,
    refused: Vec<FailedFile>,
    renv: &RemovalEnv<'_>,
    restore_point: RestorePointResult,
) -> RemovalOutcome {
    let mut failed_files = refused;
    // Sized only after the guards: sizing C:\Windows on the way to refusing
    // it would take minutes.
    let candidates: Vec<Candidate> = allowed
        .into_iter()
        .filter(|p| Path::new(p).exists())
        .map(|path| {
            let t = tally_path(&path).unwrap_or_default();
            Candidate { size_bytes: t.bytes, is_directory: t.is_directory, file_count: t.files.max(1), path }
        })
        .collect();
    let entry = |path: &str| {
        let c = candidates.iter().find(|c| c.path == path);
        MovedFile {
            original_path: path.to_owned(),
            quarantined_path: String::new(),
            size_bytes: c.map_or(0, |c| c.size_bytes),
            is_directory: c.is_some_and(|c| c.is_directory),
            file_count: Some(c.map_or(1, |c| c.file_count)),
        }
    };

    let mut removed = Vec::new();
    if req.destination == Destination::Recycle {
        if !candidates.is_empty() {
            let paths: Vec<String> = candidates.iter().map(|c| c.path.clone()).collect();
            let r = (renv.recycle)(&paths);
            removed.extend(r.recycled.iter().map(|p| entry(p)));
            for path in &r.failed {
                let reason = match &r.error {
                    Some(e) => format!("could not be recycled: {e}"),
                    None => "could not be recycled".to_owned(),
                };
                failed_files.push(FailedFile { path: path.clone(), reason });
            }
            // A path the Recycle Bin put in neither list was not removed,
            // whatever else is true: never counted as gone without a yes.
            for path in &paths {
                if !r.recycled.contains(path) && !r.failed.contains(path) {
                    failed_files.push(FailedFile {
                        path: path.clone(),
                        reason: "It was not moved to the Recycle Bin, and Windows did not say why.".into(),
                    });
                }
            }
        }
    } else {
        let (gone, failed) = remove_permanently(&candidates, opts.overwrite_passes);
        removed.extend(gone.iter().map(|g| entry(&g.original_path)));
        failed_files.extend(failed);
        // Gone for good, so the space is back. Only this destination counts:
        // Quarantine and the Recycle Bin still hold it.
        crate::stats::record_freed_in(&renv.store.stats, removed.iter().map(|f| f.size_bytes).sum(), renv.now_ms);
    }

    let mut registry = (Vec::new(), Vec::new(), None, Vec::new());
    if !req.registry_keys.is_empty() {
        let m = renv.store.quarantine_and_delete(
            &req.program_name,
            &[],
            &req.registry_keys,
            &QuarantineOptions { delete_locked_on_restart: false, schedule: renv.schedule },
        );
        registry = (m.registry_keys, m.failed_registry_keys, Some(m.batch_dir), m.reg_files);
    }
    let (registry_keys, failed_registry_keys, batch_dir, reg_files) = registry;
    RemovalOutcome {
        program_name: req.program_name.clone(),
        created_at: None,
        batch_dir,
        total_size_bytes: removed.iter().map(|f| f.size_bytes).sum(),
        counts: removal_counts(&removed, &registry_keys),
        files: removed,
        failed_files,
        scheduled_for_reboot: Vec::new(),
        registry_keys,
        failed_registry_keys,
        reg_files,
        destination: req.destination,
        scheduled_tasks: None,
        restore_point,
        limits: LimitsOutcome::default(),
    }
}

fn now_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

/// With the app's own Quarantine, Recycle Bin, Task Scheduler and restore
/// points.
pub fn remove_leftovers(req: &RemovalRequest, opts: &UninstallOptions, installed: &[Program]) -> RemovalOutcome {
    remove_leftovers_with(
        req,
        opts,
        installed,
        &RemovalEnv {
            store: Store::system(),
            env: Env::from_env(),
            restore_point: &crate::uninstall::restore_point::try_create,
            recycle: &send_to_recycle_bin,
            remove_tasks: &remove_scheduled_tasks,
            schedule: schedule_delete_on_reboot,
            now_ms: now_ms(),
        },
    )
}
