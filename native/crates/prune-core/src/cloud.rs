//! Where the cloud services keep their folders on this PC, and which of them
//! the Organizer may sort. Windows says (the sync roots a service registers),
//! the service says (its own settings), and the usual names are a second check.

use std::path::{Path, PathBuf};

use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    OneDrive,
    Dropbox,
    GoogleDrive,
    ICloud,
    /// A sync root of a service Prune does not know by name.
    Other,
}

/// One folder a service keeps in step.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    pub service: Service,
    pub path: PathBuf,
}

/// The services sorting has been tried on with a real account: a move downloads
/// nothing, Undo puts all of it back and nothing appears twice.
pub const PASSED: &[Service] = &[Service::Dropbox];

/// The services named in `PRUNE_CLOUD_TRIAL`, to run that check on.
pub fn trial(list: &str) -> Vec<Service> {
    let one = |word: &str| match word.trim().to_lowercase().as_str() {
        "onedrive" => Some(Service::OneDrive),
        "dropbox" => Some(Service::Dropbox),
        "googledrive" => Some(Service::GoogleDrive),
        "icloud" => Some(Service::ICloud),
        _ => None,
    };
    list.split(',').filter_map(one).collect()
}

/// The services whose folders may be sorted when picked.
pub fn open_services() -> Vec<Service> {
    let mut out = PASSED.to_vec();
    out.extend(std::env::var("PRUNE_CLOUD_TRIAL").map(|list| trial(&list)).unwrap_or_default());
    out
}

/// The service a folder's own name points to.
pub fn service_named(name: &str) -> Option<Service> {
    let name = name.to_lowercase();
    match name.as_str() {
        n if n.starts_with("onedrive") => Some(Service::OneDrive),
        n if n == "dropbox" || n.starts_with("dropbox (") => Some(Service::Dropbox),
        "google drive" | "my drive" => Some(Service::GoogleDrive),
        "iclouddrive" | "icloud drive" => Some(Service::ICloud),
        _ => None,
    }
}

fn lower(path: &Path) -> String {
    let text = path.to_string_lossy().to_lowercase();
    text.strip_prefix(r"\\?\").unwrap_or(&text).trim_end_matches(['\\', '/']).replace('/', "\\")
}

/// The service that keeps `path` in step, if one does.
pub fn service_of(path: &Path, places: &[Place]) -> Option<Service> {
    let text = lower(path);
    let known = places.iter().find(|p| {
        let root = lower(&p.path);
        text.strip_prefix(&root).is_some_and(|rest| rest.is_empty() || rest.starts_with('\\'))
    });
    let by_name = || path.components().find_map(|c| service_named(&c.as_os_str().to_string_lossy()));
    known.map(|p| p.service).or_else(by_name)
}

/// The programs that carry a service's changes to the other devices.
fn programs(service: Service) -> &'static [&'static str] {
    match service {
        Service::OneDrive => &["onedrive"],
        Service::Dropbox => &["dropbox"],
        Service::GoogleDrive => &["googledrivefs"],
        Service::ICloud => &["iclouddrive", "iclouddrivefileprovider", "icloudservices"],
        Service::Other => &[],
    }
}

/// Whether one of the running programs is the service's. An unknown service is
/// taken to be running: nothing can be said about it.
pub fn is_running<'a>(service: Service, running: impl IntoIterator<Item = &'a str>) -> bool {
    let names = programs(service);
    names.is_empty() || running.into_iter().any(|r| names.iter().any(|n| r.eq_ignore_ascii_case(n)))
}

/// The folders in Dropbox's `info.json`.
pub fn dropbox_paths(info: &str) -> Vec<PathBuf> {
    let Ok(Value::Object(accounts)) = serde_json::from_str(info) else { return Vec::new() };
    accounts.values().filter_map(|a| a.get("path")?.as_str()).map(PathBuf::from).collect()
}

/// Every cloud folder this PC knows of.
#[cfg(windows)]
pub fn places() -> Vec<Place> {
    use crate::winreg::{Key, Root};

    let mut out = Vec::new();
    let mut add = |service: Service, path: PathBuf| {
        if path.is_absolute() && !out.iter().any(|p: &Place| p.path == path) {
            out.push(Place { service, path });
        }
    };
    // What Windows was told by each service.
    let manager = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Explorer\SyncRootManager";
    if let Some(roots) = Key::open(Root::LocalMachine, manager) {
        for name in roots.subkey_names() {
            let provider = name.split('!').next().unwrap_or_default().to_lowercase();
            let service = match provider.as_str() {
                p if p.starts_with("onedrive") => Service::OneDrive,
                p if p.starts_with("dropbox") => Service::Dropbox,
                p if p.starts_with("google") => Service::GoogleDrive,
                p if p.starts_with("icloud") => Service::ICloud,
                _ => Service::Other,
            };
            let Some(paths) = roots.open_sub(&format!(r"{name}\UserSyncRoots")) else { continue };
            for value in paths.value_names() {
                if let Some(path) = paths.string(&value) {
                    add(service, PathBuf::from(path));
                }
            }
        }
    }
    let var = |name: &str| std::env::var_os(name).map(PathBuf::from);
    for folder in [var("APPDATA"), var("LOCALAPPDATA")].into_iter().flatten() {
        let info = std::fs::read_to_string(folder.join("Dropbox").join("info.json")).unwrap_or_default();
        for path in dropbox_paths(&info) {
            add(Service::Dropbox, path);
        }
    }
    for path in ["OneDrive", "OneDriveConsumer", "OneDriveCommercial"].iter().filter_map(|n| var(n)) {
        add(Service::OneDrive, path);
    }
    let accounts = r"Software\Microsoft\OneDrive\Accounts";
    if let Some(key) = Key::open(Root::CurrentUser, accounts) {
        for name in key.subkey_names() {
            if let Some(path) = key.open_sub(&name).and_then(|k| k.string("UserFolder")) {
                add(Service::OneDrive, PathBuf::from(path));
            }
        }
    }
    if let Some(path) = var("USERPROFILE").map(|home| home.join("iCloudDrive"))
        && path.is_dir()
    {
        add(Service::ICloud, path);
    }
    out
}

#[cfg(not(windows))]
pub fn places() -> Vec<Place> {
    Vec::new()
}
