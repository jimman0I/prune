//! Work that needs administrator rights (`lib/elevated.js`).
//!
//! 3.x ran a PowerShell script through `Start-Process -Verb RunAs` and read
//! its answer back from a file, because an elevated child cannot be piped
//! to. 4.0 does the same with itself: the request goes into a file, Prune
//! starts a second copy of itself elevated (`Prune.exe --elevated <request>
//! <response>`, one UAC prompt), and that copy does the work and writes the
//! answer. When Prune is already elevated the work is done in process.
//!
//! The request is bound to the launch: its SHA-256 goes on the command line
//! (`--elevated <request> <response> <sha256>`), which no other program can
//! change, and the elevated copy refuses a request file that does not hash to
//! it. Without that, anything running as the same user could rewrite
//! `request.json` while the Windows prompt was open and have its own work
//! done as an administrator.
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
    /// Other accounts' registry files, copied into `copy_dir` (a folder the
    /// unelevated side made) for it to read (`programs::other_accounts`). Only
    /// SIDs travel: the profile folders are looked up here, from HKLM.
    #[serde(rename_all = "camelCase")]
    CopyAccounts {
        sids: Vec<String>,
        copy_dir: String,
    },
    /// The Disk Map's fast scan: each drive's tree goes into a file in
    /// `out_dir`, a folder the unelevated side made (`disk::fast`).
    #[serde(rename_all = "camelCase")]
    ScanDrives {
        letters: String,
        out_dir: String,
        exclude_folders: Vec<String>,
        exclude_extensions: Vec<String>,
    },
    /// A service, a task or a machine-wide entry of the Startup screen.
    Startup {
        change: crate::startup::change::Change,
    },
    /// The drives with the wear and error counters Windows keeps for an administrator.
    DriveHealth,
    /// `ipconfig /flushdns`, where the account is not allowed to.
    FlushDns,
    /// The restore points and their space, after deleting those numbered.
    RestorePoints {
        delete: Vec<u32>,
    },
    /// Deep Clean rules only an administrator can look into. Ids and guards
    /// travel; the rules are built again on this side (`clean::jobs`).
    #[serde(rename_all = "camelCase")]
    Clean {
        rule_ids: Vec<String>,
        guards: Box<crate::clean::guards::CleanGuards>,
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
            // The same refusal the unelevated side applies, again here: this
            // is the copy with administrator rights.
            for w in &work {
                let task = crate::removal::model::TaskRef { name: w.name.clone(), path: w.path.clone() };
                if let Some(why) = crate::removal::tasks::task_refusal(&task) {
                    return Err(why.into());
                }
            }
            let mode =
                if matches!(request, ElevatedRequest::RemoveTasks { .. }) { Mode::Remove } else { Mode::Restore };
            serde_json::to_value(run_items(&work, mode)).map_err(|e| e.to_string())
        }
        ElevatedRequest::CopyAccounts { sids, copy_dir } => copy_accounts(sids, copy_dir),
        ElevatedRequest::Startup { change } => change.apply().map(|done| json!(done)).map_err(|e| e.words),
        ElevatedRequest::DriveHealth => {
            let disks = crate::health::read().ok_or("Windows could not list the drives.")?;
            serde_json::to_value(disks).map_err(|e| e.to_string())
        }
        ElevatedRequest::FlushDns => crate::windows_tools::flush_dns().map(|()| json!(true)),
        ElevatedRequest::RestorePoints { delete } => {
            serde_json::to_value(crate::restore_points::run(delete)?).map_err(|e| e.to_string())
        }
        ElevatedRequest::ScanDrives { letters, out_dir, exclude_folders, exclude_extensions } => {
            let dir = Path::new(out_dir);
            if !dir.is_dir() || is_reparse_point(dir) {
                return Err("The folder for the scan is not a folder Prune made.".into());
            }
            let exclusions = crate::disk::exclude::Exclusions::new(exclude_folders, exclude_extensions);
            serde_json::to_value(crate::disk::fast::scan_to_files(letters, dir, &exclusions)).map_err(|e| e.to_string())
        }
        ElevatedRequest::Clean { rule_ids, guards } => {
            let rules = crate::clean::rules::load_builtin().map_err(|e| e.to_string())?;
            let store = crate::removal::quarantine::Store::system();
            let hooks = crate::clean::actions::Hooks::new(&store);
            crate::clean::jobs::run_elevated_request(rule_ids, guards, &rules, &hooks)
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
            // The root comes from the user's own environment, which any
            // program running as them can change: an administrator only runs
            // a choco.exe from a folder ordinary users cannot write to.
            if !in_protected_folder(&choco) {
                return Err(
                    "Chocolatey is not installed in a protected folder, so Prune will not run it as an administrator."
                        .into(),
                );
            }
            let code = run_path(&choco, &choco_args(id), true)?;
            Ok(json!({ "exitCode": code }))
        }
    }
}

