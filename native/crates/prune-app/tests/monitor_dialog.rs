//! The Install with monitoring dialog (3.x `InstallMonitorDialog.jsx`): what it
//! asks on opening, when it polls, what it will not start twice, and how it
//! words a record and a file name.

use prune_app::uninstall::monitor::{
    Effect, ImportToast, Installed, MonitorDialog, Msg, ToastTone, installed_here, trace_file_name,
};
use prune_core::monitor::session::{State, Status, TraceInfo};
use prune_core::monitor::tracefile::{FileError, Imported};
use prune_core::monitor::traces::Summary;

const G: u64 = 3;

fn opened() -> MonitorDialog {
    MonitorDialog::new(vec![], "2026-12-20".into(), G).0
}

fn status(state: State) -> Status {
    Status {
        state: Some(state),
        installer_path: Some(r"C:\dl\setup.exe".into()),
        started_at: Some(1),
        ..Status::default()
    }
}

fn summary(id: &str, name: Option<&str>, key: Option<&str>) -> Summary {
    Summary {
        id: id.into(),
        created_at: 1,
        installer: r"C:\dl\setup.exe".into(),
        program_name: name.map(str::to_owned),
        publisher: None,
        version: None,
        registry_key: key.map(str::to_owned),
        also_installed: vec![],
        file_count: 4,
        registry_count: 2,
        task_count: 0,
        service_count: 0,
        partial: false,
        imported_at: None,
    }
}

// ------------------------------------------------------------------ opening

#[test]
fn opening_asks_where_the_monitor_is_and_what_has_been_recorded() {
    let (d, fx) = MonitorDialog::new(vec![], "2026-12-20".into(), G);
    assert_eq!(fx, [Effect::Poll { generation: G }, Effect::LoadTraces { generation: G }]);
    assert!(!d.busy() && !d.running());
}

#[test]
fn a_monitor_already_running_is_found_where_it_was() {
    let mut d = opened();
    let fx = d.update(Msg::Polled(G, status(State::Installing)));
    assert!(d.running());
    assert_eq!(fx, [Effect::PollAfter { generation: G }], "and polling resumes");
}

// ------------------------------------------------------------------ polling

#[test]
fn it_polls_while_something_runs_and_never_has_two_timers() {
    let mut d = opened();
    d.update(Msg::Polled(G, status(State::Installing)));
    assert!(d.update(Msg::Polled(G, status(State::Installing))).is_empty(), "a timer is already waiting");
    assert_eq!(d.update(Msg::Poll(G)), [Effect::Poll { generation: G }]);
    assert_eq!(d.update(Msg::Polled(G, status(State::Installing))), [Effect::PollAfter { generation: G }]);
}

#[test]
fn it_stops_polling_when_the_monitor_stops_and_reloads_the_records_when_one_is_made() {
    let mut d = opened();
    d.update(Msg::Polled(G, status(State::Analyzing)));
    d.update(Msg::Poll(G));
    let done = Status {
        state: Some(State::Done),
        trace: Some(TraceInfo {
            id: "aaaaaaaaaaaaaaaa".into(),
            program_name: Some("Acme".into()),
            file_count: 3,
            registry_count: 1,
            task_count: 0,
            service_count: 0,
            partial: false,
        }),
        ..status(State::Done)
    };
    assert_eq!(d.update(Msg::Polled(G, done.clone())), [Effect::LoadTraces { generation: G }], "no more polling");
    // The same finished status again does not reload.
    assert!(d.update(Msg::Polled(G, done)).is_empty());
}

#[test]
fn a_new_a_deleted_and_an_imported_record_are_shown_in_the_program_list_too() {
    let mut d = opened();
    let one = || summary("aaaaaaaaaaaaaaaa", Some("Acme"), None);
    assert!(d.update(Msg::Traces(G, vec![])).is_empty(), "what was there already is no news");
    assert!(!d.changed);
    assert_eq!(d.update(Msg::Traces(G, vec![one()])), [Effect::ReadPrograms], "the badge, and the program itself");
    assert!(d.changed);
    assert!(d.update(Msg::Traces(G, vec![one()])).is_empty());
    assert_eq!(d.update(Msg::Traces(G, vec![])), [Effect::ReadPrograms]);
}

#[test]
fn an_answer_for_another_dialog_is_dropped() {
    let mut d = opened();
    assert!(d.update(Msg::Polled(G + 1, status(State::Installing))).is_empty());
    assert!(!d.running());
    assert!(d.update(Msg::Traces(G + 1, vec![summary("a", None, None)])).is_empty());
    assert!(d.traces.is_empty());
}

