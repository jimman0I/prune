//! Storage watch's daily look, on a thread of its own that sleeps between
//! tries. It runs only when the person switched it on, once a day, while the PC
//! is idle and plugged in, and never asks for administrator rights.
use std::path::PathBuf;
use std::time::Duration;

use prune_core::notify::{self, Shown};
use prune_core::settings::{self, Settings};
use prune_core::storage_watch::{self, Config, Grown, History};
use prune_core::{data_dirs, i18n::Catalog, interface};

const FIRST: Duration = Duration::from_secs(2 * 60);
const EVERY: Duration = Duration::from_secs(10 * 60);
/// No more notifications than this from one look.
const TOLD_AT_MOST: usize = 3;

/// The notification for a folder that grew: `(title, body)`.
pub fn message(one: &Grown, settings: &Settings, c: &Catalog) -> (String, String) {
    let size = prune_core::programs::view::format_bytes(Some(one.bytes), settings.size_units);
    let args =
        [("folder", one.folder.clone().into()), ("size", size.into()), ("date", storage_watch::date(one.since).into())];
    (c.t("storageWatch.toastTitle", &[]), c.t("storageWatch.toast", &args))
}

/// Looks if a look is owed, and gives what is worth telling.
fn once(settings: &Settings) -> Vec<Grown> {
    if settings.rest.get(interface::STORAGE_WATCH) != Some(&true.into()) {
        return Vec::new();
    }
    let config = Config::read(settings.rest.get(storage_watch::SETTING));
    let file = data_dirs::storage_watch_file();
    let mut history = History::load(&file);
    let today = storage_watch::today();
    if !config.due(&history, today) || !storage_watch::quiet_now() {
        return Vec::new();
    }
    history.add(storage_watch::take(&config.paths(), today));
    let news = history.news(&config);
    // Not kept, it would be looked and told again in ten minutes.
    if history.save(&file).is_err() { Vec::new() } else { news }
}

/// Starts looking, until the process ends. `open` brings the window back.
pub fn start(settings_file: PathBuf, open: impl Fn() + Clone + Send + 'static) {
    let watch = move || {
        #[cfg(windows)]
        let _mta = prune_core::programs::loader::KeepMta::hold();
        let mut shown: Vec<Shown> = Vec::new();
        std::thread::sleep(FIRST);
        loop {
            let settings = settings::load(&settings_file);
            let catalog = Catalog::load(&settings.language);
            for one in once(&settings).iter().take(TOLD_AT_MOST) {
                let (title, body) = message(one, &settings, &catalog);
                if let Ok(toast) = notify::show(&title, &body, open.clone()) {
                    shown.truncate(10);
                    shown.insert(0, toast);
                }
            }
            std::thread::sleep(EVERY);
        }
    };
    let _ = std::thread::Builder::new().name("storage-watch".into()).spawn(watch);
}
