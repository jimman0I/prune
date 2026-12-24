//! The work of Settings: what Windows holds about Prune, the network's one
//! question, files and folders. Each piece runs on a thread of its own, once the
//! runtime runs its task.
use std::path::Path;
use std::sync::Arc;

use iced::Task;
use prune_core::clean::actions::cookie_domains::{cookie_db_paths, list_domains};
use prune_core::clean::cleaner_import::import_file;
use prune_core::clean::report;
use prune_core::clean::rules::load_all;
use prune_core::clean::scheduler::Scheduler;
use prune_core::clean::user_rules::{
    imported_dir, list_imported_in, load_user_rules, remove_imported_in, save_imported_in,
};
use prune_core::disk::saved::Library;
use prune_core::integration::{Place, explorer_menu, run_as_admin, start_with_windows};
use prune_core::updates::{self, Found};
use serde_json::Value;

use super::state::{How, Import, Msg, Ran};
use crate::deep_clean::state::VERSION;
use crate::disk_map::effects::answered;
use crate::modal::PANICKED;

type Answer<T> = Result<T, String>;

fn run<T: Send + 'static>(work: impl FnOnce() -> Answer<T> + Send + 'static) -> Task<Answer<T>> {
    answered(work, || Err(PANICKED.into()))
}

fn place<T>(done: Result<T, prune_core::integration::Refused>) -> Answer<T> {
    done.map_err(|why| why.to_string())
}

pub fn read_sign_in() -> Task<Msg> {
    run(|| Ok(start_with_windows::status(&Place::system()))).map(|got| Msg::SignIn(How::Read, got))
}

pub fn set_sign_in(enabled: bool, minimized: bool) -> Task<Msg> {
    run(move || place(start_with_windows::set(&Place::system(), enabled, minimized)))
        .map(|got| Msg::SignIn(How::Changed, got))
}

pub fn read_menu(language: String) -> Task<Msg> {
    run(move || Ok(explorer_menu::status(&Place::system(), &language))).map(|got| Msg::Menu(How::Read, got))
}

pub fn set_menu(on: bool, language: String) -> Task<Msg> {
    run(move || place(explorer_menu::set(&Place::system(), on, &language))).map(|got| Msg::Menu(How::Changed, got))
}

/// The menu speaks the new language, when it is there at all.
pub fn translate_menu(language: String) -> Task<Msg> {
    run(move || {
        let place = Place::system();
        // A menu that could not be written anew keeps its words.
        let _ = explorer_menu::repair(&place, &language);
        Ok(explorer_menu::status(&place, &language))
    })
    .map(|got| Msg::Menu(How::Read, got))
}

pub fn read_admin() -> Task<Msg> {
    run(|| Ok(run_as_admin::status(&Place::system()))).map(|got| Msg::Admin(How::Read, got))
}

pub fn set_admin(on: bool) -> Task<Msg> {
    run(move || place(run_as_admin::set(&Place::system(), on))).map(|got| Msg::Admin(How::Changed, got))
}

pub fn read_task(automation: Value) -> Task<Msg> {
    run(move || crate::schedule::task_status(&automation)).map(|got| Msg::Task(How::Read, got))
}

pub fn set_task(on: bool, automation: Value) -> Task<Msg> {
    run(move || crate::schedule::set_task(on, &automation)).map(|got| Msg::Task(How::Changed, got))
}

/// How the schedule went last, with Prune open and with it closed.
pub fn read_ran() -> Task<Msg> {
    let read = || {
        let now = i64::try_from(crate::app::unix_ms()).unwrap_or(i64::MAX);
        let status = Scheduler::system(Box::new(crate::schedule::delegates)).status(now);
        Ran { result: status.last_result, by_windows: status.delegated_to_task, closed: report::latest_run() }
    };
    answered(read, Ran::default).map(|ran| Msg::Ran(Box::new(ran)))
}

pub fn read_scans() -> Task<Msg> {
    let read = || {
        let (scans, bytes) = Library::system().list_auto(None);
        (scans.len(), bytes)
    };
    answered(read, || (0, 0)).map(|(count, bytes)| Msg::Scans(count, bytes))
}

pub fn delete_scans() -> Task<Msg> {
    run(|| {
        let library = Library::system();
        library.delete_auto();
        // It deletes what it can: what is left could not be.
        let left = library.list_auto(None).0.len();
        if left == 0 { Ok(()) } else { Err(format!("{left} of them are in use.")) }
    })
    .map(Msg::ScansDeleted)
}

pub fn check_update() -> Task<Msg> {
    run(|| updates::check(VERSION)).map(Msg::Checked)
}

pub fn open_download(found: Found) -> Task<Msg> {
    run(move || updates::open_page(&found)).map(Msg::Opened)
}

pub fn read_cleaners() -> Task<Msg> {
    answered(|| list_imported_in(&imported_dir()), Vec::new).map(Msg::Cleaners)
}

/// Asks for a cleaner file and takes from it what can be used.
pub fn pick_cleaner() -> Task<Msg> {
    let work = || {
        let failed = |why: String| Some(Err(("failed".to_owned(), why)));
        match prune_core::dialogs::pick_file(&[("*.xml", "*.xml")]) {
            Ok(None) => None,
            Ok(Some(path)) => Some(import_into(&imported_dir(), Path::new(&path))),
            Err(why) => failed(why),
        }
    };
    answered(work, || Some(Err(("failed".into(), PANICKED.into())))).map(Msg::Imported)
}

/// One cleaner file into the folder imported cleaners are kept in.
pub fn import_into(dir: &Path, file: &Path) -> Result<Import, (String, String)> {
    let cleaner = import_file(file).map_err(|e| (e.code.to_owned(), e.message))?;
    let kept = !cleaner.rules.is_empty();
    if kept {
        let source = file.file_name().unwrap_or_default().to_string_lossy();
        save_imported_in(dir, &cleaner, &source, crate::app::unix_ms())
            .map_err(|e| ("failed".to_owned(), e.to_string()))?;
    }
    Ok(Import { label: cleaner.label, kept, report: cleaner.report })
}

pub fn remove_cleaner(id: String) -> Task<Msg> {
    run(move || remove_imported_in(&imported_dir(), &id).map(|_| ()).map_err(|e| e.to_string()))
        .map(Msg::CleanerRemoved)
}

pub fn scan_cookies() -> Task<Msg> {
    run(|| {
        let rules = load_all(load_user_rules()).map_err(|e| e.to_string())?;
        Ok(Arc::new(list_domains(&cookie_db_paths(&rules))))
    })
    .map(Msg::Cookies)
}

pub fn run_test() -> Task<Msg> {
    let panicked = || prune_core::self_test::Outcome { error: Some(PANICKED.into()), ..Default::default() };
    answered(prune_core::self_test::run, panicked).map(Msg::Tested)
}
