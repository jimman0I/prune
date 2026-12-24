use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;

use fluent_syntax::ast::Entry;
use prune_core::i18n::{Catalog, FluentValue, LANGUAGES};

fn locales() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("locales")
}

/// Every message id in one .ftl file. Fails on any syntax error, so a file
/// Fluent would partly skip can't pass as complete.
fn ids(lang: &str, file: &str) -> BTreeSet<String> {
    let path = locales().join(lang).join(file);
    let source = fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let resource = fluent_syntax::parser::parse(source.as_str())
        .unwrap_or_else(|(_, errors)| panic!("{lang}/{file} has syntax errors: {errors:?}"));
    resource
        .body
        .iter()
        .filter_map(|entry| match entry {
            Entry::Message(m) => Some(m.id.name.to_string()),
            _ => None,
        })
        .collect()
}

#[test]
fn every_language_has_every_en_key() {
    for file in ["prune.ftl", "cleaners.ftl"] {
        let en = ids("en", file);
        assert!(en.len() > 100, "en/{file} has only {} messages", en.len());
        for lang in LANGUAGES {
            let own = ids(lang, file);
            let missing: Vec<_> = en.difference(&own).collect();
            let extra: Vec<_> = own.difference(&en).collect();
            assert!(missing.is_empty(), "{lang}/{file} is missing {missing:?}");
            assert!(extra.is_empty(), "{lang}/{file} has extra {extra:?}");
        }
    }
}

#[test]
fn every_language_loads_and_resolves_en_keys() {
    // The loaded bundle, not just the file, must answer every en key.
    let en = ids("en", "prune.ftl");
    for lang in LANGUAGES {
        let catalog = Catalog::load(lang);
        for id in &en {
            assert!(catalog.has_id(id), "{lang} bundle lacks {id}");
        }
    }
}

#[test]
fn plain_string_matches_3x() {
    assert_eq!(Catalog::load("en").t("nav.dashboard", &[]), "Dashboard");
    assert_eq!(Catalog::load("de").t("nav.dashboard", &[]), "Übersicht");
    assert_eq!(Catalog::load("el").t("nav.dashboard", &[]), "Πίνακας ελέγχου");
}

#[test]
fn placeable_args() {
    let en = Catalog::load("en");
    assert_eq!(en.t("windowsToolsV1.loadError", &[("reason", "boom".into())]), "Couldn't list the tools: boom");
}

#[test]
fn right_to_left_languages_keep_isolating_marks() {
    for lang in ["ar", "he", "ps"] {
        let catalog = Catalog::load(lang);
        let text = catalog.t("windowsToolsV1.loadError", &[("reason", FluentValue::from("boom"))]);
        assert!(text.contains("\u{2068}boom\u{2069}"), "{lang}: {text:?}");
    }
    let de = Catalog::load("de");
    let text = de.t("windowsToolsV1.loadError", &[("reason", FluentValue::from("boom"))]);
    assert!(!text.contains('\u{2068}'), "{text:?}");
}

#[test]
fn catalogs_are_shared_across_threads() {
    // Bundles are parsed once and cached; a Catalog is Copy, Send and Sync.
    let first = Catalog::load("de");
    let threads: Vec<_> = (0..8)
        .map(|_| {
            std::thread::spawn(move || (first.t("nav.dashboard", &[]), Catalog::load("de").t("nav.dashboard", &[])))
        })
        .collect();
    for thread in threads {
        assert_eq!(thread.join().unwrap(), ("Übersicht".to_owned(), "Übersicht".to_owned()));
    }
}

#[test]
fn unknown_language_falls_back_to_en() {
    assert_eq!(Catalog::load("xx-YY").t("nav.dashboard", &[]), "Dashboard");
    assert_eq!(Catalog::load("").t("nav.dashboard", &[]), "Dashboard");
}

#[test]
fn unknown_key_returns_key() {
    assert_eq!(Catalog::load("en").t("nav.noSuchKey", &[]), "nav.noSuchKey");
}

