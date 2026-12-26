//! The screen's work, each on a thread of its own.
use std::path::Path;

use iced::Task;
use prune_core::dialogs::{pick_file, save_file};
use prune_core::winget::{self, Package};

use super::state::Msg;
use crate::disk_map::effects::answered;
use crate::modal::PANICKED;

/// A saved list is a few kilobytes; a much larger file is not one.
const LARGEST_LIST: u64 = 4 * 1024 * 1024;

pub fn look() -> Task<Msg> {
    answered(|| winget::program().is_some(), || false).map(Msg::Looked)
}

pub fn search(number: u64, words: String) -> Task<Msg> {
    let work = move || winget::search(&winget::run, &words);
    answered(work, || Err(PANICKED.into())).map(move |r| Msg::Found(number, r))
}

pub fn show(number: u64, package: Package) -> Task<Msg> {
    let asked = package.clone();
    let work = move || winget::details(&winget::run, &asked);
    answered(work, Default::default).map(move |d| Msg::Shown(number, package.clone(), d))
}

pub fn check(number: u64) -> Task<Msg> {
    let work = || winget::upgrades(&winget::run);
    answered(work, || Err(PANICKED.into())).map(move |r| Msg::Checked(number, r))
}

pub fn upgrade(package: Package) -> Task<Msg> {
    let asked = package.clone();
    let work = move || winget::upgrade(&winget::run, &asked);
    let panicked = || winget::Outcome::Failed(PANICKED.into());
    answered(work, panicked).map(move |o| Msg::Installed(package.clone(), o))
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

pub fn pick_list() -> Task<Msg> {
    let work = || {
        let Some(path) = pick_file(&[("winget list", "*.json"), ("All files", "*.*")])? else { return Ok(None) };
        let path = Path::new(&path);
        if std::fs::metadata(path).map_err(|e| e.to_string())?.len() > LARGEST_LIST {
            return Err("This is not a list saved by winget.".to_owned());
        }
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        Ok(Some((file_name(path), winget::parse_list(&text)?)))
    };
    answered(work, || Err(PANICKED.into())).map(Msg::Opened)
}

pub fn pick_save() -> Task<Msg> {
    let work = || {
        let Some(path) = save_file("my-apps.json", &[("JSON", "*.json")])? else { return Ok(None) };
        let path = Path::new(&path);
        let count = winget::save(&winget::run, path)?;
        Ok(Some((file_name(path), count)))
    };
    answered(work, || Err(PANICKED.into())).map(Msg::Saved)
}

pub fn install(package: Package) -> Task<Msg> {
    let asked = package.clone();
    let work = move || winget::install(&winget::run, &asked);
    let panicked = || winget::Outcome::Failed(PANICKED.into());
    answered(work, panicked).map(move |o| Msg::Installed(package.clone(), o))
}
