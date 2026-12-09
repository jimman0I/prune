//! Name matching (`leftoverPattern.test.js`, `leftoverMatch.test.js`). 3.x
//! checked its regex text and ran it through PowerShell's `-match`; here
//! the same names go through `is_match`, and the text checks become checks
//! on the terms a pattern holds.
use prune_core::leftovers::model::Confidence;
use prune_core::leftovers::pattern::{Matchers, Pattern, classify_label};
use prune_core::programs::unregistered::product_tokens;

fn hits<'a>(p: &Pattern, candidates: &[&'a str]) -> Vec<&'a str> {
    candidates.iter().copied().filter(|c| p.is_match(c)).collect()
}

#[test]
fn searches_on_every_term_it_is_given() {
    let p = Pattern::search(&["OldApp", "Old Inc"]).unwrap();
    assert_eq!(p.terms(), vec!["OldApp", "Old Inc"]);
    assert!(p.is_match("OldApp") && p.is_match("Old Inc"));
}

#[test]
fn treats_metacharacters_in_a_program_name_as_text() {
    let p = Pattern::search(&["Rainbow Six (R) Siege"]).unwrap();
    assert_eq!(p.terms(), vec!["Rainbow Six (R) Siege"]);
}

#[test]
fn ignores_blank_and_missing_terms() {
    assert_eq!(Pattern::search(&["OldApp", ""]).unwrap().terms().len(), 1);
    assert_eq!(Pattern::search(&["OldApp", "   "]).unwrap().terms().len(), 1);
    assert_eq!(Pattern::search(&["", "Old Inc"]).unwrap().terms(), vec!["Old Inc"]);
}

#[test]
fn is_none_when_there_is_nothing_to_search_on() {
    assert!(Pattern::search(&["", ""]).is_none());
    assert!(Pattern::search(&[]).is_none());
    assert!(Pattern::search(&["  "]).is_none());
}

#[test]
fn trims_a_term_rather_than_searching_for_the_spaces_around_it() {
    assert_eq!(Pattern::search(&["  OldApp  "]).unwrap().terms(), vec!["OldApp"]);
}

#[test]
fn does_not_match_a_term_that_merely_ends_another_word() {
    let p = Pattern::search(&["Steam", "Valve Corporation"]).unwrap();
    assert_eq!(
        hits(&p, &["steam", "steamlink", "Steamsteamglobal", "Valve Corporation", "msteams", "msteamscanary"]),
        vec!["steam", "steamlink", "Steamsteamglobal", "Valve Corporation"]
    );
}

#[test]
fn still_matches_a_name_a_program_has_extended_with_its_own_suffixes() {
    let p = Pattern::search(&["MuMuPlayer"]).unwrap();
    assert_eq!(
        hits(&p, &["MuMuPlayer", "MuMuPlayerGlobal.apk", "MuMuPlayerGlobal", "NotMuMuPlayer"]),
        vec!["MuMuPlayer", "MuMuPlayerGlobal.apk", "MuMuPlayerGlobal"]
    );
}

#[test]
fn does_not_let_a_very_short_term_match_inside_a_longer_word() {
    let p = Pattern::search(&["TriClaude", "jim"]).unwrap();
    assert_eq!(
        hits(
            &p,
            &[
                "jim",
                "jim-tools",
                r"C:\Users\jim\app.exe",
                "jimmanol",
                r"C:\Users\jimmanol\AppData\Roaming\Discord\Update.exe"
            ]
        ),
        vec!["jim", "jim-tools", r"C:\Users\jim\app.exe"]
    );
}

#[test]
fn still_lets_a_short_publisher_match_a_key_that_is_exactly_its_name() {
    let p = Pattern::search(&["AMD"]).unwrap();
    assert_eq!(
        hits(&p, &["AMD", "AMD Software", "AMD-Chipset", "AMDRyzenX"]),
        vec!["AMD", "AMD Software", "AMD-Chipset"]
    );
}

#[test]
fn leaves_a_term_of_ordinary_length_open_at_the_end() {
    assert!(Pattern::search(&["Steam"]).unwrap().is_match("steamlink"));
}