#[test]
fn keys_with_spaces_and_pipes_resolve() {
    // 3.x startup source labels are keyed by "Run (32-bit)|machine" and the
    // like; the id mapping must be the converter's, so the dotted key works.
    let en = Catalog::load("en");
    let key = "startup.groups.Run (32-bit)|machine";
    assert_eq!(en.t(key, &[]), "Registry: HKLM Run (32-bit)");
}

#[test]
fn cleaner_text_resolves() {
    assert_eq!(Catalog::load("en").t("cleaner.rules.brave_cache.name", &[]), "Cache");
    assert_eq!(Catalog::load("de").t("cleaner.categories.Developer tools", &[]), "Entwicklertools");
}

#[test]
fn phase1_namespaces_have_no_needs_review() {
    let json = fs::read_to_string(locales().join("needs-review.json")).unwrap();
    let review: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&json).unwrap();
    let prefixes = ["nav.", "settings.tabs.", "settings.language.", "common."];
    let mut left = Vec::new();
    for (lang, keys) in &review {
        for key in keys.as_array().unwrap() {
            let key = key.as_str().unwrap();
            if prefixes.iter().any(|p| key.starts_with(p)) {
                left.push(format!("{lang}: {key}"));
            }
        }
    }
    assert!(left.is_empty(), "still need review: {left:?}");
}

#[test]
fn phase2a_namespaces_have_no_needs_review() {
    let json = fs::read_to_string(locales().join("needs-review.json")).unwrap();
    let review: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&json).unwrap();
    let prefixes = [
        "applications.",
        "app.applicationsSummary",
        "app.installedApplications",
        "sourcesV4.",
        "sigV6.",
        "hiddenProgramsV1.",
        "otherV7.",
        "uninstallerV3.hunter.button",
        "uninstallerV3.monitor.button",
        "uninstallerV3.monitor.badge",
        "uninstallerV3.forced.button",
        "uninstallerV3.extensions.manage",
    ];
    let mut left = Vec::new();
    for (lang, keys) in &review {
        for key in keys.as_array().unwrap() {
            let key = key.as_str().unwrap();
            if prefixes.iter().any(|p| key.starts_with(p)) {
                left.push(format!("{lang}: {key}"));
            }
        }
    }
    assert!(left.is_empty(), "still need review: {left:?}");
}

#[test]
fn a_count_passed_as_a_number_selects_the_languages_plural_form() {
    use prune_core::i18n::count;
    let t = |lang: &str, n: usize| Catalog::load(lang).t("applications.footer.uninstallCount", &[("count", count(n))]);
    assert_eq!(t("en", 1), "Uninstall 1 program");
    assert_eq!(t("en", 2), "Uninstall 2 programs");
    // Polish has three forms for whole numbers: 1, 2-4 (and 22-24), 5-21.
    assert_eq!(t("pl", 1), "Odinstaluj 1 program");
    assert_eq!(t("pl", 3), "Odinstaluj 3 programy");
    assert_eq!(t("pl", 5), "Odinstaluj 5 programów");
    assert_eq!(t("pl", 22), "Odinstaluj 22 programy");
    // Digits stay plain, as 3.x prints them: no grouping separator.
    assert_eq!(
        Catalog::load("en").t("applications.footer.installations", &[("count", count(1234))]),
        "Installations: 1234"
    );
    // Romanian: 2-19 drops "de", and 20 and up keeps it.
    let ro = Catalog::load("ro").t("app.applicationsSummary", &[("count", count(20)), ("size", "1 GB".into())]);
    assert!(ro.starts_with("20 de aplicații"), "{ro}");
    // A string never selects a form: it falls to the default.
    let as_text = Catalog::load("en").t("applications.footer.uninstallCount", &[("count", "1".into())]);
    assert_eq!(as_text, "Uninstall 1 programs");
}

