//! Windows' own tools, started by name from a fixed list (3.x
//! `services/windowsTools.js`): repair, look, manage. Nothing here takes a path
//! or an argument from anywhere else, and a tool this Windows does not have is
//! not offered.
//!
//! 3.x started them through a PowerShell host; the shell is asked directly here.
use std::path::Path;

use crate::system::{launch, system_directory, system_program};
use crate::uninstall::elevate::{ElevatedRequest, Elevation, run as elevated};
use crate::winreg::{Key, Root};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Start {
    /// Opened as a double-click would. Windows asks where the tool wants rights.
    Open(&'static str),
    /// In a command window of its own, as an administrator.
    Console,
    /// Run with no window, and its answer read.
    Capture(&'static str),
    /// An address Windows opens with one of its own apps.
    Address(&'static str),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Tool {
    pub id: &'static str,
    pub group: &'static str,
    pub start: Start,
    /// Under System32.
    file: &'static str,
    /// What else it takes, under System32.
    needs: &'static str,
    /// The command a person could type for the same.
    pub command: Option<&'static str>,
}

impl Tool {
    /// Windows will ask for an administrator, or may.
    pub fn elevated(&self) -> bool {
        matches!(self.start, Start::Console | Start::Capture(_))
    }

    /// Does its work and is done, where the others open something.
    pub fn is_action(&self) -> bool {
        matches!(self.start, Start::Capture(_))
    }
}

pub const GROUPS: [&str; 6] = ["repair", "diagnose", "manage", "programs", "network", "access"];

const fn open(group: &'static str, id: &'static str, file: &'static str) -> Tool {
    Tool { id, group, start: Start::Open(""), file, needs: "", command: None }
}

const fn console(id: &'static str, needs: &'static str, command: &'static str) -> Tool {
    Tool { id, group: "repair", start: Start::Console, file: "cmd.exe", needs, command: Some(command) }
}

const fn panel(group: &'static str, id: &'static str, sheet: &'static str) -> Tool {
    Tool { id, group, start: Start::Open(sheet), file: "control.exe", needs: sheet, command: None }
}

/// In the order they are shown.
pub const TOOLS: [Tool; 22] = [
    open("repair", "systemRestore", "rstrui.exe"),
    console("sfc", "sfc.exe", "sfc /scannow"),
    console("dism", "Dism.exe", "DISM /Online /Cleanup-Image /RestoreHealth"),
    console("chkdsk", "chkdsk.exe", "chkdsk %SystemDrive%"),
    open("repair", "diskCleanup", "cleanmgr.exe"),
    open("diagnose", "systemInformation", "msinfo32.exe"),
    open("diagnose", "eventViewer", "eventvwr.msc"),
    open("diagnose", "resourceMonitor", "resmon.exe"),
    open("diagnose", "directxDiagnostics", "dxdiag.exe"),
    open("manage", "systemProperties", "SystemPropertiesAdvanced.exe"),
    open("manage", "services", "services.msc"),
    open("manage", "taskScheduler", "taskschd.msc"),
    open("manage", "deviceManager", "devmgmt.msc"),
    open("manage", "diskManagement", "diskmgmt.msc"),
    open("manage", "sharedFolders", "fsmgmt.msc"),
    open("manage", "groupPolicy", "gpedit.msc"),
    panel("programs", "programsAndFeatures", "appwiz.cpl"),
    open("programs", "optionalFeatures", "OptionalFeatures.exe"),
    panel("network", "networkConnections", "ncpa.cpl"),
    Tool {
        id: "flushDns",
        group: "network",
        start: Start::Capture("/flushdns"),
        file: "ipconfig.exe",
        needs: "",
        command: Some("ipconfig /flushdns"),
    },
    Tool {
        id: "windowsSecurity",
        group: "access",
        start: Start::Address("windowsdefender:"),
        file: "",
        needs: "",
        command: None,
    },
    open("access", "onScreenKeyboard", "osk.exe"),
];

/// Whether this Windows has it: Home has no `gpedit.msc`.
pub fn is_here(tool: &Tool, system32: &Path, answers: impl Fn(&str) -> bool) -> bool {
    if let Start::Address(address) = tool.start {
        return answers(address.trim_end_matches(':'));
    }
    [tool.file, tool.needs].iter().filter(|f| !f.is_empty()).all(|f| system32.join(f).is_file())
}

fn answers(protocol: &str) -> bool {
    [Root::CurrentUser, Root::LocalMachine]
        .into_iter()
        .any(|root| Key::open(root, &format!(r"SOFTWARE\Classes\{protocol}")).is_some())
}

/// The ones this Windows has.
pub fn list() -> Vec<Tool> {
    let Some(system32) = system_directory() else { return Vec::new() };
    TOOLS.into_iter().filter(|t| is_here(t, &system32, answers)).collect()
}

/// What Windows is asked to start: the file and its arguments. Nothing for the
/// one that is run here.
pub fn plan(tool: &Tool, system32: &Path) -> (String, String) {
    let file = system32.join(tool.file).display().to_string();
    match tool.start {
        Start::Address(address) => (address.to_owned(), String::new()),
        // Stays open, so that what it said can be read.
        Start::Console => (file, format!("/k {}", tool.command.unwrap_or_default())),
        Start::Open(arguments) | Start::Capture(arguments) => (file, arguments.to_owned()),
    }
}

/// Starts it. Blocks while Windows asks for an administrator.
pub fn start(id: &str) -> Result<(), Elevation> {
    let tool = list().into_iter().find(|t| t.id == id);
    let tool = tool.ok_or_else(|| Elevation::Failed("That tool is not on this PC.".into()))?;
    let system32 = system_directory().ok_or_else(|| Elevation::Failed("Windows named no system folder.".into()))?;
    let (file, arguments) = plan(&tool, &system32);
    match tool.start {
        Start::Capture(_) => match flush_dns() {
            Ok(()) => Ok(()),
            // As an administrator only where Windows would not let this one.
            Err(_) => elevated(&ElevatedRequest::FlushDns).map(|_| ()),
        },
        Start::Console => launch(&file, &arguments, None, true),
        Start::Open(_) | Start::Address(_) => launch(&file, &arguments, None, false),
    }
}

/// `ipconfig /flushdns`, with no window.
pub(crate) fn flush_dns() -> Result<(), String> {
    let program = system_program("ipconfig.exe").ok_or("Windows named no system folder.")?;
    let mut command = std::process::Command::new(program);
    command.arg("/flushdns");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let out = command.output().map_err(|e| e.to_string())?;
    if out.status.success() {
        return Ok(());
    }
    let said = [out.stdout, out.stderr].map(|b| String::from_utf8_lossy(&b).trim().to_owned());
    let said = said.join(" ").split_whitespace().collect::<Vec<_>>().join(" ");
    Err(if said.is_empty() { "Windows did not clear the DNS cache.".into() } else { said })
}
