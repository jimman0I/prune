//! The Store and source removal dialogs as state (`StoreRemoveDialog` and
//! `SourceRemovalDialog` render cases).
use prune_app::uninstall::source::{Effect, Kind, Msg, SourceRemove, State};
use prune_core::programs::model::{Program, Source};
use prune_core::uninstall::restore_point::Guard;
use prune_core::uninstall::sources::SourceOutcome;

const G: u64 = 5;

fn item(source: Source) -> Program {
    Program {
        id: "x".into(),
        name: "Windows Subsystem for Linux".into(),
        publisher: "Microsoft".into(),
        source,
        ..Program::default()
    }
}
fn ok(restart: bool) -> SourceOutcome {
    SourceOutcome {
        ok: true,
        restart_needed: restart,
        restore_point: Some(Guard { created: true, ..Guard::default() }),
        ..SourceOutcome::default()
    }
}

#[test]
fn knows_which_kind_of_removal_a_row_needs() {
    assert_eq!(Kind::of(&item(Source::Feature)), Kind::Feature);
    assert_eq!(Kind::of(&item(Source::Update)), Kind::Update);
    assert_eq!(Kind::of(&item(Source::Store)), Kind::Store);
    assert_eq!(Kind::of(&item(Source::Chocolatey)), Kind::Chocolatey);
    assert_eq!(
        Kind::of(&item(Source::Registry)),
        Kind::Chocolatey,
        "a program a package installed goes the package's way"
    );
}

#[test]
fn asks_a_second_question_when_no_restore_point_could_be_made() {
    let mut d = SourceRemove::new(item(Source::Feature), G);
    let fx = d.update(Msg::Confirm);
    assert!(matches!(&fx[0], Effect::Remove { allow_without_restore_point: false, .. }));
    assert!(d.busy());
    assert!(d.update(Msg::Confirm).is_empty() && d.update(Msg::Close).is_empty(), "nothing while working");
    let consent = SourceOutcome {
        needs_consent: true,
        reason: Some("System Protection is off".into()),
        ..SourceOutcome::default()
    };
    d.update(Msg::Removed(G, consent));
    assert_eq!((d.state, d.consent_reason.as_str()), (State::Consent, "System Protection is off"));
    let fx = d.update(Msg::Confirm);
    assert!(matches!(&fx[0], Effect::Remove { allow_without_restore_point: true, .. }));
    let fx = d.update(Msg::Removed(G, ok(true)));
    assert!(d.restart_needed && d.state == State::Done);
    let Effect::RecordHistory(fields) = &fx[0] else { panic!("{fx:?}") };
    assert_eq!((fields["kind"].clone(), fields["restorePoint"]["created"].clone()), ("feature".into(), true.into()));
    assert_eq!(d.update(Msg::Close), [Effect::Close { removed: true }]);
}

#[test]
fn a_declined_uac_prompt_changes_nothing_and_says_so() {
    let mut d = SourceRemove::new(item(Source::Update), G);
    d.update(Msg::Confirm);
    d.update(Msg::Removed(G, SourceOutcome { cancelled: true, ..SourceOutcome::default() }));
    assert_eq!((d.state, d.note), (State::Asking, Some("sourcesV4.dialog.cancelledByUser")));
}

#[test]
fn shows_windows_own_words_when_it_refuses_and_lets_the_person_try_again() {
    let mut d =
        SourceRemove::new(Program { package_full_name: Some("Calc_1_x64__a".into()), ..item(Source::Store) }, G);
    d.update(Msg::Confirm);
    d.update(Msg::Removed(
        G,
        SourceOutcome { error: Some("0x80073CFA: the app is running".into()), ..SourceOutcome::default() },
    ));
    assert_eq!((d.state, d.error.as_deref()), (State::Asking, Some("0x80073CFA: the app is running")));
    let fx = d.update(Msg::Confirm);
    assert!(matches!(&fx[0], Effect::Remove { .. }));
    let fx = d.update(Msg::Removed(G, ok(false)));
    let Effect::RecordHistory(fields) = &fx[0] else { panic!("{fx:?}") };
    assert_eq!(fields["kind"], "store");
}

#[test]
fn closes_without_removing_and_drops_a_late_answer() {
    let mut d = SourceRemove::new(item(Source::Chocolatey), G + 1);
    assert_eq!(d.update(Msg::Close), [Effect::Close { removed: false }]);
    d.update(Msg::Confirm);
    assert!(d.update(Msg::Removed(G, ok(false))).is_empty());
    assert_eq!(d.state, State::Working);
}