// ------------------------------------------------------------------- starting

#[test]
fn it_will_not_start_without_an_installer_or_twice() {
    let mut d = opened();
    assert!(d.update(Msg::Start).is_empty());
    d.update(Msg::Path("   ".into()));
    assert!(d.update(Msg::Start).is_empty(), "blanks are not a path");
    d.update(Msg::Path(r"  C:\dl\setup.exe ".into()));
    assert_eq!(d.update(Msg::Start), [Effect::Start { generation: G, path: r"C:\dl\setup.exe".into() }]);
    assert!(d.busy(), "Escape is off while the first snapshot is taken");
    assert!(d.update(Msg::Close).is_empty());
    assert!(d.update(Msg::Start).is_empty(), "no second start");
}

#[test]
fn a_start_that_worked_looks_at_the_monitor_and_one_that_failed_says_why() {
    let mut d = opened();
    d.update(Msg::Path(r"C:\dl\setup.exe".into()));
    d.update(Msg::Start);
    assert_eq!(d.update(Msg::Started(G, Ok(()))), [Effect::Poll { generation: G }]);
    assert!(!d.busy());
    let mut e = opened();
    e.update(Msg::Path(r"C:\dl\setup.exe".into()));
    e.update(Msg::Start);
    e.update(Msg::Started(G, Err("That file does not exist.".into())));
    assert_eq!(e.error.as_deref(), Some("start:That file does not exist."));
    assert!(!e.busy());
}

#[test]
fn it_will_not_start_while_one_is_running() {
    let mut d = opened();
    d.update(Msg::Polled(G, status(State::Installing)));
    d.update(Msg::Path(r"C:\dl\other.exe".into()));
    assert!(d.update(Msg::Start).is_empty());
}

#[test]
fn browse_fills_the_path_and_cancelling_the_dialog_changes_nothing() {
    let mut d = opened();
    assert_eq!(d.update(Msg::Browse), [Effect::PickInstaller { generation: G }]);
    d.update(Msg::Picked(G, Ok(Some(r"C:\dl\a.exe".into()))));
    assert_eq!(d.installer_path, r"C:\dl\a.exe");
    d.update(Msg::Picked(G, Ok(None)));
    assert_eq!(d.installer_path, r"C:\dl\a.exe");
    d.update(Msg::Picked(G, Err("no dialog".into())));
    assert_eq!(d.error.as_deref(), Some("pick:no dialog"));
}

// -------------------------------------------------------- finishing, cancelling

#[test]
fn done_installing_and_cancel_work_while_installing_but_not_while_comparing() {
    let mut d = opened();
    assert!(d.update(Msg::Finish).is_empty(), "nothing to finish");
    d.update(Msg::Polled(G, status(State::Exited)));
    assert_eq!(d.update(Msg::Finish), [Effect::Finish { generation: G }, Effect::Poll { generation: G }]);
    d.update(Msg::Polled(G, status(State::Analyzing)));
    assert!(d.update(Msg::Finish).is_empty());
    assert!(d.update(Msg::Cancel).is_empty());
    let mut e = opened();
    e.update(Msg::Polled(G, status(State::Installing)));
    assert_eq!(e.update(Msg::Cancel), [Effect::Cancel { generation: G }]);
    e.update(Msg::Acted(G, Status::default()));
    assert!(!e.running());
}

// ------------------------------------------------------------------ the records

#[test]
fn deleting_a_record_asks_for_the_fresh_list_back() {
    let mut d = opened();
    assert_eq!(
        d.update(Msg::Delete("aaaaaaaaaaaaaaaa".into())),
        [Effect::Delete { generation: G, id: "aaaaaaaaaaaaaaaa".into() }]
    );
    d.update(Msg::Traces(G, vec![summary("bbbbbbbbbbbbbbbb", Some("Acme"), None)]));
    assert_eq!(d.traces.len(), 1);
}

