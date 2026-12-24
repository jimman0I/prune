//! Every catalog key the uninstall dialog's source uses exists in all 40
//! languages and none is still waiting for review (ported from
//! `UninstallModal.language.render.test.jsx`). The keys are read from the
//! source itself, so a new one cannot be missed; a `{…}` in a key built
//! with `format!` is expanded to every value the code puts there.
use std::collections::BTreeSet;

use prune_core::i18n::{Catalog, FluentValue, LANGUAGES};

const SOURCES: [&str; 15] = [
    include_str!("../src/uninstall/access.rs"),
    include_str!("../src/uninstall/find.rs"),
    include_str!("../src/shortcuts.rs"),
    include_str!("../src/uninstall/batch.rs"),
    include_str!("../src/uninstall/source.rs"),
    include_str!("../src/uninstall/view.rs"),
    include_str!("../src/uninstall/review.rs"),
    include_str!("../src/uninstall/result.rs"),
    include_str!("../src/uninstall/dialog.rs"),
    include_str!("../src/uninstall/forced.rs"),
    include_str!("../src/uninstall/hunter.rs"),
    include_str!("../src/uninstall/monitor.rs"),
    include_str!("../src/uninstall/other_accounts.rs"),
    // The Undo toast and the batch's history name are built here, not in a view.
    include_str!("../src/app.rs"),
    include_str!("../src/modal.rs"),
];
const PREFIXES: [&str; 15] = [
    "shortcutsModal.",
    "uninstallModal.",
    "leftoverReview.",
    "uninstallerV3.",
    "wizardV5.",
    "sigV6.",
    "dashboardQolV3.",
    "toastHost.",
    // The batch and the Store / feature / update dialogs: left out at first,
    // which hid seven messages that lost 3.x's grammar rules.
    "batchUninstallModal.",
    "sourcesV4.",
    "applications.storeRemoveDialog.",
    // Hunter's own, and the two it borrows (Properties, Open folder).
    "propertiesV1.",
    "applications.openFolder",
    "otherV7.",
    "applications.uninstall",
];

fn variants(name: &str) -> &'static [&'static str] {
    match name {
        "action" => &[
            "focusSearch",
            "openSettings",
            "goToScreen",
            "showThisList",
            "zoomInOut",
            "zoomReset",
            "closeDialog",
            "moveBetweenControls",
        ],
        "" | "dest" | "dest_word" | "destination" | "w" => &["quarantine", "recycle", "permanent"],
        _ => &[],
    }
}

/// Every quoted catalog key in the source, `{…}` expanded.
fn keys() -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for source in SOURCES {
        for quoted in source.split('"').skip(1).step_by(2) {
            if !PREFIXES.iter().any(|p| quoted.starts_with(p)) || quoted.contains(' ') {
                continue;
            }
            let mut pending = vec![quoted.to_owned()];
            while let Some(key) = pending.pop() {
                let Some(open) = key.find('{') else {
                    out.insert(key);
                    continue;
                };
                let close = open + key[open..].find('}').unwrap();
                let name = &key[open + 1..close];
                let options: Vec<&str> = match (name, &key[..open]) {
                    (_, before) if before.ends_with("scanMode.") => vec!["safe", "moderate", "advanced"],
                    (_, before) if before.ends_with("tier.") => vec!["certain", "likely", "possible"],
                    (_, before) if before.ends_with("answered.") => vec!["pressed", "unticked", "chose"],
                    (_, before) if before.ends_with("handover.") => {
                        vec!["personal", "typing", "unknownButton", "unknownChoice", "loop", "elevated", "tooMany"]
                    }
                    (_, before) if before.ends_with("traceFile.error.") => {
                        vec!["tooLarge", "notJson", "notTraceFile", "newerVersion", "tooMany"]
                    }
                    (n, _) => variants(n).to_vec(),
                };
                assert!(!options.is_empty(), "no values known for {{{name}}} in {key}");
                for o in options {
                    pending.push(format!("{}{o}{}", &key[..open], &key[close + 1..]));
                }
            }
        }
    }
    out
}

#[test]
fn every_key_the_dialog_uses_exists_in_every_language() {
    let keys = keys();
    assert!(keys.len() > 60, "found only {} keys: the source scan is broken", keys.len());
    let mut missing = Vec::new();
    for lang in LANGUAGES {
        let catalog = Catalog::load(lang);
        for key in &keys {
            if !catalog.has_id(&key.replace('.', "-")) {
                missing.push(format!("{lang} {key}"));
            }
        }
    }
    assert!(missing.is_empty(), "{}", missing.join("\n"));
}

#[test]
fn none_of_them_is_waiting_for_review() {
    let review: serde_json::Value =
        serde_json::from_str(include_str!("../../prune-core/locales/needs-review.json")).unwrap();
    let keys = keys();
    let mut flagged = Vec::new();
    for (lang, list) in review.as_object().unwrap() {
        for key in list.as_array().unwrap().iter().filter_map(|k| k.as_str()) {
            if keys.contains(key) {
                flagged.push(format!("{lang} {key}"));
            }
        }
    }
    assert!(flagged.is_empty(), "{}", flagged.join("\n"));
}

#[test]
fn greek_renders_greek() {
    let el = Catalog::load("el");
    let title = el.t("uninstallModal.titleNormal", &[("name", FluentValue::from("Thing"))]);
    assert!(title.contains("Thing") && title.chars().any(|c| ('\u{0370}'..='\u{03FF}').contains(&c)), "{title}");
    let items = el.t("uninstallModal.summary.item", &[("n", prune_core::i18n::count(3))]);
    assert!(items.chars().any(|c| ('\u{0370}'..='\u{03FF}').contains(&c)), "{items}");
}
