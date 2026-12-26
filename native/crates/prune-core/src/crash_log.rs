//! Where Prune fell over, written to a file on this PC and nowhere else.
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// The most the log holds. What is oldest goes first.
pub const MOST: usize = 128 * 1024;

/// `%LOCALAPPDATA%\Prune\crash.log`.
pub fn path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA").map(PathBuf::from).unwrap_or_default().join("Prune").join("crash.log")
}

/// Adds `entry` as a line, keeping the newest [`MOST`] bytes of whole lines.
pub fn append(file: &Path, entry: &str) -> std::io::Result<()> {
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut all = std::fs::read(file).unwrap_or_default();
    writeln!(all, "{entry}")?;
    if all.len() > MOST {
        let from = all.len() - MOST / 2;
        let line = all[from..].iter().position(|b| *b == b'\n').map_or(all.len(), |at| from + at + 1);
        all.drain(..line);
    }
    std::fs::write(file, all)
}

/// Notes every panic in `file` before it is handled as it was before: the time
/// (seconds since 1970), the version, the place in Prune's code and what it
/// said.
pub fn install(file: PathBuf, version: &'static str) {
    let before = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let when = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let place = info.location().map(ToString::to_string).unwrap_or_default();
        let what = info
            .payload()
            .downcast_ref::<&str>()
            .map(|s| (*s).to_owned())
            .or_else(|| info.payload().downcast_ref::<String>().cloned())
            .unwrap_or_default();
        // Nothing to do when it cannot be written: Prune is already failing.
        let _ = append(&file, &format!("{when} Prune {version} at {place}: {what}"));
        before(info);
    }));
}
