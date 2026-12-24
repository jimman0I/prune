//! An update's download and what the installer leaves for Prune (3.x
//! `updater.test.cjs`, `installerQuit.test.cjs`, `installerChoices.test.js`).
//! Nothing is asked of the network and no installer is run.
#![cfg(windows)]
use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, SystemTime};

use prune_core::digest::{self, Hasher};
use prune_core::http::Part;
use prune_core::settings::{self, Settings};
use prune_core::update_install::{arguments, is_installed, launch, parse_offer, prepare};
use prune_core::{installer_choices, installer_quit};
use serde_json::{Value, json};

struct Folder(PathBuf);
impl Folder {
    fn new(tag: &str) -> Folder {
        let nanos = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).unwrap().as_nanos();
        let dir = std::env::temp_dir().join(format!("PruneTest-update-{tag}-{nanos:x}"));
        std::fs::create_dir(&dir).unwrap();
        Folder(dir)
    }
    fn files(&self) -> Vec<String> {
        let mut names: Vec<_> =
            std::fs::read_dir(&self.0).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
        names.sort();
        names
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const INSTALLER: &[u8] = b"MZ not really an installer, only something to download";
const NAME: &str = "Prune-Setup-4.1.0.exe";

fn sha512(bytes: &[u8]) -> String {
    digest::base64(&digest::of(Hasher::sha512().unwrap(), &mut &bytes[..]).unwrap())
}

/// As electron-builder writes it.
fn latest(version: &str, file: &str, sha: &str) -> String {
    format!(
        "version: {version}\nfiles:\n  - url: {file}\n    sha512: {sha}\n    size: 54\npath: {file}\nsha512: {sha}\n\
         releaseDate: '2026-12-06T21:21:36.734Z'\n"
    )
}

/// A release that answers with `yml` and `exe`; what was asked for is noted.
struct Release {
    yml: (u16, String),
    exe: (u16, Vec<u8>),
    asked: RefCell<Vec<String>>,
}
impl Release {
    fn good() -> Release {
        Release {
            yml: (200, latest("4.1.0", NAME, &sha512(INSTALLER))),
            exe: (200, INSTALLER.to_vec()),
            asked: RefCell::default(),
        }
    }
    fn prepare(&self, version: &str, dir: &Folder) -> Result<prune_core::update_install::Ready, String> {
        self.heard(version, dir).0
    }
    fn heard(&self, version: &str, dir: &Folder) -> (Result<prune_core::update_install::Ready, String>, Vec<u8>) {
        let heard = RefCell::new(Vec::new());
        let fetch = |url: &str, _: u64, part: &mut Part| {
            self.asked.borrow_mut().push(url.to_owned());
            let (status, body) =
                if url.ends_with(".yml") { (self.yml.0, self.yml.1.as_bytes()) } else { (self.exe.0, &self.exe.1[..]) };
            for some in body.chunks(20) {
                part(some, Some(body.len() as u64))?;
            }
            Ok(status)
        };
        let done = prepare(version, &dir.0, &fetch, &|p| heard.borrow_mut().push(p));
        (done, heard.into_inner())
    }
}

#[test]
fn the_installer_of_the_release_is_downloaded_checked_and_held() {
    let dir = Folder::new("good");
    let release = Release::good();
    let (ready, heard) = release.heard("4.1.0", &dir);
    let ready = ready.unwrap();
    assert_eq!((ready.version.as_str(), &ready.path), ("4.1.0", &dir.0.join(NAME)));
    assert_eq!(heard.last(), Some(&100));
    assert!(heard.is_sorted(), "{heard:?}");
    let from = "https://github.com/jimman0I/prune/releases/download/v4.1.0/";
    assert_eq!(*release.asked.borrow(), [format!("{from}latest.yml"), format!("{from}{NAME}")]);
    assert_eq!(dir.files(), [NAME]);
    // Between the check and the start nobody can put something else in its place.
    assert!(std::fs::write(&ready.path, "other").is_err());
    assert!(std::fs::remove_file(&ready.path).is_err());
    drop(ready);

    // Asked again, the file on the disk serves, after the same check.
    release.asked.borrow_mut().clear();
    release.prepare("4.1.0", &dir).unwrap();
    assert_eq!(release.asked.borrow().len(), 1);
    std::fs::write(dir.0.join(NAME), "something else").unwrap();
    release.prepare("4.1.0", &dir).unwrap();
    assert_eq!(std::fs::read(dir.0.join(NAME)).unwrap(), INSTALLER);
}

#[test]
fn what_is_not_the_release_s_file_is_refused_and_removed() {
    let dir = Folder::new("bad");
    let mut release = Release::good();
    release.exe.1 = b"MZ another program".to_vec();
    assert!(release.prepare("4.1.0", &dir).unwrap_err().contains("SHA-512 is different"));
    release.exe = (404, b"Not Found".to_vec());
    assert_eq!(release.prepare("4.1.0", &dir).unwrap_err(), "GitHub answered 404.");
    assert!(dir.files().is_empty(), "{:?}", dir.files());
    let mut release = Release::good();
    release.yml = (200, latest("4.2.0", "Prune-Setup-4.2.0.exe", &sha512(INSTALLER)));
    let why = release.prepare("4.1.0", &dir).unwrap_err();
    assert_eq!(why, "GitHub is offering 4.2.0, not 4.1.0. Check for updates again to see it.");
    assert_eq!(release.asked.borrow().len(), 1, "its installer was never asked for");
    let gone = |_: &str, _: u64, _: &mut Part| Err("no network".into());
    assert_eq!(prepare("4.1.0", &dir.0, &gone, &|_| {}).unwrap_err(), "Couldn't reach GitHub: no network");
}

#[test]
fn only_a_plain_version_is_asked_for() {
    let dir = Folder::new("version");
    let release = Release::good();
    for bad in ["", "4.1", "v4.1.0", "4.1.0-beta", "4.1.0/../../x"] {
        assert_eq!(release.prepare(bad, &dir).unwrap_err(), "That is not a version Prune can install.", "{bad}");
    }
    assert!(release.asked.borrow().is_empty());
}

#[test]
fn latest_yml_can_only_name_prunes_own_installer() {
    let sha = sha512(b"x");
    assert_eq!(parse_offer(&latest("4.1.0", NAME, &sha)).unwrap().file, NAME);
    assert!(parse_offer(&latest("4.1.0", NAME, &sha).replace('\n', "\r\n")).is_some());
    for file in ["https://example.com/a.exe", r"..\a.exe", "Prune-Setup-4.0.0.exe", "../Prune-Setup-4.1.0.exe"] {
        assert_eq!(parse_offer(&latest("4.1.0", file, &sha)), None, "{file}");
    }
    assert_eq!(parse_offer(&latest("4.1.0", NAME, "abc")), None);
    assert_eq!(parse_offer(&latest("nightly", NAME, &sha)), None);
    assert_eq!(parse_offer(""), None);
}

#[test]
fn the_installer_is_told_what_3x_told_it() {
    assert_eq!(arguments(true), ["--updated", "/S", "--force-run"]);
    assert_eq!(arguments(false), ["--updated", "/S"]);
    let dir = Folder::new("installed");
    let exe = dir.0.join("Prune.exe");
    assert!(!is_installed(&exe), "unzipped");
    std::fs::write(dir.0.join("Uninstall Prune.exe"), "").unwrap();
    assert!(is_installed(&exe));
}

#[test]
fn an_installer_that_asks_is_heard_once_and_an_old_request_is_not() {
    let dir = Folder::new("quit");
    let flag = dir.0.join(installer_quit::FLAG);
    let hour = Duration::from_secs(3600);
    std::fs::write(&flag, "quit").unwrap();
    assert!(!installer_quit::asked(&dir.0, SystemTime::now() + hour), "from before this start");
    assert!(!flag.exists());

    let (tx, rx) = mpsc::channel();
    installer_quit::watch(dir.0.clone(), move || tx.send(()).unwrap());
    std::thread::sleep(Duration::from_millis(100));
    std::fs::write(dir.0.join("settings.json"), "{}").unwrap();
    assert!(rx.recv_timeout(Duration::from_millis(200)).is_err(), "some other file");
    std::fs::write(&flag, "quit").unwrap();
    rx.recv_timeout(Duration::from_secs(5)).expect("the request was heard");
    assert!(!flag.exists());
}

#[test]
fn the_installer_s_choices_are_taken_once_and_nothing_else_is() {
    let dir = Folder::new("choices");
    let file = dir.0.join("settings.json");
    let choices = dir.0.join(installer_choices::FILE);
    let take = |text: &str| {
        std::fs::write(&choices, text).unwrap();
        let mut s = Settings::default();
        s.language = "de".into();
        let applied = installer_choices::apply(&file, &mut s);
        assert!(!choices.exists(), "{text}");
        (applied, s.language.clone(), s.rest.get("updateCheck").cloned())
    };
    let untouched = Settings::default().rest.get("updateCheck").cloned();
    assert_eq!(take(r#"{"updateCheck":true,"language":"el"}"#), (true, "el".into(), Some(json!(true))));
    let saved = settings::load(&file);
    assert_eq!((saved.language.as_str(), saved.rest.get("updateCheck")), ("el", Some(&Value::Bool(true))));
    assert_eq!(take("\u{feff}{\"language\":\"pt-BR\",\"theme\":\"light\"}"), (true, "pt-BR".into(), untouched.clone()));
    for useless in ["", "{", r#"{"language":"xx","updateCheck":"yes"}"#, "[1]"] {
        assert_eq!(take(useless), (false, "de".into(), untouched.clone()), "{useless}");
    }
    assert!(!installer_choices::apply(&file, &mut Settings::default()), "no installer has run");
}

/// Windows starts a file that is held against changes. The "installer" is a copy
/// of a system tool that only prints that it does not know these arguments.
#[test]
fn the_held_installer_can_be_started() {
    let dir = Folder::new("start");
    let mut release = Release::good();
    let tool = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join(r"System32\whoami.exe");
    release.exe.1 = std::fs::read(tool).unwrap();
    release.yml.1 = latest("4.1.0", NAME, &sha512(&release.exe.1));
    let ready = release.prepare("4.1.0", &dir).unwrap();
    launch(&ready, false).unwrap();
    drop(ready);
    // It is gone in a moment; the folder can only be removed once it is.
    let gone = (0..50).any(|_| {
        std::thread::sleep(Duration::from_millis(100));
        std::fs::remove_file(dir.0.join(NAME)).is_ok()
    });
    assert!(gone, "the tool ended");
}
