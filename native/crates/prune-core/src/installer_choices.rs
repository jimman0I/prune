//! What was chosen in the installer (3.x `services/installerChoices.js`).
//!
//! The installer asks for a language and, the first time, whether to check for
//! updates. It cannot write `settings.json`, so it leaves one line beside it,
//! which Prune takes over at its next start and deletes. The file says only
//! those two things, whatever else is in it, and is acted on once.
use std::path::Path;

use serde_json::Value;

use crate::settings::{self, LANGUAGES, Settings};

pub const FILE: &str = "installer-choices.json";

/// Takes the choices beside `settings_file` into `settings`, and saves them.
/// The file stays only when they could not be saved.
pub fn apply(settings_file: &Path, settings: &mut Settings) -> bool {
    let file = settings_file.with_file_name(FILE);
    let Ok(bytes) = std::fs::read(&file) else { return false };
    let text = String::from_utf8_lossy(&bytes);
    let said: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).unwrap_or(Value::Null);
    let checks = said["updateCheck"].as_bool();
    let language = said["language"].as_str().filter(|code| LANGUAGES.contains(code));
    let chosen = checks.is_some() || language.is_some();
    if let Some(on) = checks {
        settings.set_rest("updateCheck", Value::Bool(on));
    }
    if let Some(code) = language {
        settings.language = code.to_owned();
    }
    if chosen && settings::save(settings_file, settings).is_err() {
        return true;
    }
    let _ = std::fs::remove_file(file);
    chosen
}
