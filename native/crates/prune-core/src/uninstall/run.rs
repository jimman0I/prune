//! Running one installed program's own uninstaller (3.x `runUninstaller`
//! and the `POST /api/uninstall` route).
//!
//! The caller names a program by id and nothing else; the command comes from
//! a fresh read of the uninstall registry. What it ends in is
//! `cmd.exe /c <string>`, so taking the string from the caller would run
//! whatever it sends. A caller can only point at a program the machine
//! already agrees is installed. The read is never cached: every uninstall
//! changes the registry, and a batch working from one snapshot would check
//! each program against a list its own earlier removals had invalidated.
use std::borrow::Cow;
use std::io::{self, Read};
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

use super::family::Family;
use super::foreground::bring_to_front;
use super::model::UninstallEvent;
use super::options::UninstallOptions;
use super::pre::{PreOutcome, run_pre_uninstall};
use super::silent::{InstallerKind, chromium_application_folder, detect_installer_kind, resolve_silent_command};
use super::wizard::WizardEvent;
use crate::programs::model::Program;
use crate::programs::paths::is_absolute_path;
use crate::programs::registry::list_installed_programs;
use crate::programs::running::is_running_under;

/// What running an uninstaller needs to know about the program.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Target {
    pub uninstall_string: Option<String>,
    pub quiet_uninstall_string: Option<String>,
    /// Whether a Chromium browser is running: `None` when nobody can say,
    /// which is treated as running.
    pub running: Option<bool>,
}

/// Starts the wizard automation for a process; its events come back on the
/// channel.
pub type WizardStarter<'a> = &'a dyn Fn(u32, Sender<WizardEvent>);

/// The things a run reaches outside itself for.
#[derive(Clone, Copy)]
pub struct RunHooks<'a> {
    /// Starts the command line; the app's is [`cmd_spawn`].
    pub spawn: &'a dyn Fn(&str) -> io::Result<Child>,
    /// Handed the started process's id; the app's hunts for its window on a
    /// thread of its own and never holds the uninstall up.
    pub foreground: &'a dyn Fn(u32),
    /// Used instead of `foreground` when the wizard is to be answered; the
    /// app's is the observer, which also brings the window forward when it
    /// hands a question back.
    pub wizard: WizardStarter<'a>,
}

/// The command with its program in quotes, when the vendor registered a path
/// with a space or an `&` in it and left them out (`C:\Program Files
/// (x86)\Steam\uninstall.exe`). Windows tries ever longer paths there, so such
/// an entry works from its own list; cmd.exe cuts at the first space and
/// nothing starts. The longest path that is a file is the program, so a
/// planted `C:\Program.exe` is never it. Anything else stays as it is.
pub fn quote_program(command: &str) -> Cow<'_, str> {
    let text = crate::winreg::expand_env(command.trim());
    if !is_absolute_path(&text) {
        return Cow::Borrowed(command);
    }
    let is_program = |path: &str| Path::new(path).is_file() || Path::new(&format!("{path}.exe")).is_file();
    let spaces = text.char_indices().rev().filter(|(_, c)| c.is_whitespace()).map(|(i, _)| i);
    match std::iter::once(text.len()).chain(spaces).find(|&end| is_program(text[..end].trim_end())) {
        Some(end) if text[..end].trim_end().contains([' ', '\t', '&', '^', '(', ')', ',', ';', '=']) => {
            Cow::Owned(format!("\"{}\"{}", text[..end].trim_end(), &text[end..]))
        }
        _ => Cow::Borrowed(command),
    }
}

/// `cmd.exe /d /s /c "<command>"`, by full path. An `UninstallString` is a
/// raw shell command line, not an executable plus arguments, and cmd.exe is
/// what splits quoted paths and flags the way the registry entry expects.
/// Passed verbatim: escaping the embedded quotes as `\"` (what an argument
/// list does) broke every quoted path with a space in 3.x before it was
/// fixed. `/s` strips exactly the outer pair added here; `/d` skips AutoRun.
pub fn cmd_spawn(command: &str) -> io::Result<Child> {
    let command = quote_program(command);
    let cmd = crate::system::system_program("cmd.exe").ok_or_else(|| io::Error::other("cmd.exe was not found"))?;
    let mut c = Command::new(cmd);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.raw_arg(format!("/d /s /c \"{command}\"")).creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(not(windows))]
    c.args(["/d", "/s", "/c", &*command]);
    c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped()).spawn()
}

/// cmd.exe writes in the console's OEM code page.
fn decode(bytes: &[u8]) -> String {
    #[cfg(windows)]
    {
        use windows::Win32::Globalization::{CP_OEMCP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS, MultiByteToWideChar};
        if !bytes.is_empty() {
            // SAFETY: sized by the first call.
            unsafe {
                let n = MultiByteToWideChar(CP_OEMCP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0), bytes, None);
                if n > 0 {
                    let mut wide = vec![0u16; n as usize];
                    MultiByteToWideChar(CP_OEMCP, MULTI_BYTE_TO_WIDE_CHAR_FLAGS(0), bytes, Some(&mut wide));
                    return String::from_utf16_lossy(&wide);
                }
            }
        }
    }
    String::from_utf8_lossy(bytes).into_owned()
}

