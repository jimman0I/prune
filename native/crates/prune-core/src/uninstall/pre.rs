//! What runs before a program's own uninstaller (`preUninstall.runPreUninstall`):
//! a System Restore point and a full registry backup, each off unless
//! turned on in Settings > Uninstall.
//!
//! They fail differently on purpose. A restore point fails routinely (one a
//! day, administrator rights), so the uninstall goes ahead without one and
//! says why. A registry backup is what the person asked to have before
//! anything changes, so when it cannot be made the uninstall does not run.
use super::model::{PreStep, RestorePointResult, UninstallEvent};
use super::options::UninstallOptions;
use crate::removal::backups::BackupResult;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreOutcome {
    pub proceed: bool,
    pub reason: Option<String>,
}

pub fn run_pre_uninstall_with(
    program_name: &str,
    opts: &UninstallOptions,
    on_event: &dyn Fn(UninstallEvent),
    restore_point: &dyn Fn(&str) -> RestorePointResult,
    registry_backup: &dyn Fn(&str) -> BackupResult,
) -> PreOutcome {
    if opts.restore_point_before_uninstall {
        on_event(UninstallEvent::PreUninstall(PreStep::RestorePoint));
        on_event(UninstallEvent::RestorePoint(restore_point(&format!("Prune: before uninstalling {program_name}"))));
    }
    if opts.registry_backup_before_uninstall {
        on_event(UninstallEvent::PreUninstall(PreStep::RegistryBackup));
        let backup = registry_backup(program_name);
        let failed = !backup.ok;
        let why = backup.error.clone().unwrap_or_else(|| "no reason given".to_owned());
        on_event(UninstallEvent::RegistryBackup(backup));
        if failed {
            return PreOutcome {
                proceed: false,
                reason: Some(format!("The registry backup failed, so the uninstall did not run: {why}")),
            };
        }
    }
    PreOutcome { proceed: true, reason: None }
}

/// The same, with Windows' own restore point and the app's backup folder.
pub fn run_pre_uninstall(program_name: &str, opts: &UninstallOptions, on_event: &dyn Fn(UninstallEvent)) -> PreOutcome {
    run_pre_uninstall_with(
        program_name,
        opts,
        on_event,
        &super::restore_point::try_create,
        &crate::removal::backups::create_registry_backup,
    )
}