#[test]
fn treats_a_metacharacter_in_the_name_as_the_character_it_is() {
    let p = Pattern::search(&["Rainbow Six (R)"]).unwrap();
    assert_eq!(hits(&p, &["Rainbow Six (R) Siege", "Rainbow Six R Siege"]), vec!["Rainbow Six (R) Siege"]);
}

#[test]
fn matches_case_insensitively_beyond_ascii() {
    let p = Pattern::search(&["Ψηφιακό"]).unwrap();
    assert!(p.is_match("ΨΗΦΙΑΚΌ Studio"));
}

#[test]
fn pattern_never_matches_all() {
    assert!(Pattern::search(&["", "  "]).is_none());
    assert!(Pattern::tokens(&[]).is_none());
    assert!(Pattern::either(None, None).is_none());
}

// ------------------------------------------------------------- tokens

fn tokens(name: Option<&str>, publisher: Option<&str>) -> Vec<String> {
    let texts: Vec<&str> = [name, publisher].into_iter().flatten().collect();
    product_tokens(&texts)
}

#[test]
fn drops_words_that_only_say_a_publisher_is_an_organization() {
    assert_eq!(tokens(Some("Notepad++"), Some("Notepad++ Team")), vec!["notepad++"]);
    assert_eq!(tokens(Some("Acme"), Some("Acme Labs Group Studios")), vec!["acme"]);
    assert_eq!(tokens(Some("Rocket"), Some("Rocket Games Interactive Entertainment")), vec!["rocket"]);
}

#[test]
fn splits_a_product_name_into_its_distinctive_words_lower_cased() {
    assert_eq!(tokens(Some("Adobe Photoshop 2024"), Some("Adobe Inc.")), vec!["adobe", "photoshop"]);
}

#[test]
fn drops_words_that_say_nothing_about_which_program_it_is() {
    assert_eq!(tokens(Some("Acme Update Helper Runtime (x64)"), None), vec!["acme"]);
}

#[test]
fn drops_short_words_and_bare_numbers() {
    assert_eq!(tokens(Some("7-Zip 24.09 (x64 edition)"), Some("Igor Pavlov")), vec!["igor", "pavlov"]);
}

#[test]
fn never_offers_microsoft_or_windows_as_evidence_of_a_program() {
    assert_eq!(tokens(Some("Microsoft Edge"), Some("Microsoft Corporation")), vec!["edge"]);
}

#[test]
fn removes_duplicates_and_survives_missing_input() {
    assert_eq!(tokens(Some("Steam Steam"), Some("Steam")), vec!["steam"]);
    assert!(tokens(None, None).is_empty());
}

#[test]
fn token_pattern_is_none_with_no_tokens() {
    assert!(Pattern::tokens(&[]).is_none());
}

#[test]
fn token_is_closed_both_ends() {
    let p = Pattern::tokens(&["steam".to_owned()]).unwrap();
    assert!(p.is_match("Steam"));
    assert!(p.is_match("Steam Library"));
    assert!(!p.is_match("msteams"));
    assert!(!p.is_match("steamlink"));
}

#[test]
fn token_with_metacharacters_is_text() {
    assert!(Pattern::tokens(&["c++lib".to_owned()]).unwrap().is_match("c++lib"));
}

#[test]
fn either_joins_two_patterns() {
    let named = Pattern::search(&["Acme"]);
    let extra = Pattern::tokens(&["rocket".to_owned()]);
    let both = Pattern::either(named, extra).unwrap();
    assert!(both.is_match("Acme Tools") && both.is_match("Rocket"));
    assert!(!both.is_match("rocketship"));
    assert!(Pattern::either(None, Pattern::tokens(&["x1y2".to_owned()])).unwrap().is_match("x1y2"));
}

#[test]
fn classify_is_likely_only_for_the_products_own_name() {
    let m = Matchers::new("Acme Writer", "Acme Corp", &["acme".to_owned(), "writer".to_owned()]);
    assert_eq!(classify_label("Acme Writer 2", &m), Confidence::Likely);
    assert_eq!(classify_label("Acme Corp", &m), Confidence::Possible);
    assert_eq!(classify_label("Writer", &m), Confidence::Possible);
    let none = Matchers::new("", "", &[]);
    assert_eq!(classify_label("anything", &none), Confidence::Possible);
}
