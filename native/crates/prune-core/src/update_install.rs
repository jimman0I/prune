//! Downloading a newer Prune and handing over to its installer (3.x
//! `electron/updater.cjs` and electron-updater's Windows half).
//!
//! It asks for exactly two files of the release the person was offered:
//! `latest.yml`, which names the installer and its SHA-512, and that installer.
//! Both come from Prune's own releases over HTTPS; nothing in the answer can
//! name another place. The installer is checked against the digest through a
//! handle that keeps anyone else from changing the file, and that handle stays
//! open until the installer has been started.
//!
//! The installer runs silently (`--updated /S`), which is how 3.x's updater ran
//! it: it finds where Prune is installed, asks Windows itself when that is for
//! every user, and shows no page.
use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::Duration;

use crate::digest::{self, Hasher};
use crate::http::Part;
use crate::updates::parse_version;

const DOWNLOADS: &str = "https://github.com/jimman0I/prune/releases/download/";
const TIMEOUT: Duration = Duration::from_secs(30);
/// Longer than any `latest.yml`.
const MOST_WORDS: u64 = 64 * 1024;
/// Far more than Prune's installer has ever been.
const MOST_INSTALLER: u64 = 512 * 1024 * 1024;
/// What the installer leaves beside Prune.exe: this copy was installed.
const UNINSTALLER: &str = "Uninstall Prune.exe";

/// Whether this Prune is one an installer can replace. A copy that was unzipped
/// or built here is not: it is offered the download page.
pub fn is_installed(exe: &Path) -> bool {
    exe.parent().is_some_and(|dir| dir.join(UNINSTALLER).is_file())
}

pub fn this_copy_is_installed() -> bool {
    std::env::current_exe().is_ok_and(|exe| is_installed(&exe))
}

/// `%LOCALAPPDATA%\Prune\updates`.
pub fn folder() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default().join("Prune").join("updates")
}

/// What `latest.yml` says of the release.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Offer {
    pub version: String,
    pub file: String,
    pub sha512: String,
}

/// Reads `latest.yml` as electron-builder writes it: plain `key: value` lines at
/// the start of a line. The installer's name has to be the one Prune's
/// installers have, so it can be neither a path nor an address.
pub fn parse_offer(text: &str) -> Option<Offer> {
    let of = |key: &str| {
        let line = text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(": "))?;
        Some(line.trim().trim_matches(['\'', '"']).to_owned())
    };
    let (version, file, sha512) = (of("version")?, of("path")?, of("sha512")?);
    parse_version(&version).filter(|_| !version.starts_with('v'))?;
    let digest = sha512.len() == 88 && sha512.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b));
    (digest && file == format!("Prune-Setup-{version}.exe")).then_some(Offer { version, file, sha512 })
}

/// An installer that is the one the release names, and cannot be changed while
/// this is held.
#[derive(Debug)]
pub struct Ready {
    pub version: String,
    pub path: PathBuf,
    _held: File,
}

/// How a file is asked for: the address, the most it may hold, and what to do
/// with each part (its bytes, and the whole length when it is known).
pub type Fetch<'a> = &'a dyn Fn(&str, u64, &mut Part) -> Result<u16, String>;

/// Over the network, as [`crate::http`] does it.
pub fn over_https(url: &str, most: u64, part: &mut Part) -> Result<u16, String> {
    let agent = concat!("Prune/", env!("CARGO_PKG_VERSION"));
    crate::http::stream(url, agent, "*/*", TIMEOUT, most, part)
}

/// Opened so that nobody can write to it, replace it or delete it meanwhile.
#[cfg(windows)]
fn hold(path: &Path) -> std::io::Result<File> {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_SHARE_READ: u32 = 1;
    std::fs::OpenOptions::new().read(true).share_mode(FILE_SHARE_READ).open(path)
}

#[cfg(not(windows))]
fn hold(path: &Path) -> std::io::Result<File> {
    File::open(path)
}

