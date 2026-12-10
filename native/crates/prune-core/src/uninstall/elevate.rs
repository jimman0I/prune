//! Work that needs administrator rights (`lib/elevated.js`).
//!
//! 3.x ran a PowerShell script through `Start-Process -Verb RunAs` and read
//! its answer back from a file, because an elevated child cannot be piped
//! to. 4.0 does the same with itself: the request goes into a file, Prune
//! starts a second copy of itself elevated (`Prune.exe --elevated <request>
//! <response>`, one UAC prompt), and that copy does the work and writes the
//! answer. When Prune is already elevated the work is done in process.
//!
//! Only ever on a button the person pressed: a UAC prompt nobody asked for
//! teaches people to click Yes without reading.
use std::path::Path;

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

/// Everything 3.x ran elevated.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum ElevatedRequest {
    #[serde(rename_all = "camelCase")]
    DisableFeature {
        name: String,
        allow_without_restore_point: bool,
    },
    #[serde(rename_all = "camelCase")]
    UninstallUpdate {
        kb: String,
        allow_without_restore_point: bool,
    },
    ChocolateyUninstall {
        id: String,
    },
    /// `{ name, path, file }` per task: export to `file`, then remove.
    RemoveTasks {
        items: Vec<Value>,
    },
    /// `{ name, path, file }` per task: register from `file`.
    RestoreTasks {
        items: Vec<Value>,
    },
    /// `.reg` files to import.
    RestoreRegistry {
        files: Vec<String>,
    },
}

/// Why elevated work did not happen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Elevation {
    /// The UAC prompt was declined or dismissed: an ordinary outcome.
    Cancelled,
    Failed(String),
}

/// Does the work, in this process. The answers are the JSON 3.x's
/// elevated scripts printed.
pub fn handle(request: &ElevatedRequest) -> Result<Value, String> {
    match request {
        ElevatedRequest::RestoreRegistry { files } => Ok(Value::Array(
            files
                .iter()
                .map(|f| json!({ "file": f, "ok": crate::removal::regexe::import_file(Path::new(f)).is_ok() }))
                .collect(),
        )),
        ElevatedRequest::RemoveTasks { items } | ElevatedRequest::RestoreTasks { items } => {
            use crate::removal::tasks::{Mode, TaskWork, run_items};
            let work: Vec<TaskWork> = items.iter().filter_map(|v| serde_json::from_value(v.clone()).ok()).collect();
            let mode =
                if matches!(request, ElevatedRequest::RemoveTasks { .. }) { Mode::Remove } else { Mode::Restore };
            serde_json::to_value(run_items(&work, mode)).map_err(|e| e.to_string())
        }
        ElevatedRequest::DisableFeature { name, allow_without_restore_point } => {
            use crate::uninstall::sources::{dism_args, feature_refusal};
            if let Some(why) = feature_refusal(name) {
                return Err(why.into());
            }
            let guard = crate::uninstall::restore_point::guard(&format!("Prune: turn off {name}"));
            if !guard.created && !guard.recent && !allow_without_restore_point {
                return Ok(json!({ "changed": false, "restorePoint": guard }));
            }
            Ok(match run_tool("dism.exe", &dism_args(name), true) {
                Ok(0) => json!({ "changed": true, "restartNeeded": false, "restorePoint": guard }),
                Ok(3010) => json!({ "changed": true, "restartNeeded": true, "restorePoint": guard }),
                Ok(code) => {
                    json!({ "changed": false, "error": format!("Windows could not turn the feature off (DISM exit code {code})."), "restorePoint": guard })
                }
                Err(e) => json!({ "changed": false, "error": e, "restorePoint": guard }),
            })
        }
        ElevatedRequest::UninstallUpdate { kb, allow_without_restore_point } => {
            if !(6..=8).contains(&kb.len()) || !kb.bytes().all(|b| b.is_ascii_digit()) {
                return Err("That is not an update number.".into());
            }
            let guard = crate::uninstall::restore_point::guard(&format!("Prune: remove update KB{kb}"));
            if !guard.created && !guard.recent && !allow_without_restore_point {
                return Ok(json!({ "changed": false, "restorePoint": guard }));
            }
            Ok(match run_tool("wusa.exe", &crate::uninstall::sources::wusa_args(kb), false) {
                Ok(code) => json!({ "changed": true, "exitCode": code, "restorePoint": guard }),
                Err(e) => json!({ "changed": false, "error": e, "restorePoint": guard }),
            })
        }
        ElevatedRequest::ChocolateyUninstall { id } => {
            use crate::uninstall::sources::{choco_args, is_chocolatey_id};
            if !is_chocolatey_id(id) {
                return Err("That is not a Chocolatey package name.".into());
            }
            let choco = crate::programs::chocolatey::chocolatey_root().join(r"bin\choco.exe");
            let code = run_path(&choco, &choco_args(id), true)?;
            Ok(json!({ "exitCode": code }))
        }
    }
}

/// A Windows tool from System32, by full path: elevated, a bare name is
/// looked for in Prune's own folder first.
fn run_tool(name: &str, args: &[String], hidden: bool) -> Result<i64, String> {
    let path = crate::system::system_program(name).ok_or_else(|| format!("{name} was not found"))?;
    run_path(&path, args, hidden)
}

