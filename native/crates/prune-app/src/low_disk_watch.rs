//! Looks at the drives while Prune is open or in the tray and tells of one that
//! is running out (3.x `services/lowDiskWatch.js`). On a thread of its own that
//! sleeps between looks; the window is not woken.
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use prune_core::low_disk::{LowDrive, Told, find, look, message, percent, told_file};
use prune_core::notify::{self, Shown};
use prune_core::settings::{self, SizeUnits};

const FIRST: Duration = Duration::from_secs(60);
const EVERY: Duration = Duration::from_secs(5 * 60);

/// Whether Prune is the window being used: the Dashboard says it there already.
pub type InFront = Arc<AtomicBool>;

/// Today by the clock on the wall, `2026-10-03`.
fn today() -> String {
    use prune_core::clean::schedule::{LocalZone, Zone};
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    let now = LocalZone.civil(since.map_or(0, |d| i64::try_from(d.as_millis()).unwrap_or(i64::MAX)));
    format!("{:04}-{:02}-{:02}", now.year, now.month, now.day)
}

/// What a look asks of the PC; the tests put their own there.
pub struct Eyes<'a> {
    pub low: &'a dyn Fn(u8) -> Vec<LowDrive>,
    pub tell: &'a mut dyn FnMut(&str, &str) -> bool,
    pub today: String,
}

/// One look, with the settings as they are on the disk now.
pub fn once(settings_file: &Path, told_at: &Path, in_front: &InFront, told: &mut Told, eyes: Eyes) {
    let settings = settings::load(settings_file);
    let low = (eyes.low)(percent(settings.rest.get("lowDiskWarning")));
    let units: SizeUnits = settings.size_units;
    look(&low, &eyes.today, told_at, told, |drive| {
        let (title, body) = message(drive, units);
        !in_front.load(Ordering::Relaxed) && (eyes.tell)(&title, &body)
    });
}

/// Starts looking, until the process ends. `open` brings the window back.
pub fn start(settings_file: PathBuf, in_front: InFront, open: impl Fn() + Clone + Send + 'static) {
    let watch = move || {
        #[cfg(windows)]
        let _mta = prune_core::programs::loader::KeepMta::hold();
        let mut told = Told::new();
        // One per drive is enough to be told of a click.
        let mut shown: Vec<Shown> = Vec::new();
        std::thread::sleep(FIRST);
        loop {
            let mut tell = |title: &str, body: &str| match notify::show(title, body, open.clone()) {
                Ok(toast) => {
                    shown.truncate(25);
                    shown.insert(0, toast);
                    true
                }
                Err(_) => false,
            };
            once(
                &settings_file,
                &told_file(),
                &in_front,
                &mut told,
                Eyes { low: &find, tell: &mut tell, today: today() },
            );
            std::thread::sleep(EVERY);
        }
    };
    let _ = std::thread::Builder::new().name("low-disk".into()).spawn(watch);
}
