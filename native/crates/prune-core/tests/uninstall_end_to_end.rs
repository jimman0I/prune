//! A fake program removed end to end: its own uninstaller runs, the scan
//! finds what it left, the removal takes it to Quarantine, and a restore
//! brings it back; then 3.x's own code restores a batch 4.0 wrote.
//!
//! The program is `PruneTest-<hex>`: a folder in `%TEMP%` (app.exe, a copy
//! of cmd.exe, and uninstall.cmd, which deletes the folder and the Uninstall
//! key), an Uninstall key under HKCU, and leftovers the uninstaller does not
//! remove: `%APPDATA%\PruneTest-<hex>\settings.ini`,
//! `%LOCALAPPDATA%\PruneTest-<hex>\cache\a.bin` (1 MiB), `HKCU\Software\
//! PruneTest-<hex>` with two values, a Run value and a scheduled task.
//! Quarantine, history and stats go to a temp folder (`UNREVO_*`); restore
//! points and the registry backup are off; only what carries the unique name
//! is removed; a drop guard removes whatever is left.
#![cfg(windows)]

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::{Mutex, OnceLock};

use prune_core::leftovers::model::{Confidence, ScanResult};
use prune_core::leftovers::scan::ScanRequest;
use prune_core::programs::model::Program;
use prune_core::programs::registry::list_installed_programs;
use prune_core::removal::leftovers::{RemovalOutcome, remove_leftovers};
use prune_core::removal::model::{Destination, RegistryTarget, RemovalRequest, TaskRef};
use prune_core::removal::quarantine::Store;
use prune_core::removal::tasks::restore_scheduled_task;
use prune_core::settings::Settings;
use prune_core::system::system_program;
use prune_core::uninstall::model::UninstallEvent;
use prune_core::uninstall::options::{UninstallOptions, from_settings};
use prune_core::uninstall::run::uninstall_program;
use serde_json::json;

const UNINSTALL: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Uninstall";
const RUN: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";

/// One at a time: they share the redirected folders.
static SERIAL: Mutex<()> = Mutex::new(());

/// Quarantine, history and stats in a temp folder, for the whole process.
fn redirect() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let root = std::env::temp_dir().join(format!("PruneTest-e2e-root-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        // SAFETY: set once, before any thread of this test reads them.
        unsafe {
            std::env::set_var("UNREVO_QUARANTINE_ROOT", root.join("quarantine"));
            std::env::set_var("UNREVO_HISTORY_FILE", root.join("history.jsonl"));
            std::env::set_var("UNREVO_STATS_PATH", root.join("stats.json"));
        }
        root
    })
}

fn run(program: &str, args: &[&str]) -> bool {
    Command::new(system_program(program).unwrap()).args(args).output().is_ok_and(|o| o.status.success())
}

fn exists_key(key: &str) -> bool {
    run("reg.exe", &["query", key])
}

fn exists_value(key: &str, value: &str) -> bool {
    run("reg.exe", &["query", key, "/v", value])
}

fn task_exists(name: &str) -> bool {
    run("schtasks.exe", &["/query", "/tn", &format!(r"\{name}")])
}

struct Fake {
    name: String,
    folder: PathBuf,
    /// The uninstaller's own folder, beside the program's: it removes the
    /// program's folder from outside, as real uninstallers do from a copy.
    uninstaller: PathBuf,
    roaming: PathBuf,
    local: PathBuf,
}

impl Fake {
    fn software(&self) -> String {
        format!(r"HKCU\Software\{}", self.name)
    }
    fn uninstall_key(&self) -> String {
        format!(r"{UNINSTALL}\{}", self.name)
    }

