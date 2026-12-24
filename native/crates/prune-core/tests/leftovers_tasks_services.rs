//! Scheduled tasks and services (`leftoverScan.js` `scanScheduledTasks` and
//! `scanServices`), on records built here, plus one read of the real
//! Task Scheduler and service list.
use prune_core::leftovers::services::{ServiceRecord, list_services, scan_services};
use prune_core::leftovers::tasks::{TaskRecord, list_tasks, scan_scheduled_tasks};

fn task(name: &str, path: &str, actions: &str) -> TaskRecord {
    TaskRecord { name: name.into(), path: path.into(), actions: actions.into(), ..TaskRecord::default() }
}
fn service(name: &str, display: &str, path: &str) -> ServiceRecord {
    ServiceRecord { name: name.into(), display_name: display.into(), path_name: path.into(), automatic: true }
}
fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| (*x).to_owned()).collect()
}

#[test]
fn a_task_is_found_by_its_name_or_its_folder() {
    let all = vec![
        task("AcmeUpdater", r"\", r"C:\Other\up.exe"),
        task("Nightly", r"\Acme\", r"C:\Other\n.exe"),
        task("Unrelated", r"\", r"C:\Unrelated\u.exe"),
    ];
    let g = scan_scheduled_tasks("Acme", &[], &all);
    assert!(g.ok);
    assert_eq!(g.items.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), vec!["AcmeUpdater", "Nightly"]);
    assert!(g.items.iter().all(|t| !t.anchored));
}

#[test]
fn a_task_whose_action_runs_from_the_programs_folder_is_anchored() {
    let all = vec![
        task("Mystery", r"\", r#""C:\Apps\Acme\agent.exe" --quiet"#),
        task("Sibling", r"\", r"C:\Apps\AcmeOther\agent.exe"),
    ];
    let g = scan_scheduled_tasks("", &s(&[r"C:\Apps\Acme"]), &all);
    assert_eq!(g.items.len(), 1);
    assert_eq!(g.items[0].name, "Mystery");
    assert!(g.items[0].anchored);
    assert_eq!(g.items[0].actions, r#""C:\Apps\Acme\agent.exe" --quiet"#);
}

#[test]
fn anchored_wins_over_named() {
    let all = vec![task("AcmeTray", r"\", r"C:\Apps\Acme\tray.exe")];
    let g = scan_scheduled_tasks("Acme", &s(&[r"C:\Apps\Acme"]), &all);
    assert!(g.items[0].anchored);
}

#[test]
fn windows_own_tasks_are_found_here_and_dropped_by_the_scan() {
    let all = vec![task("Acme Telemetry", r"\Microsoft\Windows\Acme\", r"C:\Windows\x.exe")];
    assert_eq!(scan_scheduled_tasks("Acme", &[], &all).items.len(), 1);
}

#[test]
fn no_name_and_no_folders_finds_no_tasks() {
    let all = vec![task("Anything", r"\", r"C:\x.exe")];
    let g = scan_scheduled_tasks("  ", &[], &all);
    assert!(g.ok && g.items.is_empty());
}

#[test]
fn a_service_under_the_windows_folder_is_never_returned() {
    let all = vec![
        service("AcmeSvc", "Acme Service", r"C:\Windows\system32\svchost.exe -k acme"),
        service("AcmeSvc2", "Acme Service 2", r#""C:\Windows\acme.exe""#),
        service("AcmeOwn", "Acme Own", r#""C:\Program Files\Acme\svc.exe""#),
    ];
    let g = scan_services("Acme", "", &[], &[], &all, r"C:\Windows");
    assert_eq!(g.items.iter().map(|x| x.name.as_str()).collect::<Vec<_>>(), vec!["AcmeOwn"]);
}

#[test]
fn a_quoted_path_name_is_unquoted_before_the_anchor_test() {
    let all = vec![service("Mystery", "Mystery", r#""C:\Apps\Acme\svc.exe""#)];
    let g = scan_services("", "", &[], &s(&[r"C:\Apps\Acme"]), &all, r"C:\Windows");
    assert_eq!(g.items.len(), 1);
    assert!(g.items[0].anchored);
}

#[test]
fn a_service_matches_by_name_display_name_path_publisher_or_token() {
    let all = vec![
        service("acmesvc", "Something", r"C:\X\a.exe"),
        service("x1", "Acme Helper", r"C:\X\b.exe"),
        service("x2", "y", r"C:\Acme\c.exe"),
        service("x3", "Vendorly Agent", r"C:\X\d.exe"),
        service("x4", "Photon Sync", r"C:\X\e.exe"),
        service("x5", "Unrelated", r"C:\X\f.exe"),
    ];
    let g = scan_services("Acme", "Vendorly", &s(&["photon"]), &[], &all, r"C:\Windows");
    let mut names: Vec<&str> = g.items.iter().map(|x| x.name.as_str()).collect();
    names.sort();
    assert_eq!(names, vec!["acmesvc", "x1", "x2", "x3", "x4"]);
}

#[test]
fn list_tasks_reads_real_scheduler() {
    let tasks = list_tasks().expect("the Task Scheduler answers");
    assert!(!tasks.is_empty());
    assert!(tasks.iter().all(|t| t.path.starts_with('\\') && t.path.ends_with('\\')));
}

#[test]
fn list_services_reads_the_real_service_list() {
    let all = list_services().expect("the Service Control Manager answers");
    assert!(all.iter().any(|s| s.name.eq_ignore_ascii_case("EventLog")));
    // Drivers are not services: Win32_Service never lists them.
    assert!(!all.iter().any(|s| s.name.eq_ignore_ascii_case("Disk")));
    // Display names are resolved, never an @dll,-id reference.
    assert!(all.iter().all(|s| !s.display_name.starts_with('@')));
}
