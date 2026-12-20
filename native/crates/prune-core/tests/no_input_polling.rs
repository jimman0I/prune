//! Prune must never read the keyboard or poll the pointer (3.x
//! `noKeyPolling.test.js`).
//!
//! An unsigned program is judged by what it looks like it does. Polling the
//! key state, reading the pointer position on a timer or installing an input
//! hook is how a keylogger or a click-stealer is written, and Microsoft
//! Defender has already flagged an earlier Prune build for credential-access
//! behaviour on that kind of resemblance. Hunter is a crosshair that hears
//! its own mouse messages, so it needs none of them: where it was dropped
//! comes from the mouse-up message. If a feature truly needs one of these
//! calls it does not belong in a cleaner that has to stay clean to antivirus.
//! Tests are exempt (they name these to assert their absence); everything
//! shipped is scanned, comments included, so the names cannot creep back in a
//! pasted snippet.

use std::fs;
use std::path::{Path, PathBuf};

const BANNED: [&str; 5] =
    ["GetAsyncKeyState", "GetCursorPos", "SetWindowsHookEx", "GetKeyboardState", "RegisterRawInputDevices"];

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

fn shipped() -> Vec<PathBuf> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let mut files = Vec::new();
    for krate in fs::read_dir(&crates).unwrap().flatten() {
        rust_files(&krate.path().join("src"), &mut files);
    }
    files
}

#[test]
fn scans_a_real_set_of_source_files() {
    let files = shipped();
    assert!(files.len() > 100, "found only {}: the scan is broken", files.len());
    assert!(files.iter().any(|f| f.ends_with("programs/hunter.rs")));
    assert!(files.iter().all(|f| !f.components().any(|c| c.as_os_str() == "tests")));
}

#[test]
fn no_shipped_source_names_an_input_polling_call() {
    let mut offenders = Vec::new();
    for file in shipped() {
        let text = fs::read_to_string(&file).unwrap_or_default();
        for name in BANNED {
            if text.contains(name) {
                offenders.push(format!("{} names {name}", file.display()));
            }
        }
    }
    assert!(offenders.is_empty(), "{}", offenders.join("\n"));
}

#[test]
fn the_rule_catches_the_shape_of_the_old_hunter() {
    let old = r#"[DllImport("user32.dll")] public static extern short GetAsyncKeyState(int key);"#;
    assert!(BANNED.iter().any(|n| old.contains(n)));
}