/// The elevated half of the other-accounts scan (3.x `buildScanScript`): a
/// signed-in account's Add/Remove entries read where they are, a signed-out
/// account's `NTUSER.DAT` COPIED (never opened in place), with its journals.
fn copy_accounts(sids: &[String], copy_dir: &str) -> Result<Value, String> {
    use crate::programs::other_accounts::{UNINSTALL, is_account_sid, read_entries};
    use crate::winreg::{Key, Root, expand_env};

    let dir = Path::new(copy_dir);
    if !dir.is_dir() || is_reparse_point(dir) {
        return Err("The folder for the copies is not a folder Prune made.".into());
    }
    let list = Key::open(Root::LocalMachine, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\ProfileList");
    let mut accounts = Vec::new();
    for (n, sid) in sids.iter().filter(|s| is_account_sid(s)).enumerate() {
        let mut result = serde_json::Map::new();
        result.insert("sid".into(), sid.clone().into());
        let outcome = (|| -> Result<(), String> {
            // Where the profile is, from Windows' own list, never from the request.
            let profile = list
                .as_ref()
                .and_then(|l| l.open_sub(sid))
                .and_then(|k| k.string("ProfileImagePath"))
                .map(|p| expand_env(&p))
                .ok_or("This account has no profile.")?;
            if let Some(users) = Key::open(Root::Users, sid) {
                let entries = users.open_sub(UNINSTALL).map(|k| read_entries(&k)).unwrap_or_default();
                result.insert("programs".into(), entries.into());
                return Ok(());
            }
            let hive = Path::new(&profile).join("NTUSER.DAT");
            if !hive.is_file() {
                return Err("This account has no registry file.".into());
            }
            let copy = dir.join(format!("account{}.dat", n + 1));
            std::fs::copy(&hive, &copy).map_err(|e| e.to_string())?;
            result.insert("copy".into(), copy.display().to_string().into());
            // Its journals too: a hive can hold its newest changes only there.
            let mut logs = Vec::new();
            for ext in ["LOG1", "LOG2"] {
                let from = Path::new(&profile).join(format!("NTUSER.DAT.{ext}"));
                if from.is_file() {
                    let to = dir.join(format!("account{}.dat.{ext}", n + 1));
                    std::fs::copy(&from, &to).map_err(|e| e.to_string())?;
                    logs.push(Value::from(to.display().to_string()));
                }
            }
            result.insert("logs".into(), logs.into());
            Ok(())
        })();
        if let Err(e) = outcome {
            result.insert("error".into(), e.into());
        }
        accounts.push(Value::Object(result));
    }
    Ok(json!({ "accounts": accounts }))
}

/// Under `%ProgramData%`, `%ProgramFiles%` or `%ProgramFiles(x86)%`: where a
/// standard user cannot replace what an administrator will run.
pub fn in_protected_folder(path: &Path) -> bool {
    let canon = |p: &Path| std::fs::canonicalize(p).ok();
    let Some(target) =
        canon(path).or_else(|| path.parent().and_then(canon).map(|d| d.join(path.file_name().unwrap_or_default())))
    else {
        return false;
    };
    ["ProgramData", "ProgramFiles", "ProgramFiles(x86)"]
        .iter()
        .filter_map(std::env::var_os)
        .filter_map(|v| std::fs::canonicalize(v).ok())
        .any(|root| target.starts_with(&root) && target != root)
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

/// `Prune.exe --elevated <request> <response> <sha256>`: one request file in,
/// its answer out. 0 when the work was done; otherwise the answer is
/// `{ "error": ... }` and the code is 1. 3 when the request file is not the
/// one the launch named (nothing is done and nothing is written).
pub fn serve(request: &Path, response: &Path, expected_sha256: &str) -> i32 {
    serve_guarded(request, response, expected_sha256, || {})
}

/// [`serve`], with `guard` run once the request is known to be the one this copy
/// was started for, before anything is done with it.
pub fn serve_guarded(request: &Path, response: &Path, expected_sha256: &str, guard: impl FnOnce()) -> i32 {
    // Read once: what is hashed is what is parsed, so the file cannot change
    // between the check and the use.
    let Ok(bytes) = std::fs::read(request) else { return 2 };
    if !hashes_match(&request_hash(&bytes), expected_sha256) {
        return 3;
    }
    guard();
    // Work whose answer cannot be written would be done and then reported as
    // failed: where the guard cuts the answer's folder off, nothing is started.
    if response.parent().is_some_and(|dir| std::fs::metadata(dir).is_err()) {
        return 2;
    }
    let outcome =
        serde_json::from_slice::<ElevatedRequest>(&bytes).map_err(|e| e.to_string()).and_then(|req| handle(&req));
    let (body, code) = match outcome {
        Ok(value) => (value, 0),
        Err(error) => (json!({ "error": error }), 1),
    };
    if write_response(response, &body.to_string()).is_err() {
        return 2;
    }
    code
}

/// The answer, written as an administrator into a folder an ordinary user
/// made: never through a junction or symlink someone swapped in, and never
/// over a file that is already there.
fn write_response(response: &Path, body: &str) -> std::io::Result<()> {
    use std::io::Write;
    if let Some(parent) = response.parent()
        && is_reparse_point(parent)
    {
        return Err(std::io::Error::other("the answer folder is a link"));
    }
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(response)?;
    file.write_all(body.as_bytes())
}

/// A junction or symlink (`FILE_ATTRIBUTE_REPARSE_POINT`).
fn is_reparse_point(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        std::fs::symlink_metadata(path).map(|m| m.file_attributes() & 0x400 != 0).unwrap_or(true)
    }
    #[cfg(not(windows))]
    {
        std::fs::symlink_metadata(path).map(|m| m.file_type().is_symlink()).unwrap_or(true)
    }
}

/// SHA-256 of `bytes`, as lower-case hex (empty if Windows could not hash).
pub fn request_hash(bytes: &[u8]) -> String {
    #[cfg(windows)]
    {
        use windows::Win32::Security::Cryptography::{BCRYPT_SHA256_ALG_HANDLE, BCryptHash};
        let mut out = [0u8; 32];
        // SAFETY: the pseudo-handle needs no open or close; both buffers are
        // slices of the sizes the call is given.
        let status = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, bytes, &mut out) };
        if status.is_err() {
            return String::new();
        }
        out.iter().map(|b| format!("{b:02x}")).collect()
    }
    #[cfg(not(windows))]
    {
        let _ = bytes;
        String::new()
    }
}

