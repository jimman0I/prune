//! What an uninstall reports while it runs, as 3.x's `/uninstall` stream
//! named it. Later tasks add the uninstaller's own events.
use serde::{Deserialize, Serialize};

pub use crate::removal::backups::BackupResult;

/// Which before-uninstall step is starting (3.x's `preUninstall` event).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PreStep {
    RestorePoint,
    RegistryBackup,
}

/// `{ created, reason? }`, never a failure: Windows allows one restore point
/// a day and only with administrator rights, so not getting one is ordinary.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct RestorePointResult {
    pub created: bool,
    #[serde(skip_serializing_if = "Option::is_none", default)]
    pub reason: Option<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UninstallEvent {
    PreUninstall(PreStep),
    RestorePoint(RestorePointResult),
    RegistryBackup(BackupResult),
    /// The command about to run, as resolved (made silent where possible).
    Running {
        command: String,
    },
    /// The uninstaller's process ended. The code is shown, never trusted:
    /// uninstallers report success when they were not, and the reverse.
    Exited {
        code: Option<i32>,
        stderr: Option<String>,
    },
    /// The registry was read again afterward: is the entry still there
    /// (`None` when that read itself failed).
    Done {
        code: Option<i32>,
        still_installed: Option<bool>,
    },
    /// The wizard automation pressed something, or handed the wizard back.
    Wizard(crate::uninstall::wizard::WizardEvent),
    /// Something went wrong after the uninstall started, or a step before
    /// it said stop. Nothing follows it.
    Error(String),
}
