//! Batch uninstall as state (`BatchUninstallModal`'s render, `.order`,
//! `.settings`, `.store` and `.undo` cases; `batchOrder.test.js`).
use std::path::PathBuf;

use prune_app::uninstall::batch::{
    Batch, Effect, Msg, Phase, Status, delegates, order_batch, own_folder, uninstaller_executable,
};
use prune_core::leftovers::model::{Confidence, FileItem, Group, ScanResult};
use prune_core::programs::model::{Program, Source};
use prune_core::removal::leftovers::RemovalOutcome;
use prune_core::removal::model::{Destination, MovedFile};
use prune_core::settings::Settings;
use prune_core::uninstall::model::{RestorePointResult, UninstallEvent};
use prune_core::uninstall::options::{UninstallOptions, from_settings};
use serde_json::json;

const G: u64 = 3;

fn prog(id: &str, name: &str, uninstall: &str) -> Program {
    Program {
        id: id.into(),
        name: name.into(),
        uninstall_string: Some(uninstall.into()),
        size_bytes: Some(10),
        ..Program::default()
    }
}
fn steam() -> Program {
    prog("steam", "Steam", r#""C:\Program Files (x86)\Steam\uninstall.exe""#)
}
fn game(id: &str, app: u32) -> Program {
    prog(id, id, &format!(r#""C:\Program Files (x86)\Steam\steam.exe" steam://uninstall/{app}"#))
}
fn store(id: &str) -> Program {
    Program {
        id: id.into(),
        name: id.into(),
        source: Source::Store,
        package_full_name: Some(format!("{id}_1.0_x64__abc")),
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
fn batch(programs: &[Program], o: UninstallOptions) -> Batch {
    Batch::new(programs, o, "Batch uninstall: 2 programs".into(), G)
}
fn finish(b: &mut Batch, id: &str, ok: bool) -> Vec<Effect> {
    b.update(Msg::ProgramDone(G, id.into(), if ok { Ok(()) } else { Err("exit 1603".into()) }))
}
fn running(fx: &[Effect]) -> Option<String> {
    fx.iter().find_map(|e| match e {
        Effect::RunProgram { program, .. } => Some(program.id.clone()),
        _ => None,
    })
}

// ---------------------------------------------------------------- order

#[test]
fn reads_the_uninstallers_own_file_and_who_delegates() {
    assert_eq!(
        uninstaller_executable(r#""C:\Program Files\App\uninstall.exe" /S"#).as_deref(),
        Some(r"c:\program files\app\uninstall.exe")
    );
    assert_eq!(
        uninstaller_executable(r"C:\Program Files (x86)\Overwolf\OWUninstaller.exe --uninstall-app=abc").as_deref(),
        Some(r"c:\program files (x86)\overwolf\owuninstaller.exe")
    );
    assert_eq!(
        uninstaller_executable(r"C:\Launcher\launch.exe steam://uninstall/1").as_deref(),
        Some(r"c:\launcher\launch.exe")
    );
    assert_eq!(
        uninstaller_executable(r"C:\\Overwolf\\\\OWUninstaller.exe").as_deref(),
        Some(r"c:\overwolf\owuninstaller.exe")
    );
    assert_eq!(uninstaller_executable(""), None);
    assert!(delegates(&game("mr", 1).uninstall_string.unwrap()));
    assert!(delegates(r"C:\Overwolf\OWUninstaller.exe --uninstall-app-id=abc"));
    assert!(!delegates(&steam().uninstall_string.unwrap()));
    assert_eq!(own_folder(&steam()).as_deref(), Some(r"c:\program files (x86)\steam"));
    assert_eq!(own_folder(&game("mr", 1)), None);
    assert_eq!(own_folder(&prog("msi", "M", "MsiExec.exe /X{GUID}")), None);
    let ubi = Program {
        install_location: Some(r"C:\Program Files (x86)\Ubisoft\Ubisoft Game Launcher".into()),
        ..prog("ubi", "Ubisoft", "x")
    };
    assert_eq!(own_folder(&ubi).as_deref(), Some(r"c:\program files (x86)\ubisoft\ubisoft game launcher"));
}

#[test]
fn runs_every_game_before_the_launcher_it_uninstalls_through_keeping_their_order() {
    let (ordered, runs_before) = order_batch(&[steam(), game("wf", 2), game("mr", 1)]);
    assert_eq!(ordered.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["wf", "mr", "steam"]);
    assert_eq!(runs_before.get("mr").map(String::as_str), Some("Steam"));
    let b = batch(&[steam(), game("mr", 1)], opts(json!({})));
    assert_eq!(b.programs[0].id, "mr");
}

// --------------------------------------------------------------- the run

#[test]
fn runs_one_program_at_a_time_and_writes_a_history_line_for_each() {
    let mut b = batch(&[prog("a", "A", "a.exe"), prog("b", "B", "b.exe")], opts(json!({})));
    let fx = b.update(Msg::Start);
    assert_eq!(running(&fx).as_deref(), Some("a"));
    assert!(b.busy());
    assert!(b.update(Msg::Start).is_empty(), "single flight");
    assert!(b.update(Msg::Close).is_empty(), "no closing while it runs");
    let fx = finish(&mut b, "a", true);
    let Effect::RecordHistory(fields) = &fx[0] else { panic!("{fx:?}") };
    assert_eq!(
        (fields["kind"].clone(), fields["programName"].clone(), fields["outcome"].clone()),
        (json!("batch"), json!("A"), json!("uninstalled"))
    );
    assert_eq!(running(&fx).as_deref(), Some("b"));
    let fx = finish(&mut b, "b", false);
    assert_eq!(b.statuses["b"], Status::Failed("exit 1603".into()));
    assert_eq!(b.phase, Phase::Scanning, "without waiting to be asked");
    assert!(matches!(fx.last(), Some(Effect::ScanAll { .. })), "{fx:?}");
    assert_eq!(b.scannable, ["a"], "only what was uninstalled is scanned");
}

#[test]
fn an_error_from_the_uninstaller_fails_that_program() {
    let mut b = batch(&[prog("a", "A", "a.exe")], opts(json!({})));
    b.update(Msg::Start);
    b.update(Msg::Event(G, "a".into(), UninstallEvent::Error("disk full".into())));
    finish(&mut b, "a", true);
    assert_eq!(b.statuses["a"], Status::Failed("disk full".into()));
}

#[test]
fn stops_between_programs_and_says_what_was_not_started() {
    let mut b = batch(&[prog("a", "A", "a.exe"), prog("b", "B", "b.exe"), prog("c", "C", "c.exe")], opts(json!({})));
    b.update(Msg::Start);
    b.update(Msg::Stall(G, "a".into()));
    assert!(b.stalled);
    b.update(Msg::Stop);
    assert!(b.stopping);
    let fx = finish(&mut b, "a", true);
    assert_eq!(running(&fx), None, "nothing else starts");
    assert_eq!((b.statuses["b"].clone(), b.statuses["c"].clone()), (Status::Skipped, Status::Skipped));
}

#[test]
fn removes_store_apps_through_windows_and_never_scans_for_them() {
    let mut b = batch(&[store("Calc"), prog("a", "A", "a.exe")], opts(json!({})));
    assert_eq!(b.store_count(), 1);
    let fx = b.update(Msg::Start);
    assert_eq!(running(&fx).as_deref(), Some("Calc"));
    let fx = finish(&mut b, "Calc", true);
    let Effect::RecordHistory(fields) = &fx[0] else { panic!("{fx:?}") };
    assert_eq!(fields["kind"], "store");
    finish(&mut b, "a", true);
    assert_eq!(b.scannable, ["a"]);
    let mut only = batch(&[store("Calc")], opts(json!({})));
    only.update(Msg::Start);
    finish(&mut only, "Calc", true);
    assert_eq!(only.phase, Phase::Review, "nothing to scan: straight to the end");
    assert_eq!(only.scan_count, 0);
}

#[test]
fn goes_straight_to_the_end_when_the_scan_is_turned_off() {
    let mut b = batch(&[prog("a", "A", "a.exe")], opts(json!({ "scanLeftoversAfterUninstall": false })));
    b.update(Msg::Start);
    finish(&mut b, "a", true);
    assert_eq!((b.phase, b.scan_count), (Phase::Review, 0));
}

// ------------------------------------------------------- scan and review

fn scans() -> Vec<(String, ScanResult)> {
    let one = |path: &str, c: Confidence| ScanResult {
        files: Group::of(vec![FileItem {
            path: path.into(),
            confidence: Some(c),
            size_bytes: 5,
            ..FileItem::default()
        }]),
        ..ScanResult::default()
    };
    vec![("A".into(), one(r"C:\A", Confidence::Certain)), ("B".into(), one(r"C:\B", Confidence::Possible))]
}

#[test]
fn scans_every_uninstalled_program_into_one_review() {
    let mut b =
        batch(&[prog("a", "A 1.0", "a.exe"), prog("b", "B", "b.exe")], opts(json!({ "preselectLeftovers": true })));
    b.update(Msg::Start);
    finish(&mut b, "a", true);
    let fx = finish(&mut b, "b", true);
    let Some(Effect::ScanAll { jobs, .. }) = fx.last() else { panic!("{fx:?}") };
    assert_eq!(
        jobs.iter().map(|(n, j)| (n.as_str(), j.name.as_str())).collect::<Vec<_>>(),
        [("A 1.0", "A"), ("B", "B")]
    );
    b.update(Msg::Scanned(G, Ok(scans())));
    assert_eq!((b.phase, b.scan_count), (Phase::Review, 2));
    assert_eq!(b.leftovers.as_ref().unwrap().files.items.len(), 2);
    assert_eq!(b.selected.iter().map(String::as_str).collect::<Vec<_>>(), ["files:0"], "Possible never ticked");
}

#[test]
fn a_failed_scan_can_be_tried_again() {
    let mut b = batch(&[prog("a", "A", "a.exe")], opts(json!({})));
    b.update(Msg::Start);
    finish(&mut b, "a", true);
    b.update(Msg::Scanned(G, Err("timeout".into())));
    assert_eq!((b.phase, b.error.as_deref()), (Phase::ReadyToScan, Some("timeout")));
    let fx = b.update(Msg::Scan);
    assert!(matches!(fx[..], [Effect::ScanAll { .. }]), "{fx:?}");
    assert_eq!((b.phase, b.error.as_deref()), (Phase::Scanning, None));
}

#[test]
fn removes_once_under_the_batchs_name_and_offers_one_undo() {
    let mut b = batch(&[prog("a", "A", "a.exe")], opts(json!({})));
    b.update(Msg::Start);
    finish(&mut b, "a", true);
    b.update(Msg::Scanned(G, Ok(scans())));
    assert_eq!(b.update(Msg::Confirm), [Effect::Close { finished: true }], "nothing ticked: just close");
    b.update(Msg::Toggle("files:0".into()));
    let fx = b.update(Msg::Confirm);
    let Effect::Remove { request, .. } = &fx[0] else { panic!("{fx:?}") };
    assert_eq!(
        (request.program_name.as_str(), request.files.len(), request.destination),
        ("Batch uninstall: 2 programs", 1, Destination::Quarantine)
    );
    let outcome = RemovalOutcome {
        program_name: "Batch uninstall: 2 programs".into(),
        created_at: Some(1),
        batch_dir: Some(r"C:\q\1-Batch".into()),
        files: vec![MovedFile { original_path: r"C:\A".into(), size_bytes: 5, ..MovedFile::default() }],
        failed_files: vec![],
        scheduled_for_reboot: vec![],
        registry_keys: vec![],
        failed_registry_keys: vec![],
        reg_files: vec![],
        total_size_bytes: 5,
        counts: Default::default(),
        destination: Destination::Quarantine,
        scheduled_tasks: None,
        restore_point: Default::default(),
        limits: Default::default(),
    };
    let fx = b.update(Msg::Removed(G, Ok(Box::new(outcome))));
    assert_eq!(
        fx,
        [Effect::OfferUndo {
            program_name: "Batch uninstall: 2 programs".into(),
            batch: PathBuf::from(r"C:\q\1-Batch")
        }]
    );
    assert_eq!(b.phase, Phase::Done);
}

#[test]
fn drops_answers_meant_for_an_older_dialog() {
    let mut b = Batch::new(&[prog("a", "A", "a.exe")], opts(json!({})), "x".into(), G + 1);
    b.update(Msg::Start);
    assert!(b.update(Msg::ProgramDone(G, "a".into(), Ok(()))).is_empty());
    assert_eq!(b.statuses["a"], Status::Running);
}

/// Its files were offered for deletion, already ticked, as if they were
/// left behind (2026-12-25).
#[test]
fn a_program_that_is_still_installed_is_neither_recorded_nor_scanned() {
    let mut b = batch(&[prog("a", "A", "a.exe"), prog("b", "B", "b.exe")], opts(json!({})));
    b.update(Msg::Start);
    let still = |now| UninstallEvent::Done { code: Some(1), still_installed: Some(now) };
    b.update(Msg::Event(G, "a".into(), still(true)));
    let fx = finish(&mut b, "a", true);
    assert_eq!(b.statuses["a"], Status::StillInstalled);
    assert!(!fx.iter().any(|e| matches!(e, Effect::RecordHistory(_))), "{fx:?}");
    b.update(Msg::Event(G, "b".into(), still(false)));
    finish(&mut b, "b", true);
    assert_eq!(b.scannable, ["b"]);
}

#[test]
fn one_tick_decides_the_restore_point_for_the_whole_batch() {
    let mut b = batch(&[prog("a", "A", r#""C:\A\u.exe""#), prog("b", "B", r#""C:\B\u.exe""#)], opts(json!({})));
    assert!(b.opts.restore_point_before_uninstall);
    b.update(Msg::RestorePoint(false));
    assert!(!b.opts.restore_point_before_uninstall);
    b.update(Msg::Start);
    b.update(Msg::RestorePoint(true));
    assert!(!b.opts.restore_point_before_uninstall, "not once it runs");
}

#[test]
fn every_program_of_a_batch_is_run_with_the_batch_choice() {
    let mut b = batch(&[prog("a", "A", r#""C:\A\u.exe""#), prog("b", "B", r#""C:\B\u.exe""#)], opts(json!({})));
    b.update(Msg::RestorePoint(false));
    let mut fx = b.update(Msg::Start);
    for id in ["a", "b"] {
        assert!(fx.iter().any(|e| matches!(e, Effect::RunProgram { restore_point: false, .. })), "{id}: {fx:?}");
        fx = finish(&mut b, id, true);
    }
}

#[test]
fn a_batch_says_so_only_when_no_program_got_a_restore_point() {
    let point = |created| {
        UninstallEvent::RestorePoint(RestorePointResult { created, reason: (!created).then(|| "off".into()) })
    };
    let two = [prog("a", "A", "a.exe"), prog("b", "B", "b.exe")];
    for (first, second, missing) in [(false, false, true), (true, false, false), (false, true, false)] {
        let mut b = batch(&two, opts(json!({})));
        b.update(Msg::Start);
        b.update(Msg::Event(G, "a".into(), point(first)));
        finish(&mut b, "a", true);
        b.update(Msg::Event(G, "b".into(), point(second)));
        assert_eq!(b.restore_point_missing().is_some(), missing, "{first} {second}");
    }
}

#[test]
fn store_apps_alone_offer_no_restore_point_because_none_is_made() {
    assert!(!batch(&[store("x"), store("y")], opts(json!({}))).restore_point_offered());
    assert!(batch(&[store("x"), prog("a", "A", "a.exe")], opts(json!({}))).restore_point_offered());
}

#[test]
fn a_batch_offers_protection_the_same_way() {
    use prune_app::uninstall::dialog::Protect;
    use prune_core::uninstall::restore_point::PROTECTION_OFF;
    let mut b = batch(&[prog("a", "A", "a.exe")], opts(json!({})));
    b.update(Msg::Start);
    assert!(b.update(Msg::TurnOnProtection).is_empty(), "nothing is known yet");
    let missing = RestorePointResult { created: false, reason: Some(PROTECTION_OFF.into()) };
    b.update(Msg::Event(G, "a".into(), UninstallEvent::RestorePoint(missing)));
    assert_eq!(b.update(Msg::TurnOnProtection), [Effect::TurnOnProtection { generation: G }]);
    b.update(Msg::ProtectionAnswer(G, Ok(())));
    assert_eq!(b.protect, Protect::On);
}
