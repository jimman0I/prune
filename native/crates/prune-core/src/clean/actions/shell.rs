//! The `shell` action: run one command, such as `ipconfig /flushdns` (3.x
//! `cleanerActions/shell.js`).
//!
//! A command-based rule has nothing to look for on disk, so it is always
//! applicable; it has nothing to measure either (its size stays `None`, not 0:
//! 0 would claim "nothing to free", `None` says "nothing to preview").
//!
//! The command is the name of a program Windows ships followed by its
//! arguments. 3.x hands the first word to the operating system's own lookup (the
//! working folder, then PATH); 4.0 starts it by full path under System32, which
//! nothing placed in a folder can redirect, and refuses a first word that names a
//! path at all.
use std::process::Command;

use super::ActionResult;

/// What a `shell` action runs.
#[derive(Debug, Clone, Copy)]
pub struct ShellTarget<'a> {
    pub command: &'a str,
}

fn failed(error: String) -> ActionResult {
    ActionResult { ran_command: true, error: Some(error), ..ActionResult::default() }
}

/// Runs the command. A failure (it would not start, or it exited with an error)
/// is `error` on the result, never a throw: the rest of the clean carries on.
pub fn execute(target: &ShellTarget) -> ActionResult {
    // 3.x: `action.command.split(' ')`.
    let mut words = target.command.split(' ');
    let program = words.next().unwrap_or("");
    if program.is_empty() {
        return failed("The command is empty.".to_owned());
    }
    if program.contains(['\\', '/', ':']) {
        return failed(format!("{program} is not a Windows program (a name, not a path, is needed)."));
    }
    let file = if program.contains('.') { program.to_owned() } else { format!("{program}.exe") };
    let Some(exe) = crate::system::system_program(&file) else {
        return failed("Windows' own folder could not be found.".to_owned());
    };
    let mut command = Command::new(exe);
    command.args(words);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    match command.output() {
        Ok(out) if out.status.success() => ActionResult { ran_command: true, ..ActionResult::default() },
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr);
            let stdout = String::from_utf8_lossy(&out.stdout);
            let detail = if stderr.trim().is_empty() { stdout } else { stderr };
            failed(format!("Command failed: {}\n{}", target.command, detail.trim()).trim_end().to_owned())
        }
        Err(e) => failed(e.to_string()),
    }
}