#[test]
fn exporting_names_the_file_after_the_program_or_the_date_and_runs_one_at_a_time() {
    let mut d = opened();
    d.update(Msg::Traces(G, vec![summary("aaaaaaaaaaaaaaaa", Some("Acme Studio"), None)]));
    assert_eq!(
        d.update(Msg::Export(Some("aaaaaaaaaaaaaaaa".into()))),
        [Effect::Export {
            generation: G,
            id: Some("aaaaaaaaaaaaaaaa".into()),
            file_name: "prune-install-trace-Acme Studio.prunetraces".into()
        }]
    );
    assert!(d.transferring);
    assert!(d.update(Msg::Export(None)).is_empty(), "one transfer at a time");
    assert!(d.update(Msg::Import).is_empty());
    d.update(Msg::Exported(G, Err("disk full".into())));
    assert!(!d.transferring);
    assert_eq!(d.file_error.as_deref(), Some("export:disk full"));
    assert_eq!(
        d.update(Msg::Export(None)),
        [Effect::Export { generation: G, id: None, file_name: "prune-install-traces-2026-12-20.prunetraces".into() }]
    );
    assert!(d.file_error.is_none(), "the next try clears it");
}

#[test]
fn an_import_says_what_it_did_with_the_right_tone() {
    let toast = |s: Imported| {
        let mut d = opened();
        d.update(Msg::Import);
        let fx = d.update(Msg::Imported(G, Ok(Some(s))));
        assert!(!d.transferring);
        assert!(fx.contains(&Effect::LoadTraces { generation: G }));
        fx.into_iter().find_map(|e| if let Effect::Toast { tone, text } = e { Some((tone, text)) } else { None })
    };
    let imp = |i, s, r| Imported { imported: i, skipped: s, rejected: r, not_installed: None };
    assert_eq!(toast(imp(2, 0, 0)), Some((ToastTone::Success, ImportToast { imported: 2, skipped: 0, rejected: 0 })));
    assert_eq!(toast(imp(0, 3, 0)), Some((ToastTone::Info, ImportToast { imported: 0, skipped: 3, rejected: 0 })));
    assert_eq!(toast(imp(1, 0, 2)), Some((ToastTone::Warning, ImportToast { imported: 1, skipped: 0, rejected: 2 })));
}

#[test]
fn a_cancelled_file_dialog_says_nothing_and_a_bad_file_says_which_kind_of_bad() {
    let mut d = opened();
    d.update(Msg::Import);
    let fx = d.update(Msg::Imported(G, Ok(None)));
    assert!(!fx.iter().any(|e| matches!(e, Effect::Toast { .. })));
    assert!(d.file_error.is_none());
    d.update(Msg::Import);
    d.update(Msg::Imported(G, Err(FileError { code: "notJson", message: "x".into() })));
    assert_eq!(d.file_error.as_deref(), Some("notJson:x"));
}

// ------------------------------------------------------------------- the helpers

#[test]
fn a_record_is_installed_here_by_its_key_first_and_by_name_only_without_one() {
    let key = r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\Acme";
    let t = summary("a", Some("Acme"), Some(key));
    let here = |name: &str, key: Option<&str>| Installed { name: name.into(), registry_key: key.map(str::to_owned) };
    // The same key, in another spelling, whatever the name.
    assert_eq!(
        installed_here(
            &t,
            &[here("Renamed", Some(r"HKEY_LOCAL_MACHINE\software\microsoft\windows\currentversion\uninstall\ACME\"))]
        ),
        Some(true)
    );
    // A program that has a key is never matched by name.
    assert_eq!(installed_here(&t, &[here("Acme", Some(r"HKLM:\SOFTWARE\U\Other"))]), Some(false));
    // One without a key is.
    assert_eq!(installed_here(&t, &[here(" ACME ", None)]), Some(true));
    // Cannot be said: a portable record, or no list yet.
    assert_eq!(installed_here(&summary("b", None, None), &[here("Acme", None)]), None);
    assert_eq!(installed_here(&t, &[]), None);
}

#[test]
fn an_export_is_named_so_that_a_program_name_can_never_make_a_path() {
    let day = "2026-12-20";
    assert_eq!(trace_file_name(None, day), "prune-install-traces-2026-12-20.prunetraces");
    assert_eq!(trace_file_name(Some("Acme Studio 2.0"), day), "prune-install-trace-Acme Studio 2.0.prunetraces");
    assert_eq!(trace_file_name(Some(r"..\..\Evil/Name:*?"), day), "prune-install-trace-Evil Name.prunetraces");
    assert_eq!(trace_file_name(Some("Ελληνικά"), day), "prune-install-trace-Ελληνικά.prunetraces");
    assert_eq!(trace_file_name(Some("///"), day), "prune-install-trace-2026-12-20.prunetraces");
    assert_eq!(trace_file_name(Some(""), day), "prune-install-trace-2026-12-20.prunetraces");
    let long = "x".repeat(200);
    assert_eq!(trace_file_name(Some(&long), day).len(), "prune-install-trace-.prunetraces".len() + 80);
}
