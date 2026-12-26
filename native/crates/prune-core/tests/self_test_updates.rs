//! The sandbox test of Settings, and what is made of GitHub's answer (3.x
//! `sandboxTest.test.js`, `updateCheck.test.js`). Nothing here asks the network.
use prune_core::http::Answer;
use prune_core::self_test::run_in;
use prune_core::updates::{Note, judge, parse_version, release_page};

fn folder(tag: &str) -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let dir = std::env::temp_dir().join(format!("prune-selftest-{tag}-{nanos:x}"));
    std::fs::create_dir(&dir).unwrap();
    dir
}

#[test]
fn the_sandbox_test_passes_and_leaves_nothing_behind() {
    let dir = folder("ok");
    let done = run_in(&dir);
    assert!(done.passed && done.error.is_none(), "{done:?}");
    assert_eq!(done.steps.len(), 6);
    assert!(done.steps.iter().all(|s| s.passed && !s.detail.is_empty()));
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    std::fs::remove_dir(&dir).unwrap();
}

#[test]
fn a_sandbox_that_cannot_be_made_is_a_failure_that_says_why() {
    let dir = folder("gone");
    std::fs::remove_dir(&dir).unwrap();
    let done = run_in(&dir);
    assert!(!done.passed && done.steps.is_empty() && !done.error.unwrap().is_empty());
}

fn answer(status: u16, body: &str) -> Result<Answer, String> {
    Ok(Answer { status, body: body.as_bytes().to_vec() })
}

#[test]
fn a_newer_release_is_newer_and_the_same_one_is_not() {
    let found = |tag: &str, mine: &str| judge(answer(200, &format!(r#"{{"tag_name":"{tag}"}}"#)), mine).unwrap();
    assert!(found("v4.0.1", "4.0.0").newer && found("4.10.0", "4.9.9").newer && found("v5.0.0", "4.9.9").newer);
    assert!(!found("v4.0.0", "4.0.0").newer && !found("v3.9.9", "4.0.0").newer);
    assert!(!found("v9.0.0", "unknown").newer);
    assert_eq!(found("v4.0.1", "4.0.0").version(), "4.0.1");
    assert_eq!(release_page([4, 0, 1]), "https://github.com/jimman0I/prune/releases/tag/v4.0.1");
}

#[test]
fn an_answer_that_is_no_release_is_said_to_be_that() {
    let says = |a| judge(a, "4.0.0").unwrap_err();
    assert_eq!(says(Err("no network".into())), "Couldn't reach GitHub: no network");
    assert_eq!(says(answer(403, "{}")), "GitHub answered 403.");
    for body in [
        "",
        "{}",
        "[]",
        r#"{"tag_name":"nightly"}"#,
        r#"{"tag_name":"v4.1.0","draft":true}"#,
        r#"{"tag_name":"v4.1.0","prerelease":true}"#,
        r#"{"tag_name":"v4.1.0/../../x"}"#,
    ] {
        assert_eq!(says(answer(200, body)), "GitHub's answer was not a release Prune could read.", "{body}");
    }
}

#[test]
fn only_three_plain_numbers_are_a_version() {
    assert_eq!(parse_version("v4.0.12"), Some([4, 0, 12]));
    for bad in ["4.0", "4.0.0.1", "4.0.0-beta", "v4..1", "", "4.+1.0", " 4.0.0"] {
        assert_eq!(parse_version(bad), None, "{bad}");
    }
}

#[test]
fn the_release_notes_come_with_it_as_plain_words() {
    let body = serde_json::json!({
        "tag_name": "v4.1.0",
        "body": "<!-- for us -->\r\n### Added\r\n\r\n- **A shelf.** See [every game](https://example.com/x) in `one` list.\r\n* And more.\r\nThanks!\r\n![shot](a.png)\r\n```\r\nnoise\r\n```\r\n",
    });
    let found = judge(answer(200, &body.to_string()), "4.0.0").unwrap();
    assert_eq!(
        found.notes,
        [
            Note::Heading("Added".into()),
            Note::Item("A shelf. See every game in one list.".into()),
            Note::Item("And more.".into()),
            Note::Text("Thanks!".into()),
        ]
    );
    let long = serde_json::json!({ "tag_name": "v4.1.0", "body": "- x\n".repeat(500) });
    assert_eq!(judge(answer(200, &long.to_string()), "4.0.0").unwrap().notes.len(), 40);
}
