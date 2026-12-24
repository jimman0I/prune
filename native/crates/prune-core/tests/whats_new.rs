//! When What's new shows, and that it can be read in every language (3.x
//! `whatsNew.test.js`).
use std::collections::HashSet;

use prune_core::i18n::Catalog;
use prune_core::settings::LANGUAGES;
use prune_core::whats_new::*;

#[test]
fn a_version_is_filed_under_its_first_two_numbers() {
    assert_eq!(major_minor("4.0.7").as_deref(), Some("4.0"));
    assert_eq!(major_minor("4.10.0-beta.1").as_deref(), Some("4.10"));
    for no in ["", "4", "4.0", "v4.0.0", "4.x.0", "4.0.x", "dev"] {
        assert_eq!(major_minor(no), None, "{no}");
    }
    assert!(entry_for("4.0.9").is_some() && entry_for("3.3.0").is_none() && entry_for("5.0.0").is_none());
}

#[test]
fn it_shows_once_after_an_update() {
    for (current, last, due) in [
        ("4.0.0", Some("3.3.0"), true),
        ("4.0.0", None, true),
        ("4.0.0", Some("not a version"), true),
        ("4.0.0", Some("4.0.0"), false),
        ("4.0.2", Some("4.0.0"), false),
        // Back from a later one: nothing in it is new to them.
        ("4.0.0", Some("4.1.0"), false),
        ("4.0.0", Some("5.0.0"), false),
        // Nothing to say about these.
        ("9.9.0", Some("3.3.0"), false),
        ("dev", None, false),
    ] {
        assert_eq!(is_due(current, last), due, "{current} after {last:?}");
    }
}

#[test]
fn the_version_being_built_has_something_to_say() {
    assert!(entry_for(env!("CARGO_PKG_VERSION")).is_some());
}

#[test]
fn every_card_can_be_read_in_every_language() {
    for entry in ENTRIES {
        assert!((4..=7).contains(&entry.cards.len()));
        let ids: HashSet<_> = entry.cards.iter().map(|c| c.id).collect();
        assert_eq!(ids.len(), entry.cards.len(), "an id appears twice");
        for lang in LANGUAGES {
            let catalog = Catalog::load(lang);
            for card in entry.cards {
                for part in ["title", "description"] {
                    let key = format!("{}.cards.{}.{part}", entry.namespace, card.id);
                    let words = catalog.t(&key, &[]);
                    assert!(words != key && !words.trim().is_empty(), "{lang}: {key}");
                    if lang != "en" {
                        assert_ne!(words, Catalog::load("en").t(&key, &[]), "{lang}: {key} is in English");
                    }
                }
            }
        }
    }
}
