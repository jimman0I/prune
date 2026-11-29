//! Every catalog key the Applications screen uses is in every language: a
//! missing one would show the key itself on screen. The keys are read from the
//! view's own source, so a key added later is checked without editing this test.

use prune_core::i18n::{Catalog, LANGUAGES, fluent_id};

const NAMESPACES: [&str; 8] =
    ["applications.", "app.", "sourcesV4.", "sigV6.", "hiddenProgramsV1.", "otherV7.", "uninstallerV3.", "nav."];

fn keys_in(source: &str) -> Vec<String> {
    let mut keys = Vec::new();
    for (i, piece) in source.split('"').enumerate() {
        // Odd pieces are inside quotes.
        if i % 2 == 1
            && NAMESPACES.iter().any(|n| piece.starts_with(n))
            && piece.chars().all(|c| c.is_ascii_alphanumeric() || c == '.')
            && !piece.ends_with('.')
        {
            keys.push(piece.to_owned());
        }
    }
    keys.sort();
    keys.dedup();
    keys
}

#[test]
fn every_key_the_screen_uses_exists_in_every_language() {
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/applications");
    let mut keys = Vec::new();
    for file in ["view.rs", "mod.rs", "widgets.rs"] {
        keys.extend(keys_in(&std::fs::read_to_string(src.join(file)).unwrap()));
    }
    // Built with format!, so not visible to the scan: one word per filter,
    // and the skeleton's column words.
    for filter in [
        "all",
        "unused",
        "store",
        "chocolatey",
        "extensions",
        "unregistered",
        "windows",
        "otherUsers",
        "unsigned",
        "broken",
    ] {
        keys.push(format!("applications.filters.{filter}"));
    }
    for column in ["application", "size", "version", "type", "installed", "new", "company", "website"] {
        keys.push(format!("applications.columns.{column}"));
    }
    for reason in [
        "orphaned",
        "extension",
        "storeNoPackage",
        "storeProtected",
        "storeUnknown",
        "noCommand",
        "chocolatey",
        "unregistered",
        "windows",
        "otherUser",
    ] {
        keys.push(format!("applications.batchReasons.{reason}"));
    }
    assert!(keys.len() > 50, "found only {}", keys.len());
    let mut missing = Vec::new();
    for lang in LANGUAGES {
        let catalog = Catalog::load(lang);
        for key in &keys {
            if !catalog.has_id(&fluent_id(key)) {
                missing.push(format!("{lang}: {key}"));
            }
        }
    }
    assert!(missing.is_empty(), "{} missing, first: {:?}", missing.len(), &missing[..missing.len().min(8)]);
}