/// Whether the wizard automation should answer this uninstaller: only when
/// asked to, and only when the command could not be made silent (no vendor
/// quiet string, an installer Prune does not recognise). Never for a known
/// kind: a browser's dialog is left alone on purpose, the rest are silent.
pub fn wizard_expected(target: &Target, answer_wizards: bool) -> bool {
    let Some(uninstall) = target.uninstall_string.as_deref() else { return false };
    let quiet = target.quiet_uninstall_string.as_deref().is_some_and(|q| !q.trim().is_empty());
    answer_wizards
        && !quiet
        && resolve_silent_command(uninstall, None, target.running) == uninstall
        && detect_installer_kind(uninstall) == InstallerKind::Unknown
}

/// Runs the registered uninstaller: `Running` with the resolved command,
/// then `Exited`. The exit code is reported, never used to decide anything.
pub fn run_uninstaller_with(
    target: &Target,
    answer_wizards: bool,
    on_event: &(dyn Fn(UninstallEvent) + Sync),
    hooks: &RunHooks<'_>,
) -> Result<Option<i32>, String> {
    let uninstall = target
        .uninstall_string
        .as_deref()
        .filter(|u| !u.trim().is_empty())
        .ok_or("This program has no registered uninstall command.")?;
    let command = resolve_silent_command(uninstall, target.quiet_uninstall_string.as_deref(), target.running);
    on_event(UninstallEvent::Running { command: command.clone() });
    let wizard = wizard_expected(target, answer_wizards);
    let mut child = (hooks.spawn)(&command).map_err(|e| format!("Failed to launch uninstaller: {e}"))?;
    let (wizard_tx, wizard_rx) = mpsc::channel();
    if wizard {
        // Not stopped when this process exits: a self-relaunching
        // uninstaller keeps going in the tree the observer follows, and the
        // observer ends by itself when that tree is gone.
        (hooks.wizard)(child.id(), wizard_tx);
    } else {
        drop(wizard_tx);
        (hooks.foreground)(child.id());
    }

    // Read on a thread of its own: a self-relaunching uninstaller can keep
    // the pipe open long after the process that was started has exited, and
    // the exit is what this waits for, as 3.x did.
    let collected = Arc::new(Mutex::new(Vec::new()));
    let (done_tx, done_rx) = mpsc::channel();
    if let Some(mut pipe) = child.stderr.take() {
        let sink = Arc::clone(&collected);
        std::thread::spawn(move || {
            let mut chunk = [0u8; 4096];
            while let Ok(n) = pipe.read(&mut chunk) {
                if n == 0 {
                    break;
                }
                sink.lock().unwrap_or_else(|e| e.into_inner()).extend_from_slice(&chunk[..n]);
            }
            let _ = done_tx.send(());
        });
    }
    // The wizard's answers are passed on while the uninstaller runs; any
    // after it exits are dropped, as 3.x's closed stream dropped them.
    let forward = || {
        for event in wizard_rx.try_iter() {
            on_event(UninstallEvent::Wizard(event));
        }
    };
    let status = loop {
        forward();
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) => std::thread::sleep(Duration::from_millis(100)),
            Err(e) => return Err(format!("Failed to launch uninstaller: {e}")),
        }
    };
    forward();
    let _ = done_rx.recv_timeout(Duration::from_millis(500));
    let bytes = collected.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let text = decode(&bytes).trim().to_owned();
    let code = status.code();
    on_event(UninstallEvent::Exited { code, stderr: (!text.is_empty()).then_some(text) });
    Ok(code)
}

/// The before-uninstall steps: restore point, registry backup.
pub type PreSteps<'a> = &'a dyn Fn(&str, &UninstallOptions, &dyn Fn(UninstallEvent)) -> PreOutcome;

/// How long to keep looking after the uninstaller exits, while the entry is
/// still listed or something the uninstaller started still runs. Some
/// uninstallers (7-Zip's, NSIS's) copy themselves to a temp folder, start that
/// copy and exit at once; the entry goes a few seconds later. Asking only once
/// called every one of them "still installed".
///
/// The entry is not the last thing to go either. Firefox's goes a second
/// before the uninstaller of its maintenance service has run, Notepad++'s
/// before its folders. A scan started then offers folders that are about to go,
/// and holds back the ones that stay as another program's.
#[derive(Debug, Clone, Copy)]
pub struct Settle {
    pub grace: Duration,
    pub every: Duration,
}