/// Where 3.x's own choice differs from Fluent's plural categories, the
/// message follows 3.x. Each expected string is what 3.x's catalog function
/// returns (native/tools/check-plurals.mjs compares every count).
#[test]
fn counts_choose_3x_words_where_its_rule_differs_from_the_categories() {
    use prune_core::i18n::count;
    let t =
        |lang: &str, key: &str, n: usize| Catalog::load(lang).t(key, &[("count", count(n)), ("size", "1 GB".into())]);
    // French and Portuguese: 0 is plural in 3.x, singular in CLDR.
    assert_eq!(t("fr", "applications.footer.uninstallCount", 0), "Désinstaller 0 programmes");
    assert_eq!(t("fr", "applications.footer.uninstallCount", 1), "Désinstaller 1 programme");
    assert_eq!(t("pt", "applications.footer.selected", 0), "0 selecionadas");
    // Czech: 3.x's `count < 5` makes 0 "programy".
    assert_eq!(t("cs", "applications.footer.uninstallCount", 0), "Odinstalovat 0 programy");
    // Romanian: "de" goes with 0 and with last two digits 0 or 20-99.
    assert_eq!(t("ro", "app.applicationsSummary", 0), "0 de aplicații instalate · 1 GB");
    assert_eq!(t("ro", "app.applicationsSummary", 101), "101 aplicații instalate · 1 GB");
    assert_eq!(t("ro", "app.applicationsSummary", 120), "120 de aplicații instalate · 1 GB");
    // Lithuanian 22 and 111, Arabic 103: forms that follow the last digits.
    assert_eq!(t("lt", "applications.footer.uninstallCount", 22), "Pašalinti 22 programas");
    assert_eq!(t("lt", "applications.footer.uninstallCount", 111), "Pašalinti 111 programų");
    let ar = t("ar", "applications.empty.hiddenCount", 103).replace(['\u{2068}', '\u{2069}'], "");
    assert_eq!(ar, "يوجد 103 إدخالات مخفية بسبب الفلتر الحالي.");
    // Hebrew chooses by days as well as by count.
    let he = Catalog::load("he").t("applications.footer.newInDays", &[("count", count(1)), ("days", count(7))]);
    assert_eq!(he.replace(['\u{2068}', '\u{2069}'], ""), "1 חדשה ב-7 הימים האחרונים");
}

#[test]
fn a_grouped_count_picks_its_plural_and_prints_its_thousands() {
    use prune_core::i18n::grouped_count;
    let en = Catalog::load("en");
    let items = |n: u64| en.t("uninstallModal.summary.item", &[("n", grouped_count(n))]);
    assert_eq!([items(1), items(999), items(1_234_567)], ["1 item", "999 items", "1,234,567 items"]);
    // A plain count is still plain digits, as 3.x prints one.
    assert_eq!(en.t("uninstallModal.summary.item", &[("n", prune_core::i18n::count(1234))]), "1234 items");
}

#[test]
fn phase3_namespaces_have_no_needs_review() {
    let json = fs::read_to_string(locales().join("needs-review.json")).unwrap();
    let review: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&json).unwrap();
    let ours = ["deepClean", "deepCleanV3", "deepCleanRunRemovalV1", "junkFiles"];
    for (lang, keys) in &review {
        let left = keys.as_array().unwrap().iter().filter_map(|k| k.as_str());
        let left: Vec<_> = left.filter(|k| ours.iter().any(|p| k.starts_with(&format!("{p}.")))).collect();
        assert!(left.is_empty(), "{lang}: still need review: {left:?}");
    }
}

#[test]
fn phase4_namespaces_have_no_needs_review() {
    let json = fs::read_to_string(locales().join("needs-review.json")).unwrap();
    let review: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&json).unwrap();
    let ours = ["diskMap", "diskMapV3", "diskMapQolV3", "diskMapCountingV1", "duplicates"];
    for (lang, keys) in &review {
        let left = keys.as_array().unwrap().iter().filter_map(|k| k.as_str());
        let left: Vec<_> = left.filter(|k| ours.iter().any(|p| k.starts_with(&format!("{p}.")))).collect();
        assert!(left.is_empty(), "{lang}: still need review: {left:?}");
    }
}

/// Phase 5 has the last screens: nothing at all is left to look over.
#[test]
fn nothing_needs_review_any_more() {
    let json = fs::read_to_string(locales().join("needs-review.json")).unwrap();
    let review: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&json).unwrap();
    for (lang, keys) in &review {
        assert!(keys.as_array().unwrap().is_empty(), "{lang}: still need review: {keys}");
    }
}
