//! What the update screen makes of a release's notes on GitHub.
use prune_core::updates::{Note, parse_notes};

fn item(line: &str) -> String {
    match parse_notes(line).remove(0) {
        Note::Item(words) => words,
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_long_line_ends_at_a_whole_word_and_says_there_is_more() {
    // 4.0.1's own notes: they stopped at "after Note" and "possibl".
    let words = "Prune waits for the uninstaller to finish before it looks for leftovers. ".repeat(9);
    let shown = item(&format!("- {words}"));
    let kept = shown.strip_suffix('\u{2026}').unwrap_or_else(|| panic!("nothing says there is more: {shown}"));
    assert!(shown.chars().count() <= 600, "{}", shown.chars().count());
    assert!(words.starts_with(kept) && words[kept.len()..].starts_with(' '), "cut inside a word: {kept}");
}

#[test]
fn a_line_as_long_as_this_projects_own_is_shown_whole() {
    let words = "word ".repeat(100);
    assert_eq!(item(&format!("- {words}")), words.trim());
}

#[test]
fn one_word_longer_than_the_line_is_still_cut() {
    let shown = item(&format!("- {}", "x".repeat(5000)));
    assert!(shown.ends_with('\u{2026}') && shown.chars().count() <= 600);
}

#[test]
fn emphasis_marks_go_and_a_real_star_or_underscore_stays() {
    assert_eq!(item("- It is graded *possible*, not **sure**."), "It is graded possible, not sure.");
    assert_eq!(item("- _Also_ this"), "Also this");
    assert_eq!(item("- Deletes *.tmp and *.log in my_own_folder"), "Deletes *.tmp and *.log in my_own_folder");
    assert_eq!(item("- 2 * 3 * 4"), "2 * 3 * 4");
}