impl Settle {
    /// Ask once: what the tests that do not exercise the wait use.
    pub const NONE: Settle = Settle { grace: Duration::ZERO, every: Duration::ZERO };
    /// What a real uninstall waits.
    pub const REAL: Settle = Settle { grace: Duration::from_secs(15), every: Duration::from_millis(500) };
}

/// Everything outside the program id that a whole uninstall reaches for.
pub struct UninstallSystem<'a> {
    pub list: &'a dyn Fn() -> Vec<Program>,
    pub is_running_under: &'a dyn Fn(&str) -> Option<bool>,
    pub pre: PreSteps<'a>,
    pub hooks: RunHooks<'a>,
    pub settle: Settle,
}

/// One uninstall from start to finish. `Err` is a refusal before anything
/// started (no id, gone from the registry, no command). Once started, what
/// goes wrong arrives as `UninstallEvent::Error` and this answers `Ok`.
pub fn uninstall_program_with(
    program_id: &str,
    opts: &UninstallOptions,
    on_event: &(dyn Fn(UninstallEvent) + Sync),
    sys: &UninstallSystem<'_>,
) -> Result<(), String> {
    if program_id.is_empty() {
        return Err("programId is required.".into());
    }
    let program = (sys.list)()
        .into_iter()
        .find(|p| p.id == program_id)
        // A program can genuinely be gone by the time its row is clicked,
        // including because an earlier program in the same batch removed it.
        .ok_or_else(|| format!("\"{program_id}\" is no longer in the uninstall registry."))?;
    let uninstall = program
        .uninstall_string
        .clone()
        .filter(|u| !u.trim().is_empty())
        .ok_or_else(|| format!("{} has no registered uninstall command.", program.name))?;

    // Whether a Chromium browser is running, asked only for one: the answer
    // goes through untouched, `None` included. Tidying a `None` into
    // `false` would turn "could not tell" into "safe to close it".
    let running = chromium_application_folder(&uninstall).and_then(|folder| (sys.is_running_under)(&folder));

    let pre = (sys.pre)(&program.name, opts, &|e| on_event(e));
    if !pre.proceed {
        on_event(UninstallEvent::Error(pre.reason.unwrap_or_else(|| "The uninstall did not run.".into())));
        return Ok(());
    }
    let target = Target {
        uninstall_string: Some(uninstall),
        quiet_uninstall_string: program.quiet_uninstall_string.clone(),
        running,
    };
    let family = Family::new();
    let spawn = |command: &str| {
        let child = (sys.hooks.spawn)(command)?;
        if let Some(family) = &family {
            family.adopt(&child);
        }
        Ok(child)
    };
    let hooks = RunHooks { spawn: &spawn, ..sys.hooks };
    match run_uninstaller_with(&target, opts.answer_wizards, on_event, &hooks) {
        Err(message) => on_event(UninstallEvent::Error(message)),
        Ok(code) => {
            // The exit code alone proves nothing (an MSI entry with the
            // Install verb exits 0 having repaired, not removed). The entry
            // still being in the registry is what matters; compared by
            // registry key, which never changes, rather than id.
            let listed = || {
                (sys.list)().iter().any(|p| match &program.registry_key {
                    Some(key) => p.registry_key.as_ref() == Some(key),
                    None => p.id == program.id,
                })
            };
            let mut still = listed();
            let started = std::time::Instant::now();
            // Only a clean exit can be a hand-off to a copy of itself. A
            // failure or a cancelled wizard leaves the entry for good, and
            // waiting would hold the dialog (and every program of a batch)
            // for the whole grace period before saying so.
            let may_be_handing_off = code == Some(0);
            let working = || family.as_ref().is_some_and(Family::is_working);
            while may_be_handing_off && started.elapsed() < sys.settle.grace && (still || working()) {
                std::thread::sleep(sys.settle.every);
                still = still && listed();
            }
            on_event(UninstallEvent::Done { code, still_installed: Some(still) });
        }
    }
    Ok(())
}

fn foreground_thread(pid: u32) {
    std::thread::spawn(move || bring_to_front(pid, Duration::from_secs(10)));
}

fn start_observer(pid: u32, events: Sender<WizardEvent>) {
    let _ = super::wizard::observe::start(pid, events);
}

/// With the real registry, processes, pre-uninstall steps and `cmd.exe`.
pub fn uninstall_program(
    program_id: &str,
    opts: &UninstallOptions,
    on_event: &(dyn Fn(UninstallEvent) + Sync),
) -> Result<(), String> {
    uninstall_program_with(
        program_id,
        opts,
        on_event,
        &UninstallSystem {
            list: &list_installed_programs,
            is_running_under: &is_running_under,
            pre: &run_pre_uninstall,
            hooks: RunHooks { spawn: &cmd_spawn, foreground: &foreground_thread, wizard: &start_observer },
            settle: Settle::REAL,
        },
    )
}