/// Runs a program to its end; its exit code. `hidden` for console tools.
fn run_path(path: &Path, args: &[String], hidden: bool) -> Result<i64, String> {
    let mut command = std::process::Command::new(path);
    command
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    #[cfg(windows)]
    if hidden {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    #[cfg(not(windows))]
    let _ = hidden;
    let status = command.status().map_err(|e| format!("Could not start {}: {e}", path.display()))?;
    Ok(status.code().map_or(-1, i64::from))
}

/// `Prune.exe --elevated <request> <response>`: one request file in, its
/// answer out. 0 when the work was done; otherwise the answer is
/// `{ "error": ... }` and the code is 1.
pub fn serve(request: &Path, response: &Path) -> i32 {
    let outcome = std::fs::read_to_string(request)
        .map_err(|e| e.to_string())
        .and_then(|text| serde_json::from_str::<ElevatedRequest>(&text).map_err(|e| e.to_string()))
        .and_then(|req| handle(&req));
    let (body, code) = match outcome {
        Ok(value) => (value, 0),
        Err(error) => (json!({ "error": error }), 1),
    };
    if std::fs::write(response, body.to_string()).is_err() {
        return 2;
    }
    code
}

/// Whether this process already runs with administrator rights.
#[cfg(windows)]
pub fn is_elevated() -> bool {
    use windows::Win32::Foundation::{CloseHandle, HANDLE};
    use windows::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
    use windows::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    // SAFETY: the token is closed below; the out struct is the size given.
    unsafe {
        let mut token = HANDLE::default();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token).is_err() {
            return false;
        }
        let mut elevation = TOKEN_ELEVATION::default();
        let mut size = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            Some((&raw mut elevation).cast()),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut size,
        )
        .is_ok();
        let _ = CloseHandle(token);
        ok && elevation.TokenIsElevated != 0
    }
}

#[cfg(not(windows))]
pub fn is_elevated() -> bool {
    false
}

/// The request done with administrator rights: in process when Prune
/// already has them, else through one UAC prompt and a second, elevated
/// copy of Prune.
pub fn run(request: &ElevatedRequest) -> Result<Value, Elevation> {
    if is_elevated() {
        return handle(request).map_err(Elevation::Failed);
    }
    run_elevated_copy(request)
}

#[cfg(windows)]
fn run_elevated_copy(request: &ElevatedRequest) -> Result<Value, Elevation> {
    use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED};
    use windows::Win32::System::Threading::{GetExitCodeProcess, INFINITE, WaitForSingleObject};
    use windows::Win32::UI::Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};
    use windows::Win32::UI::WindowsAndMessaging::SW_HIDE;
    use windows::core::{HSTRING, PCWSTR};

    let exe = std::env::current_exe().map_err(|e| Elevation::Failed(e.to_string()))?;
    let work = std::env::temp_dir().join(format!("prune-elevated-{}-{}", std::process::id(), now_nanos()));
    std::fs::create_dir_all(&work).map_err(|e| Elevation::Failed(format!("Couldn't create a temp folder: {e}")))?;
    let (req_file, resp_file) = (work.join("request.json"), work.join("response.json"));
    let cleanup = || {
        let _ = std::fs::remove_dir_all(&work);
    };
    let text = serde_json::to_string(request).map_err(|e| Elevation::Failed(e.to_string()))?;
    if let Err(e) = std::fs::write(&req_file, text) {
        cleanup();
        return Err(Elevation::Failed(e.to_string()));
    }

    let verb = HSTRING::from("runas");
    let file = HSTRING::from(exe.as_os_str());
    let params = HSTRING::from(format!(r#"--elevated "{}" "{}""#, req_file.display(), resp_file.display()));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: std::mem::size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_NOCLOSEPROCESS | SEE_MASK_FLAG_NO_UI,
        lpVerb: PCWSTR(verb.as_ptr()),
        lpFile: PCWSTR(file.as_ptr()),
        lpParameters: PCWSTR(params.as_ptr()),
        nShow: SW_HIDE.0,
        ..Default::default()
    };
    // SAFETY: every string outlives the call; the process handle is closed.
    let code = unsafe {
        if let Err(e) = ShellExecuteExW(&mut info) {
            cleanup();
            return Err(if e.code() == ERROR_CANCELLED.to_hresult() {
                Elevation::Cancelled
            } else {
                Elevation::Failed(e.message())
            });
        }
        WaitForSingleObject(info.hProcess, INFINITE);
        let mut code = 1u32;
        let _ = GetExitCodeProcess(info.hProcess, &mut code);
        let _ = CloseHandle(info.hProcess);
        code
    };
    let answer = std::fs::read_to_string(&resp_file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok());
    cleanup();
    match (code, answer) {
        (0, Some(value)) => Ok(value),
        (_, Some(value)) => Err(Elevation::Failed(
            value.get("error").and_then(Value::as_str).unwrap_or("The elevated step failed.").to_owned(),
        )),
        (_, None) => Err(Elevation::Failed("The elevated step gave no answer.".to_owned())),
    }
}

#[cfg(not(windows))]
fn run_elevated_copy(_: &ElevatedRequest) -> Result<Value, Elevation> {
    Err(Elevation::Failed("Windows only".into()))
}

fn now_nanos() -> u128 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0)
}