/// Equal and non-empty, compared without stopping at the first difference.
fn hashes_match(actual: &str, expected: &str) -> bool {
    let (a, e) = (actual.as_bytes(), expected.trim().to_ascii_lowercase());
    let e = e.as_bytes();
    !a.is_empty() && a.len() == e.len() && a.iter().zip(e).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

/// 3.x's waits for each kind of elevated work, in milliseconds.
fn wait_limit_ms(request: &ElevatedRequest) -> u32 {
    match request {
        ElevatedRequest::DisableFeature { .. } | ElevatedRequest::ScanDrives { .. } => 15 * 60_000,
        ElevatedRequest::UninstallUpdate { .. } => 30 * 60_000,
        // Each point is a shadow copy that Windows takes apart.
        ElevatedRequest::RestorePoints { .. } => 15 * 60_000,
        // A big log folder takes a while, and giving up would not stop it.
        ElevatedRequest::Clean { .. } => 30 * 60_000,
        _ => 120_000,
    }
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
    use windows::Win32::Foundation::{CloseHandle, ERROR_CANCELLED, WAIT_TIMEOUT};
    use windows::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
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
    let digest = request_hash(text.as_bytes());
    if digest.is_empty() {
        cleanup();
        return Err(Elevation::Failed("Windows could not check the request.".into()));
    }
    if let Err(e) = std::fs::write(&req_file, text) {
        cleanup();
        return Err(Elevation::Failed(e.to_string()));
    }

    let verb = HSTRING::from("runas");
    let file = HSTRING::from(exe.as_os_str());
    let params = HSTRING::from(format!(r#"--elevated "{}" "{}" {digest}"#, req_file.display(), resp_file.display()));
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
        // 3.x bounded these waits; a tool that hangs behind another window
        // must not hold the dialog (and its Close button) for good.
        if WaitForSingleObject(info.hProcess, wait_limit_ms(request)) == WAIT_TIMEOUT {
            let _ = CloseHandle(info.hProcess);
            cleanup();
            return Err(Elevation::Failed("The administrator step took too long, so Prune stopped waiting.".into()));
        }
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
