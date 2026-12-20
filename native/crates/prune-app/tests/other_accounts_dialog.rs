//! The Other accounts dialog (3.x `OtherAccountsDialog.jsx`): one question,
//! one administrator prompt, and what comes of it.

use prune_app::uninstall::other_accounts::{Effect, Msg, OtherAccounts, Phase};
use prune_core::programs::accounts::Profile;
use prune_core::programs::model::{Program, Source};
use prune_core::programs::other_accounts::{AccountResult, Refused, Scan};

const G: u64 = 4;

fn profiles() -> Vec<Profile> {
    vec![Profile { sid: "S-1-5-21-1-2-3-1001".into(), name: "pat".into(), path: r"C:\Users\pat".into(), loaded: false }]
}

fn found() -> Scan {
    Scan {
        accounts: vec![AccountResult { sid: "S-1-5-21-1-2-3-1001".into(), name: "pat".into(), count: 1, error: None }],
        programs: vec![Program {
            id: "user:S-1-5-21-1-2-3-1001:Zed".into(),
            name: "Zed".into(),
            source: Source::OtherUser,
            ..Program::default()
        }],
    }
}

#[test]
fn it_asks_first_and_reads_nothing_until_told_to() {
    let mut d = OtherAccounts::new(profiles(), G);
    assert_eq!(d.phase, Phase::Asking);
    assert!(!d.busy());
    let fx = d.update(Msg::Scan);
    assert_eq!(fx, [Effect::Scan { generation: G, profiles: profiles() }]);
    assert!(d.busy());
    assert!(d.update(Msg::Scan).is_empty(), "one prompt, not two");
    assert!(d.update(Msg::Close).is_empty(), "no closing under the prompt");
}

#[test]
fn a_scan_publishes_what_it_found_and_the_dialog_shows_the_accounts() {
    let mut d = OtherAccounts::new(profiles(), G);
    d.update(Msg::Scan);
    let fx = d.update(Msg::Scanned(G, Ok(found())));
    assert_eq!(d.phase, Phase::Done);
    let [Effect::Publish(programs)] = fx.as_slice() else { panic!("{fx:?}") };
    assert_eq!(programs.len(), 1);
    assert_eq!(d.scan.as_ref().unwrap().accounts[0].count, 1);
    assert_eq!(d.update(Msg::Close), [Effect::Close]);
}

#[test]
fn a_declined_prompt_goes_back_to_asking_with_a_note_and_a_failure_says_why() {
    let mut d = OtherAccounts::new(profiles(), G);
    d.update(Msg::Scan);
    assert!(d.update(Msg::Scanned(G, Err(Refused::Cancelled))).is_empty());
    assert_eq!(d.phase, Phase::Asking);
    assert!(d.cancelled && d.error.is_none());
    d.update(Msg::Scan);
    assert!(!d.cancelled, "the next try clears the note");
    d.update(Msg::Scanned(G, Err(Refused::Failed("no".into()))));
    assert_eq!(d.phase, Phase::Asking);
    assert_eq!(d.error.as_deref(), Some("no"));
}

#[test]
fn an_answer_for_another_dialog_or_when_nothing_was_asked_is_dropped() {
    let mut d = OtherAccounts::new(profiles(), G);
    assert!(d.update(Msg::Scanned(G, Ok(found()))).is_empty(), "nothing was asked");
    d.update(Msg::Scan);
    assert!(d.update(Msg::Scanned(G + 1, Ok(found()))).is_empty());
    assert!(d.busy());
}

#[test]
fn it_can_be_closed_when_idle() {
    let mut d = OtherAccounts::new(vec![], G);
    assert_eq!(d.update(Msg::Close), [Effect::Close]);
}