    fn create() -> Fake {
        let hex =
            format!("{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos());
        let name = format!("PruneTest-{hex}");
        let env = |v: &str| PathBuf::from(std::env::var(v).unwrap());
        let fake = Fake {
            folder: std::env::temp_dir().join(&name),
            uninstaller: std::env::temp_dir().join(format!("{name}-uninstaller")),
            roaming: env("APPDATA").join(&name),
            local: env("LOCALAPPDATA").join(&name),
            name,
        };
        std::fs::create_dir_all(&fake.folder).unwrap();
        std::fs::create_dir_all(&fake.uninstaller).unwrap();
        let app = fake.folder.join("app.exe");
        std::fs::copy(system_program("cmd.exe").unwrap(), &app).unwrap();
        let reg = system_program("reg.exe").unwrap();
        let script = format!(
            "@\"{}\" delete \"{}\" /f >nul 2>&1\r\n@rmdir /s /q \"{}\"\r\n@exit /b 0\r\n",
            reg.display(),
            fake.uninstall_key(),
            fake.folder.display()
        );
        std::fs::write(fake.uninstaller.join("uninstall.cmd"), script).unwrap();
        let key = fake.uninstall_key();
        let uninstall = format!("\"{}\"", fake.uninstaller.join("uninstall.cmd").display());
        let location = fake.folder.display().to_string();
        for (value, data) in [
            ("DisplayName", fake.name.as_str()),
            ("Publisher", "PruneTest Labs"),
            ("InstallLocation", &location),
            ("UninstallString", &uninstall),
        ] {
            assert!(run("reg.exe", &["add", &key, "/v", value, "/t", "REG_SZ", "/d", data, "/f"]), "{value}");
        }
        std::fs::create_dir_all(&fake.roaming).unwrap();
        std::fs::write(fake.roaming.join("settings.ini"), "[x]\r\ny=1\r\n").unwrap();
        std::fs::create_dir_all(fake.local.join("cache")).unwrap();
        std::fs::write(fake.local.join(r"cache\a.bin"), vec![7u8; 1024 * 1024]).unwrap();
        for (value, data) in [("Theme", "dark"), ("Runs", "3")] {
            assert!(run("reg.exe", &["add", &fake.software(), "/v", value, "/t", "REG_SZ", "/d", data, "/f"]));
        }
        let app_text = app.display().to_string();
        assert!(run("reg.exe", &["add", RUN, "/v", &fake.name, "/t", "REG_SZ", "/d", &app_text, "/f"]));
        assert!(run(
            "schtasks.exe",
            &["/create", "/tn", &format!(r"\{}", fake.name), "/tr", &app_text, "/sc", "once", "/st", "23:59", "/f"]
        ));
        fake
    }

    fn program(&self) -> Option<Program> {
        let key = self.name.to_lowercase();
        list_installed_programs()
            .into_iter()
            .find(|p| p.registry_key.as_deref().is_some_and(|k| k.to_lowercase().ends_with(&key)))
    }

    /// Every leftover is where the fake left it.
    fn leftovers_present(&self) -> bool {
        self.roaming.join("settings.ini").exists()
            && self.local.join(r"cache\a.bin").exists()
            && exists_value(&self.software(), "Theme")
            && exists_value(RUN, &self.name)
            && task_exists(&self.name)
    }

    fn leftovers_gone(&self) -> bool {
        !self.roaming.exists()
            && !self.local.exists()
            && !exists_key(&self.software())
            && !exists_value(RUN, &self.name)
            && !task_exists(&self.name)
    }
}

impl Drop for Fake {
    fn drop(&mut self) {
        for dir in [&self.folder, &self.uninstaller, &self.roaming, &self.local] {
            let _ = std::fs::remove_dir_all(dir);
        }
        let _ = run("reg.exe", &["delete", &self.uninstall_key(), "/f"]);
        let _ = run("reg.exe", &["delete", &self.software(), "/f"]);
        let _ = run("reg.exe", &["delete", RUN, "/v", &self.name, "/f"]);
        let _ = run("schtasks.exe", &["/delete", "/tn", &format!(r"\{}", self.name), "/f"]);
    }
}

fn opts() -> UninstallOptions {
    let mut s = Settings::default();
    // No real restore point, ever, from a test.
    s.set_rest("createRestorePoint", json!(false));
    from_settings(&s)
}

/// Uninstalls the fake through its own uninstaller and scans for it.
fn uninstall_and_scan(fake: &Fake) -> ScanResult {
    let program = fake.program().expect("the fake is in the uninstall list");
    let events = Mutex::new(Vec::new());
    uninstall_program(&program.id, &opts(), &|e| events.lock().unwrap().push(e)).unwrap();
    let events = events.into_inner().unwrap();
    assert!(events.iter().any(|e| matches!(e, UninstallEvent::Running { .. })), "{events:?}");
    assert!(events.iter().any(|e| matches!(e, UninstallEvent::Exited { code: Some(0), .. })), "{events:?}");
    assert!(events.contains(&UninstallEvent::Done { code: Some(0), still_installed: Some(false) }), "{events:?}");
    assert!(!fake.folder.exists(), "the uninstaller removed its own folder");

    let req = ScanRequest {
        name: fake.name.clone(),
        publisher: "PruneTest Labs".into(),
        mode: prune_core::leftovers::model::ScanMode::Moderate,
        anchors: Default::default(),
        self_id: Some(program.id.clone()),
        trace: None,
    };
    prune_core::leftovers::scan::run(&req, &opts())
}

/// Exactly the fake's own leftovers, by its unique name.
fn removal_of(fake: &Fake, scan: &ScanResult) -> RemovalRequest {
    let mine = |text: &str| text.to_lowercase().contains(&fake.name.to_lowercase());
    let files: Vec<String> = scan.files.items.iter().filter(|f| mine(&f.path)).map(|f| f.path.clone()).collect();
    let registry_keys: Vec<RegistryTarget> = scan
        .registry_keys
        .items
        .iter()
        .filter(|k| mine(&k.path) || k.value_name.as_deref().is_some_and(mine))
        .map(|k| match &k.value_name {
            Some(v) => RegistryTarget::Value { path: k.path.clone(), value_name: v.clone() },
            None => RegistryTarget::Key(k.path.clone()),
        })
        .collect();
    let scheduled_tasks: Vec<TaskRef> = scan
        .scheduled_tasks
        .items
        .iter()
        .filter(|t| mine(&t.name))
        .map(|t| TaskRef { name: t.name.clone(), path: t.path.clone() })
        .collect();
    RemovalRequest {
        program_name: fake.name.clone(),
        files,
        registry_keys,
        scheduled_tasks,
        destination: Destination::Quarantine,
    }
}

fn remove(fake: &Fake, scan: &ScanResult) -> RemovalOutcome {
    let request = removal_of(fake, scan);
    remove_leftovers(&request, &opts(), &list_installed_programs())
}

#[test]
fn fake_program_round_trip() {
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    redirect();
    let fake = Fake::create();
    assert!(fake.leftovers_present());

    let scan = uninstall_and_scan(&fake);
    let lower = |p: &Path| p.display().to_string().to_lowercase();
    let found = |p: &Path| scan.files.items.iter().find(|f| f.path.to_lowercase() == lower(p));
    assert_eq!(found(&fake.roaming).map(|f| f.confidence), Some(Some(Confidence::Likely)), "{:?}", scan.files.items);
    assert_eq!(found(&fake.local).map(|f| f.confidence), Some(Some(Confidence::Likely)));
    assert!(
        scan.registry_keys
            .items
            .iter()
            .any(|k| k.value_name.is_none() && k.path.to_lowercase().ends_with(&fake.software()[5..].to_lowercase()))
    );
    assert!(
        scan.registry_keys.items.iter().any(|k| k.value_name.as_deref() == Some(fake.name.as_str())
            && k.path.to_lowercase().ends_with(r"currentversion\run")),
        "the Run value as a value, not the shared key"
    );
    assert!(scan.scheduled_tasks.items.iter().any(|t| t.name == fake.name));

    let out = remove(&fake, &scan);
    assert!(
        out.failed_files.is_empty() && out.failed_registry_keys.is_empty(),
        "{:?} {:?}",
        out.failed_files,
        out.failed_registry_keys
    );
    let c = out.counts;
    assert_eq!((c.folder_count, c.file_count, c.registry_key_count, c.registry_value_count), (2, 2, 1, 1));
    let tasks = out.scheduled_tasks.as_ref().unwrap();
    assert_eq!(tasks.removed.len(), 1);
    assert!(fake.leftovers_gone());

    let batch = PathBuf::from(out.batch_dir.as_deref().unwrap());
    Store::system().restore(&batch).unwrap();
    let back = restore_scheduled_task(Path::new(tasks.backup_dir.as_deref().unwrap()));
    assert_eq!(back.restored, 1, "{:?}", back.failed);
    assert!(fake.leftovers_present(), "files, keys, the value and the task are back");
    // The redirected Quarantine, history and stats: made again when next used.
    let _ = std::fs::remove_dir_all(redirect());
}

fn node() -> Option<PathBuf> {
    let found = Command::new("where.exe").arg("node").output().ok()?;
    let first = String::from_utf8_lossy(&found.stdout).lines().next()?.trim().to_owned();
    (!first.is_empty()).then(|| PathBuf::from(first))
}

#[test]
fn three_x_restores_a_4_0_batch() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join(r"..\..\..");
    let Some(node) = node() else { return };
    if !repo.join(r"backend\node_modules").exists() {
        return;
    }
    let _one = SERIAL.lock().unwrap_or_else(|e| e.into_inner());
    redirect();
    let fake = Fake::create();
    let scan = uninstall_and_scan(&fake);
    let out = remove(&fake, &scan);
    assert!(fake.leftovers_gone());
    let batch = out.batch_dir.clone().unwrap();
    let restored = Command::new(node)
        .arg(repo.join(r"native\perf\restore-with-3x.mjs"))
        .arg(&batch)
        .current_dir(&repo)
        .output()
        .unwrap();
    assert!(restored.status.success(), "{}", String::from_utf8_lossy(&restored.stderr));
    assert!(
        fake.roaming.join("settings.ini").exists() && fake.local.join(r"cache\a.bin").exists(),
        "3.x put the files back"
    );
    assert!(
        exists_value(&fake.software(), "Theme") && exists_value(RUN, &fake.name),
        "3.x imported the keys and the value"
    );
    assert!(!Path::new(&batch).exists(), "3.x removes the batch it restored");
    let _ = std::fs::remove_dir_all(redirect());
}
