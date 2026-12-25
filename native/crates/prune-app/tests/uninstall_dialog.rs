//! The uninstall dialog as state (`UninstallModal.render.test.jsx` and its
//! `.scanMode`, `.history`, `.undo` cases, `LeftoverReview`'s selection
//! rules, `WizardNote`, `useSingleFlight`): messages in, effects out.
use std::path::PathBuf;

use prune_app::uninstall::dialog::{Effect, Msg, Step, Uninstall};
use prune_app::uninstall::review::{
    Note, failed_groups, item_note, offer_bulk_select, selected_size, tier_keys, total_items,
};
use prune_core::leftovers::model::{Confidence, FileItem, Group, RegistryItem, ScanMode, ScanResult, TaskItem};
use prune_core::programs::model::{Health, Program};
use prune_core::removal::leftovers::RemovalOutcome;
use prune_core::removal::model::{Destination, FailedFile, MovedFile};
use prune_core::settings::Settings;
use prune_core::uninstall::model::{PreStep, RestorePointResult, UninstallEvent as E};
use prune_core::uninstall::options::{UninstallOptions, from_settings};
use prune_core::uninstall::wizard::{Handover, WizardEvent};
use serde_json::json;

const G: u64 = 7;

fn program() -> Program {
    Program {
        id: "Thing".into(),
        name: "Thing 2.1.0".into(),
        publisher: "Acme".into(),
        version: "2.1.0".into(),
        size_bytes: Some(5000),
        uninstall_string: Some(r#""C:\Program Files\Thing\uninst.exe""#.into()),
        install_location: Some(r"C:\Program Files\Thing".into()),
        ..Program::default()
    }
}
fn opts(extra: serde_json::Value) -> UninstallOptions {
    let mut s = Settings::default();
    for (k, v) in extra.as_object().unwrap() {
        s.set_rest(k, v.clone());
    }
    from_settings(&s)
}
fn dialog() -> Uninstall {
    Uninstall::new(program(), false, opts(json!({})), None, G)
}
fn uninstalled(d: &mut Uninstall) {
    d.update(Msg::Start);
    d.update(Msg::Uninstalled(G, Ok(())));
}
fn file(path: &str, c: Confidence, size: u64) -> FileItem {
    FileItem { path: path.into(), confidence: Some(c), size_bytes: size, ..FileItem::default() }
}
fn scan() -> ScanResult {
    ScanResult {
        files: Group::of(vec![
            file(r"C:\Thing", Confidence::Certain, 100),
            file(r"C:\Data", Confidence::Likely, 50),
            file(r"C:\Maybe", Confidence::Possible, 7),
        ]),
        registry_keys: Group::of(vec![RegistryItem {
            path: r"HKCU\Software\Thing".into(),
            confidence: Some(Confidence::Likely),
            ..RegistryItem::default()
        }]),
        scheduled_tasks: Group::of(vec![TaskItem {
            name: "ThingUpdate".into(),
            path: r"\".into(),
            confidence: Some(Confidence::Possible),
            ..TaskItem::default()
        }]),
        ..ScanResult::default()
    }
}
fn reviewed(o: UninstallOptions) -> Uninstall {
    let mut d = Uninstall::new(program(), false, o, None, G);
    uninstalled(&mut d);
    d.update(Msg::Scanned(G, Ok(Box::new(scan()))));
    d
}
fn outcome(destination: Destination) -> RemovalOutcome {
    RemovalOutcome {
        program_name: "Thing 2.1.0".into(),
        created_at: Some(1),
        batch_dir: Some(r"C:\q\1-Thing".into()),
        files: vec![MovedFile { original_path: r"C:\Thing".into(), size_bytes: 100, ..MovedFile::default() }],
        failed_files: vec![FailedFile { path: r"C:\Locked".into(), reason: "in use".into() }],
        scheduled_for_reboot: vec![],
        registry_keys: vec![],
        failed_registry_keys: vec![],
        reg_files: vec![],
        total_size_bytes: 100,
        counts: Default::default(),
        destination,
        scheduled_tasks: None,
        restore_point: RestorePointResult { created: true, reason: None },
        limits: Default::default(),
    }
}

// ------------------------------------------------------------ the start

#[test]
fn starts_the_uninstaller_once_and_waits_for_it() {
    let mut d = dialog();
    assert_eq!(
        d.update(Msg::Start),
        [
            Effect::Uninstall { program_id: "Thing".into(), restore_point: true, generation: G },
            Effect::Stall { generation: G }
        ]
    );
    assert_eq!(d.step, Step::Uninstalling);
    assert!(d.busy());
    assert!(d.update(Msg::Start).is_empty(), "a second click starts nothing");
    assert!(d.update(Msg::Close).is_empty(), "nor closes a busy dialog");
}

#[test]
fn will_not_start_without_a_command_or_for_a_broken_program() {
    let mut none = Uninstall::new(Program { uninstall_string: None, ..program() }, false, opts(json!({})), None, G);
    assert!(none.update(Msg::Start).is_empty());
    let health = Health { orphaned: true, reason: Some("The uninstaller is missing.".into()), ..Health::default() };
    let mut broken = Uninstall::new(Program { health: Some(health), ..program() }, false, opts(json!({})), None, G);
    assert!(broken.broken);
    assert!(broken.update(Msg::Start).is_empty());
    assert_eq!(broken.search_term, "Thing", "searched for by its name without the version");
}

#[test]
fn says_what_runs_before_the_uninstaller_and_keeps_what_it_made() {
    let mut d = dialog();
    d.update(Msg::Start);
    d.update(Msg::Event(G, E::PreUninstall(PreStep::RestorePoint)));
    assert_eq!(d.progress_title, Some("uninstallModal.progress.creatingRestorePoint"));
    d.update(Msg::Event(G, E::RestorePoint(RestorePointResult { created: false, reason: Some("off".into()) })));
    assert_eq!(
        d.progress_title,
        Some("uninstallModal.progress.creatingRestorePoint"),
        "the answer does not clear the title"
    );
    d.update(Msg::Event(G, E::PreUninstall(PreStep::RegistryBackup)));
    assert_eq!(d.progress_title, Some("uninstallModal.progress.backingUpRegistry"));
    d.update(Msg::Event(G, E::Running { command: "x".into() }));
    assert_eq!(d.progress_title, None);
    let w = WizardEvent::Handover { reason: Handover::Personal, window: "Setup".into() };
    d.update(Msg::Event(G, E::Wizard(w.clone())));
    assert_eq!(d.wizard, Some(w));
    let fx = d.update(Msg::Uninstalled(G, Ok(())));
    let Effect::RecordHistory { fields, .. } = &fx[0] else { panic!("{fx:?}") };
    assert_eq!(fields["kind"], "uninstall");
    assert_eq!(fields["outcome"], "uninstalled");
    assert_eq!(fields["scanMode"], "moderate");
    assert_eq!(fields["restorePoint"], json!({ "created": false, "reason": "off" }));
    assert_eq!(fields["sizeBytes"], 5000);
}

#[test]
fn goes_on_to_the_scan_or_says_why_not() {
    let mut d = dialog();
    uninstalled(&mut d);
    assert_eq!(d.step, Step::Scanning, "without waiting to be asked");
    assert_eq!(d.update(Msg::Close), [Effect::Close { uninstalled: true }], "a scan only reads: it can be left");
    let mut off = Uninstall::new(program(), false, opts(json!({ "scanLeftoversAfterUninstall": false })), None, G);
    uninstalled(&mut off);
    assert_eq!(off.step, Step::NoScan);
    let mut still = dialog();
    still.update(Msg::Start);
    still.update(Msg::Event(G, E::Done { code: Some(0), still_installed: Some(true) }));
    assert!(still.update(Msg::Uninstalled(G, Ok(()))).is_empty(), "the history never says it was uninstalled");
    assert_eq!(still.step, Step::StillInstalled);
}

#[test]
fn a_failed_uninstall_goes_back_to_the_start_with_the_reason() {
    let mut d = dialog();
    d.update(Msg::Start);
    d.update(Msg::Uninstalled(G, Err("Failed to launch uninstaller: ENOENT".into())));
    assert_eq!((d.step, d.error.as_deref()), (Step::Confirm, Some("Failed to launch uninstaller: ENOENT")));
    let mut e = dialog();
    e.update(Msg::Start);
    e.update(Msg::Event(G, E::Error("disk full".into())));
    e.update(Msg::Uninstalled(G, Ok(())));
    assert_eq!((e.step, e.error.as_deref()), (Step::Confirm, Some("disk full")));
}

#[test]
fn stall_releases_after_30_s() {
    let mut d = dialog();
    d.update(Msg::Start);
    d.update(Msg::Stall(G));
    assert!(d.stalled && !d.busy());
    assert_eq!(d.update(Msg::Close), [Effect::Close { uninstalled: false }]);
}

#[test]
fn closed_dialog_ignores_late_exit() {
    let mut d = Uninstall::new(program(), false, opts(json!({})), None, G + 1);
    d.update(Msg::Start);
    assert!(d.update(Msg::Uninstalled(G, Ok(()))).is_empty());
    assert!(d.update(Msg::Stall(G)).is_empty());
    assert_eq!(d.step, Step::Uninstalling, "an exit from the old dialog changed nothing");
}

// ------------------------------------------------------------- the scan

#[test]
fn scans_by_the_derived_name_the_programs_own_anchors_and_the_chosen_depth() {
    let mut d = dialog();
    assert_eq!(d.update(Msg::ChooseScanMode(ScanMode::Advanced)), [Effect::SaveScanMode(ScanMode::Advanced)]);
    d.update(Msg::Start);
    let fx = d.update(Msg::Uninstalled(G, Ok(())));
    let [Effect::RecordHistory { .. }, Effect::Scan { job, generation }] = &fx[..] else { panic!("{fx:?}") };
    assert_eq!((job.name.as_str(), job.mode, *generation), ("Thing", ScanMode::Advanced, G));
    assert_eq!(job.anchors.install_location.as_deref(), Some(r"C:\Program Files\Thing"));
    assert_eq!(job.self_id.as_deref(), Some("Thing"));
    assert!(d.update(Msg::Scan).is_empty(), "single flight");
}

#[test]
fn a_failed_scan_can_be_tried_again_without_uninstalling_again() {
    let mut d = dialog();
    uninstalled(&mut d);
    d.update(Msg::Scanned(G, Err("timed out".into())));
    assert_eq!((d.step, d.error.as_deref()), (Step::ReadyToScan, Some("timed out")));
    let fx = d.update(Msg::Scan);
    assert!(matches!(fx[..], [Effect::Scan { .. }]), "{fx:?}");
    assert_eq!((d.step, d.error.as_deref()), (Step::Scanning, None));
}

#[test]
fn the_history_line_gets_its_count_whichever_arrives_first() {
    let found = |fx: &[Effect]| match fx {
        [Effect::PatchHistory { id, fields }] => (id.clone(), fields["leftoversFound"].clone()),
        _ => panic!("{fx:?}"),
    };
    let mut d = dialog();
    uninstalled(&mut d);
    assert!(d.update(Msg::HistoryId(G, Some("h1".into()))).is_empty());
    let first = found(&d.update(Msg::Scanned(G, Ok(Box::new(scan())))));
    let mut late = dialog();
    uninstalled(&mut late);
    assert!(late.update(Msg::Scanned(G, Ok(Box::new(scan())))).is_empty());
    assert_eq!(found(&late.update(Msg::HistoryId(G, Some("h1".into())))), first);
}

#[test]
fn possible_never_preselected() {
    let ticked = reviewed(opts(json!({ "preselectLeftovers": true })));
    assert_eq!(ticked.step, Step::Review);
    let keys: Vec<&str> = ticked.selected.iter().map(String::as_str).collect();
    assert_eq!(keys, ["files:0", "files:1", "registryKeys:0"]);
    let plain = reviewed(opts(json!({})));
    assert!(plain.selected.is_empty(), "nothing ticked unless Settings says so");
}

#[test]
fn auto_remove_only_for_quarantine() {
    let mut recycle = Uninstall::new(program(), false, opts(json!({ "leftoverDestination": "recycle" })), None, G);
    recycle.update(Msg::AutoRemove(true));
    assert!(!recycle.auto_remove && !recycle.auto_remove_offered());
    let mut q = dialog();
    q.update(Msg::AutoRemove(true));
    assert!(q.auto_remove);
    uninstalled(&mut q);
    let fx = q.update(Msg::Scanned(G, Ok(Box::new(scan()))));
    let Some(Effect::Remove { request, .. }) = fx.last() else { panic!("{fx:?}") };
    assert_eq!(request.files, [r"C:\Thing", r"C:\Data"], "everything but Possible, without a review");
    assert_eq!(q.step, Step::Removing);
}

// ----------------------------------------------------------- the review

#[test]
fn ticks_and_bulk_selects_by_tier_never_offering_it_for_possible() {
    let mut d = reviewed(opts(json!({})));
    d.update(Msg::Toggle("files:2".into()));
    assert!(d.selected.contains("files:2"));
    d.update(Msg::Toggle("files:2".into()));
    assert!(d.selected.is_empty());
    let s = scan();
    assert_eq!(tier_keys(&s, Some(Confidence::Likely)), ["files:1", "registryKeys:0"]);
    assert!(offer_bulk_select(&s, Some(Confidence::Likely)));
    assert!(!offer_bulk_select(&s, Some(Confidence::Certain)), "one row needs no Select all");
    assert!(!offer_bulk_select(&s, Some(Confidence::Possible)));
    d.update(Msg::BulkSelect(Some(Confidence::Likely)));
    assert_eq!(d.selected.len(), 2);
    d.update(Msg::BulkSelect(Some(Confidence::Likely)));
    assert!(d.selected.is_empty(), "all selected: the button clears them");
    assert!(d.is_group_open(Some(Confidence::Likely), "files"));
    assert!(!d.is_group_open(Some(Confidence::Possible), "files"), "Possible starts folded");
    d.update(Msg::ToggleGroup("possible:files".into()));
    assert!(d.is_group_open(Some(Confidence::Possible), "files"));
}

#[test]
fn counts_sizes_notes_and_failures() {
    let mut s = scan();
    assert_eq!(total_items(&s), 5);
    let selected = ["files:0".to_owned(), "registryKeys:0".to_owned()].into();
    assert_eq!(selected_size(&s, &selected), 100);
    s.registry_keys.ok = false;
    assert_eq!(failed_groups(&s), ["registryKeys"]);
    let value = RegistryItem { path: r"HKCU\Run".into(), value_name: Some("Thing".into()), ..RegistryItem::default() };
    assert_eq!(item_note(&value), Some(Note::ValueOnly("Thing".into())));
    let labelled = RegistryItem { value_label: Some("Readable".into()), ..value };
    assert_eq!(item_note(&labelled), Some(Note::ValueOnly("Readable".into())));
    let entry = RegistryItem { is_uninstall_entry: true, ..RegistryItem::default() };
    assert_eq!(item_note(&entry), Some(Note::UninstallEntry));
}

// ----------------------------------------------------------- the removal

#[test]
fn removes_what_is_ticked_and_closes_when_nothing_is() {
    let mut d = reviewed(opts(json!({})));
    assert_eq!(d.update(Msg::Confirm), [Effect::Close { uninstalled: true }]);
    d.update(Msg::Toggle("files:0".into()));
    d.update(Msg::Toggle("registryKeys:0".into()));
    let fx = d.update(Msg::Confirm);
    let Effect::Remove { request, .. } = &fx[0] else { panic!("{fx:?}") };
    assert_eq!(
        (request.files.len(), request.registry_keys.len(), request.destination),
        (1, 1, Destination::Quarantine)
    );
    assert_eq!(d.step, Step::Removing);
    assert!(d.update(Msg::Confirm).is_empty(), "single flight");
}

#[test]
fn records_the_removal_on_the_uninstalls_own_entry_and_offers_an_undo() {
    let mut d = reviewed(opts(json!({})));
    d.update(Msg::HistoryId(G, Some("abc".into())));
    d.update(Msg::Toggle("files:0".into()));
    d.update(Msg::Confirm);
    let fx = d.update(Msg::Removed(G, Ok(Box::new(outcome(Destination::Quarantine)))));
    assert_eq!(d.step, Step::Done);
    let Effect::PatchHistory { id, fields } = &fx[0] else { panic!("{fx:?}") };
    assert_eq!(id, "abc");
    assert_eq!((fields["outcome"].clone(), fields["failedCount"].clone()), (json!("partial"), json!(1)));
    assert_eq!(fx[1], Effect::OfferUndo { program_name: "Thing 2.1.0".into(), batch: PathBuf::from(r"C:\q\1-Thing") });
}

#[test]
fn offers_no_undo_for_the_recycle_bin_or_a_permanent_delete() {
    let mut d = reviewed(opts(json!({ "leftoverDestination": "recycle" })));
    d.update(Msg::Toggle("files:0".into()));
    d.update(Msg::Confirm);
    let mut gone = outcome(Destination::Recycle);
    gone.batch_dir = None;
    let fx = d.update(Msg::Removed(G, Ok(Box::new(gone))));
    assert!(!fx.iter().any(|e| matches!(e, Effect::OfferUndo { .. })));
}

#[test]
fn a_forced_removal_without_an_uninstall_writes_its_own_entry() {
    let health = Health { orphaned: true, reason: Some("gone".into()), ..Health::default() };
    let mut d = Uninstall::new(Program { health: Some(health), ..program() }, false, opts(json!({})), None, G);
    let fx = d.update(Msg::ForcedScan);
    let Effect::ForcedScan { job, .. } = &fx[0] else { panic!("{fx:?}") };
    assert_eq!(job.name, "Thing");
    d.update(Msg::Scanned(G, Ok(Box::new(scan()))));
    assert_eq!(d.step, Step::Review);
    d.update(Msg::Toggle("files:0".into()));
    d.update(Msg::Confirm);
    let fx = d.update(Msg::Removed(G, Ok(Box::new(outcome(Destination::Quarantine)))));
    let Effect::RecordHistory { fields, .. } = &fx[0] else { panic!("{fx:?}") };
    assert_eq!(fields["kind"], "forced");
    assert_eq!(fields["programName"], "Thing 2.1.0");
}

/// A forced removal never ran the program's own uninstaller, yet it deletes
/// the Uninstall key: closing the summary has to read the list again, or the
/// row stays (found by the Phase 2b review; 3.x's `closeDialog` always does).
#[test]
fn closing_after_a_forced_removal_refreshes_the_list() {
    let health = Health { orphaned: true, reason: Some("gone".into()), ..Health::default() };
    let mut d = Uninstall::new(Program { health: Some(health), ..program() }, false, opts(json!({})), None, G);
    d.update(Msg::ForcedScan);
    d.update(Msg::Scanned(G, Ok(Box::new(scan()))));
    d.update(Msg::Toggle("files:0".into()));
    d.update(Msg::Confirm);
    d.update(Msg::Removed(G, Ok(Box::new(outcome(Destination::Quarantine)))));
    assert_eq!(d.step, Step::Done);
    assert_eq!(d.update(Msg::Close), [Effect::Close { uninstalled: true }]);
}

/// A dialog nobody has touched changes nothing, so it does not refresh.
#[test]
fn closing_an_untouched_dialog_does_not_refresh() {
    let mut d = dialog();
    assert_eq!(d.update(Msg::Close), [Effect::Close { uninstalled: false }]);
}

#[test]
fn a_failed_forced_scan_goes_back_to_the_start_and_an_empty_name_searches_nothing() {
    let health = Health { orphaned: true, reason: Some("gone".into()), ..Health::default() };
    let mut d = Uninstall::new(Program { health: Some(health), ..program() }, false, opts(json!({})), None, G);
    d.update(Msg::SearchTerm("   ".into()));
    assert!(d.update(Msg::ForcedScan).is_empty());
    d.update(Msg::SearchTerm("Thing".into()));
    d.update(Msg::ForcedScan);
    d.update(Msg::Scanned(G, Err("boom".into())));
    assert_eq!((d.step, d.error.as_deref()), (Step::Confirm, Some("boom")));
}

#[test]
fn a_failed_removal_lands_on_the_review() {
    let mut d = reviewed(opts(json!({})));
    d.update(Msg::Toggle("files:0".into()));
    d.update(Msg::Confirm);
    d.update(Msg::Removed(G, Err("EPERM".into())));
    assert_eq!((d.step, d.error.as_deref()), (Step::Review, Some("EPERM")));
}

#[test]
fn failures_listed_under_the_summary() {
    let mut d = reviewed(opts(json!({})));
    d.update(Msg::Toggle("files:0".into()));
    d.update(Msg::Confirm);
    d.update(Msg::Removed(G, Ok(Box::new(outcome(Destination::Quarantine)))));
    let removal = d.removal.as_ref().unwrap();
    assert_eq!(removal.failed_files[0].path, r"C:\Locked");
    // The summary figures count only what went; the failure is listed apart.
    assert_eq!(
        prune_app::uninstall::flow::removal_counts_of(removal).file_count,
        0,
        "counts come from the outcome's own counts"
    );
}

#[test]
fn a_standalone_folder_is_scanned_advanced_and_its_mode_never_saved() {
    let mut d = Uninstall::standalone(program(), opts(json!({})), G);
    assert!(d.broken && d.standalone);
    assert_eq!(d.scan_mode(), ScanMode::Advanced);
    assert!(d.update(Msg::ChooseScanMode(ScanMode::Safe)).is_empty());
    assert_eq!(d.scan_mode(), ScanMode::Safe);
}

// ------------------------------------------------- the restore point's tick

#[test]
fn a_restore_point_is_ticked_and_can_be_left_out_of_one_run() {
    let mut d = dialog();
    assert!(d.opts.restore_point_before_uninstall, "ticked unless switched off in Settings");
    assert!(d.update(Msg::RestorePoint(false)).is_empty(), "nothing is saved");
    assert!(!d.opts.restore_point_before_uninstall);
    d.update(Msg::RestorePoint(true));
    assert!(d.opts.restore_point_before_uninstall);
    let off = opts(json!({ "restorePointEveryUninstall": false }));
    assert!(!Uninstall::new(program(), false, off, None, G).opts.restore_point_before_uninstall);
}

#[test]
fn the_tick_cannot_change_once_the_uninstaller_runs() {
    let mut d = dialog();
    d.update(Msg::Start);
    d.update(Msg::RestorePoint(false));
    assert!(d.opts.restore_point_before_uninstall);
}

#[test]
fn the_run_is_told_whether_to_make_the_restore_point() {
    for tick in [true, false] {
        let mut d = dialog();
        d.update(Msg::RestorePoint(tick));
        let fx = d.update(Msg::Start);
        assert!(
            fx.iter().any(|e| matches!(e, Effect::Uninstall { restore_point, .. } if *restore_point == tick)),
            "{tick}: {fx:?}"
        );
    }
}

#[test]
fn a_restore_point_that_was_not_made_is_said_so() {
    let missing = RestorePointResult { created: false, reason: Some("System Protection is off".into()) };
    let mut d = dialog();
    d.update(Msg::Start);
    d.update(Msg::Event(G, E::RestorePoint(missing.clone())));
    assert_eq!(d.restore_point_missing(), Some(&missing));

    let mut made = dialog();
    made.update(Msg::Start);
    made.update(Msg::Event(G, E::RestorePoint(RestorePointResult { created: true, reason: None })));
    assert_eq!(made.restore_point_missing(), None);
}

fn without_point(reason: &str) -> Uninstall {
    let mut d = dialog();
    d.update(Msg::Start);
    let missing = RestorePointResult { created: false, reason: Some(reason.into()) };
    d.update(Msg::Event(G, E::RestorePoint(missing)));
    d
}

#[test]
fn protection_is_offered_only_when_it_is_what_is_wrong() {
    use prune_app::uninstall::dialog::Protect;
    use prune_core::uninstall::restore_point::PROTECTION_OFF;
    let mut other = without_point("Windows would not let Prune make one");
    assert!(other.update(Msg::TurnOnProtection).is_empty());

    let mut d = without_point(PROTECTION_OFF);
    assert_eq!(d.update(Msg::TurnOnProtection), [Effect::TurnOnProtection { generation: G }]);
    assert_eq!(d.protect, Protect::Turning);
    assert!(d.update(Msg::TurnOnProtection).is_empty(), "once at a time");
    d.update(Msg::ProtectionAnswer(G, Err("access denied".into())));
    assert_eq!(d.protect, Protect::Failed("access denied".into()));
    assert!(!d.update(Msg::TurnOnProtection).is_empty(), "can be tried again");
    d.update(Msg::ProtectionAnswer(G, Ok(())));
    assert_eq!(d.protect, Protect::On);
    assert!(d.update(Msg::TurnOnProtection).is_empty());
}

#[test]
fn an_answer_for_an_earlier_dialog_changes_nothing() {
    use prune_app::uninstall::dialog::Protect;
    let mut d = without_point(prune_core::uninstall::restore_point::PROTECTION_OFF);
    d.update(Msg::TurnOnProtection);
    d.update(Msg::ProtectionAnswer(G + 1, Ok(())));
    assert_eq!(d.protect, Protect::Turning);
}