fn verified(offer: &Offer, path: PathBuf) -> Result<Ready, String> {
    let mut held = hold(&path).map_err(|e| e.to_string())?;
    let digest = Hasher::sha512().and_then(|h| digest::of(h, &mut held)).ok_or("The download could not be checked.")?;
    if digest::base64(&digest) != offer.sha512 {
        return Err("The download is not the file the release names (its SHA-512 is different). It was not run.".into());
    }
    Ok(Ready { version: offer.version.clone(), path, _held: held })
}

fn answered(status: u16) -> Result<(), String> {
    if (200..300).contains(&status) { Ok(()) } else { Err(format!("GitHub answered {status}.")) }
}

/// Tidying up and downloading use the same folder.
static FOLDER: Mutex<()> = Mutex::new(());

/// Downloads `version` into `dir` and checks it. `percent` hears how far it is.
/// A release that turns out to be another version is not installed.
pub fn prepare(version: &str, dir: &Path, fetch: Fetch, percent: &dyn Fn(u8)) -> Result<Ready, String> {
    if parse_version(version).is_none() || version.starts_with('v') {
        return Err("That is not a version Prune can install.".into());
    }
    let reach = |why: String| format!("Couldn't reach GitHub: {why}");
    let address = |file: &str| format!("{DOWNLOADS}v{version}/{file}");

    let mut words = Vec::new();
    let status = fetch(&address("latest.yml"), MOST_WORDS, &mut |part, _| {
        words.extend_from_slice(part);
        Ok(())
    });
    answered(status.map_err(reach)?)?;
    let offer = parse_offer(&String::from_utf8_lossy(&words))
        .ok_or("The release's latest.yml was not one Prune could read.")?;
    if offer.version != version {
        let offered = &offer.version;
        return Err(format!("GitHub is offering {offered}, not {version}. Check for updates again to see it."));
    }

    let _one = FOLDER.lock().unwrap_or_else(|e| e.into_inner());
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = dir.join(&offer.file);
    // Downloaded before, and still what it should be.
    if path.is_file()
        && let Ok(ready) = verified(&offer, path.clone())
    {
        percent(100);
        return Ok(ready);
    }
    let partial = dir.join(format!("{}.part", offer.file));
    let mut file = File::create(&partial).map_err(|e| e.to_string())?;
    let (mut got, mut said) = (0u64, None);
    let status = fetch(&address(&offer.file), MOST_INSTALLER, &mut |part, whole| {
        file.write_all(part).map_err(|e| e.to_string())?;
        got += part.len() as u64;
        let now = whole.filter(|w| *w > 0).map(|w| (got.min(w) * 100 / w) as u8);
        if now.is_some() && now != said {
            said = now;
            percent(now.unwrap_or_default());
        }
        Ok(())
    });
    let done = status.map_err(reach).and_then(answered);
    let done = done.and_then(|()| file.sync_all().map_err(|e| e.to_string()));
    drop(file);
    let moved = done.and_then(|()| std::fs::rename(&partial, &path).map_err(|e| e.to_string()));
    if moved.is_err() {
        let _ = std::fs::remove_file(&partial);
    }
    moved?;
    let ready = verified(&offer, path.clone());
    if ready.is_err() {
        let _ = std::fs::remove_file(&path);
    }
    ready
}

/// The installer's own words for "an update": the ones electron-updater used.
pub fn arguments(open_after: bool) -> Vec<&'static str> {
    let mut out = vec!["--updated", "/S"];
    if open_after {
        out.push("--force-run");
    }
    out
}

/// Starts the installer, which waits for Prune to close. The caller closes it.
pub fn launch(ready: &Ready, open_after: bool) -> Result<(), String> {
    std::process::Command::new(&ready.path)
        .args(arguments(open_after))
        .spawn()
        .map(drop)
        .map_err(|e| format!("The installer could not be started: {e}"))
}

/// Deletes the installers of updates already installed: this folder, and the
/// one 3.x's updater and the installer itself keep a copy in. One that is still
/// running stays until the next start.
pub fn tidy() {
    let _one = FOLDER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(local) = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()) else { return };
    for dir in [folder(), PathBuf::from(local).join("prune-desktop-updater")] {
        let _ = std::fs::remove_dir_all(dir);
    }
}
