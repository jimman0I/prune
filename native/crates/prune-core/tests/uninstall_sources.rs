//! Removing what is not a registry uninstaller: Store apps, Chocolatey
//! packages, Windows features and updates (`windowsComponents.test.js`'s
//! removal cases, `removeStoreApp.test.js`, `chocolateyApps.test.js`'s
//! uninstall cases). The package manager and the elevated runner are handed
//! in: no test removes a real package, feature or update.
use std::cell::RefCell;

use prune_core::programs::windows_items::{feature_rows, update_rows};
use prune_core::uninstall::elevate::{ElevatedRequest, Elevation, handle};
use prune_core::uninstall::restore_point::{Guard, judge};
use prune_core::uninstall::sources::{
    SourceOutcome, StoreTarget, choco_args, disable_feature_with, dism_args, is_valid_package_full_name,
    remove_store_app_with, store_removal_refusal, uninstall_chocolatey_with, uninstall_update_with, wusa_args,
    wusa_outcome,
};
use serde_json::{Value, json};

fn never(_: &ElevatedRequest) -> Result<Value, Elevation> {
    panic!("elevated")
}
fn answers(data: Value) -> impl Fn(&ElevatedRequest) -> Result<Value, Elevation> {
    move |_| Ok(data.clone())
}

// --------------------------------------------------------------- wusa

#[test]
fn reads_wusa_exit_codes() {
    assert_eq!(wusa_outcome(0), SourceOutcome { ok: true, ..SourceOutcome::default() });
    assert_eq!(wusa_outcome(3010), SourceOutcome { ok: true, restart_needed: true, ..SourceOutcome::default() });
    assert!(wusa_outcome(1641).restart_needed);
    assert_eq!(wusa_outcome(1223), SourceOutcome { cancelled: true, ..SourceOutcome::default() });
    assert!(wusa_outcome(0x800704C7u32 as i32 as i64).cancelled);
    assert!(wusa_outcome(2359303).error.unwrap().contains("permanent"));
    assert!(wusa_outcome(0x80240017u32 as i32 as i64).error.unwrap().contains("permanent"));
    assert!(wusa_outcome(5).error.unwrap().contains("code 5"));
}

// ----------------------------------------------------------- features

fn enabled() -> Vec<String> {
    vec!["Microsoft-Windows-Subsystem-Linux".into(), "NetFx4-AdvSrvs".into()]
}

#[test]
fn turns_off_an_enabled_feature_elevated_and_passes_the_restart_flag_on() {
    let asked = RefCell::new(None);
    let run = |r: &ElevatedRequest| {
        *asked.borrow_mut() = Some(r.clone());
        Ok(
            json!({ "changed": true, "restartNeeded": true, "restorePoint": { "created": true, "recent": false, "reason": "" } }),
        )
    };
    let out = disable_feature_with("Microsoft-Windows-Subsystem-Linux", false, &enabled(), &run);
    assert!(out.ok && out.restart_needed);
    assert!(out.restore_point.unwrap().created);
    assert_eq!(
        asked.into_inner(),
        Some(ElevatedRequest::DisableFeature {
            name: "Microsoft-Windows-Subsystem-Linux".into(),
            allow_without_restore_point: false
        })
    );
}

#[test]
fn refuses_protected_unknown_already_off_and_malformed_names_without_elevating() {
    assert!(disable_feature_with("NetFx4-AdvSrvs", false, &enabled(), &never).error.unwrap().contains("depends"));
    assert!(
        disable_feature_with("Containers-DisposableClientVM", false, &enabled(), &never)
            .error
            .unwrap()
            .contains("already off")
    );
    assert!(!disable_feature_with(r"x'; Remove-Item C:\", false, &enabled(), &never).ok);
    assert!(
        disable_feature_with(
            "microsoft-windows-subsystem-linux",
            false,
            &enabled(),
            &answers(json!({ "changed": true }))
        )
        .ok,
        "case-insensitive"
    );
}

#[test]
fn asks_for_consent_when_no_restore_point_protects_the_change_and_changed_nothing() {
    let run = answers(
        json!({ "changed": false, "restorePoint": { "created": false, "recent": false, "reason": "System Protection is off" } }),
    );
    let out = disable_feature_with("Microsoft-Windows-Subsystem-Linux", false, &enabled(), &run);
    assert!(!out.ok && out.needs_consent);
    assert_eq!(out.reason.as_deref(), Some("System Protection is off"));
    let bare = disable_feature_with(
        "Microsoft-Windows-Subsystem-Linux",
        false,
        &enabled(),
        &answers(json!({ "changed": false })),
    );
    assert_eq!(bare.reason.as_deref(), Some("No restore point could be made."));
}

#[test]
fn only_goes_ahead_without_a_restore_point_when_told_to() {
    let asked = RefCell::new(None);
    let run = |r: &ElevatedRequest| {
        *asked.borrow_mut() = Some(r.clone());
        Ok(json!({ "changed": true }))
    };
    disable_feature_with("Microsoft-Windows-Subsystem-Linux", true, &enabled(), &run);
    assert!(matches!(
        asked.into_inner(),
        Some(ElevatedRequest::DisableFeature { allow_without_restore_point: true, .. })
    ));
}

#[test]
fn passes_a_cancelled_uac_prompt_through_and_a_failure_as_an_error() {
    let out =
        disable_feature_with("Microsoft-Windows-Subsystem-Linux", false, &enabled(), &|_| Err(Elevation::Cancelled));
    assert_eq!(out, SourceOutcome { cancelled: true, ..SourceOutcome::default() });
    let run =
        answers(json!({ "changed": false, "error": "The feature is in use.", "restorePoint": { "created": true } }));
    let out = disable_feature_with("Microsoft-Windows-Subsystem-Linux", false, &enabled(), &run);
    assert_eq!(out.error.as_deref(), Some("The feature is in use."));
}

#[test]
fn turns_a_feature_off_with_dism_quietly_and_without_restarting() {
    assert_eq!(
        dism_args("Microsoft-Windows-Subsystem-Linux"),
        ["/Online", "/Disable-Feature", "/FeatureName:Microsoft-Windows-Subsystem-Linux", "/NoRestart", "/Quiet"]
    );
}

// ------------------------------------------------------------ updates

#[test]
fn removes_an_installed_update_with_wusa_and_reads_its_exit_code() {
    let asked = RefCell::new(None);
    let run = |r: &ElevatedRequest| {
        *asked.borrow_mut() = Some(r.clone());
        Ok(json!({ "changed": true, "exitCode": 3010, "restorePoint": { "created": true } }))
    };
    let out = uninstall_update_with("KB5127694", false, &["KB5127694".into()], &run);
    assert!(out.ok && out.restart_needed);
    assert_eq!(
        asked.into_inner(),
        Some(ElevatedRequest::UninstallUpdate { kb: "5127694".into(), allow_without_restore_point: false })
    );
    assert_eq!(wusa_args("5127694"), ["/uninstall", "/kb:5127694", "/norestart"]);
}

#[test]
fn refuses_an_update_that_is_not_installed_or_not_an_update_number() {
    let installed = vec!["KB5127694".to_owned()];
    assert!(
        uninstall_update_with("KB1234567", false, &installed, &never).error.unwrap().contains("no longer installed")
    );
    assert!(!uninstall_update_with("KB12; calc", false, &installed, &never).ok);
    assert!(!uninstall_update_with("5127694", false, &installed, &never).ok);
}

// ---------------------------------------------------------- Chocolatey

#[test]
fn only_uninstalls_a_package_that_is_really_installed_elevated_and_reads_the_exit_code() {
    let installed = vec!["windows-adk-oscdimg".to_owned()];
    let calls = RefCell::new(0);
    let run = |r: &ElevatedRequest| {
        *calls.borrow_mut() += 1;
        assert_eq!(*r, ElevatedRequest::ChocolateyUninstall { id: "windows-adk-oscdimg".into() });
        Ok(json!({ "exitCode": 0 }))
    };
    assert_eq!(
        uninstall_chocolatey_with("windows-adk-oscdimg", &installed, &run),
        SourceOutcome { ok: true, ..SourceOutcome::default() }
    );
    assert!(!uninstall_chocolatey_with("not-installed", &installed, &run).ok);
    assert!(!uninstall_chocolatey_with("x; rm -rf", &installed, &run).ok);
    assert_eq!(*calls.borrow(), 1);
    assert!(
        uninstall_chocolatey_with("WINDOWS-ADK-OSCDIMG", &installed, &answers(json!({ "exitCode": 3010 })))
            .restart_needed
    );
}

#[test]
fn reports_a_non_zero_chocolatey_exit_as_a_failure_with_the_code() {
    let out = uninstall_chocolatey_with(
        "windows-adk-oscdimg",
        &["windows-adk-oscdimg".into()],
        &answers(json!({ "exitCode": 1605 })),
    );
    assert!(!out.ok && out.error.unwrap().contains("1605"));
}

#[test]
fn runs_choco_with_the_id_as_one_argument() {
    assert_eq!(choco_args("windows-adk-oscdimg"), ["uninstall", "windows-adk-oscdimg", "-y", "--no-progress"]);
}

// ------------------------------------------------------------- the Store

#[test]
fn accepts_only_a_package_full_name_windows_could_have_produced() {
    assert!(is_valid_package_full_name("Microsoft.WindowsCalculator_11.2210.0.0_x64__8wekyb3d8bbwe"));
    assert!(is_valid_package_full_name("Some.App-Name_1.0.0.0_neutral__abc123def456g"));
    for bad in [
        r"App_1.0_x64__abc'; Remove-Item C:\ -Recurse; '",
        "App_1.0_x64__abc & calc.exe",
        "App_1.0_x64__abc | Out-File x",
        "App_1.0_x64__abc; whoami",
        "App$(whoami)_1.0",
        "App`whoami`_1.0",
        "App with spaces_1.0",
        "App_1.0\nRemove-Item",
        "",
    ] {
        assert!(!is_valid_package_full_name(bad), "{bad}");
    }
    assert!(!is_valid_package_full_name(&"a".repeat(513)));
}

#[test]
fn refuses_a_package_windows_marks_non_removable_and_allows_an_ordinary_one() {
    let secui =
        StoreTarget { full_name: "Microsoft.SecHealthUI_1000.0.0.0_x64__8wekyb3d8bbwe".into(), non_removable: true };
    assert_eq!(
        store_removal_refusal(&secui),
        Some("Windows marks this app as part of the system and does not allow it to be removed.")
    );
    let calc = StoreTarget {
        full_name: "Microsoft.WindowsCalculator_11.2210.0.0_x64__8wekyb3d8bbwe".into(),
        non_removable: false,
    };
    assert_eq!(store_removal_refusal(&calc), None);
    assert_eq!(store_removal_refusal(&StoreTarget::default()), Some("There is no package to remove."));
}

#[test]
fn removes_exactly_the_package_windows_just_reported() {
    let name = "Microsoft.WindowsCalculator_11.2210.0.0_x64__8wekyb3d8bbwe";
    let removed = RefCell::new(Vec::new());
    let find = |n: &str| Some(StoreTarget { full_name: n.into(), non_removable: false });
    let remove = |n: &str| {
        removed.borrow_mut().push(n.to_owned());
        Ok(())
    };
    assert!(remove_store_app_with(name, &find, &remove).ok);
    assert_eq!(*removed.borrow(), vec![name]);
}

#[test]
fn does_not_reach_the_package_manager_for_a_non_removable_a_malformed_or_a_gone_package() {
    let never_remove = |_: &str| -> Result<(), String> { panic!("removed") };
    let locked = |n: &str| Some(StoreTarget { full_name: n.into(), non_removable: true });
    assert!(
        remove_store_app_with("Microsoft.SecHealthUI_1_x64__8wekyb3d8bbwe", &locked, &never_remove)
            .error
            .unwrap()
            .contains("part of the system")
    );
    let found = |n: &str| Some(StoreTarget { full_name: n.into(), non_removable: false });
    assert!(!remove_store_app_with("App with spaces_1.0", &found, &never_remove).ok);
    let gone = |_: &str| None;
    assert_eq!(
        remove_store_app_with("Gone.App_1.0_x64__abc", &gone, &never_remove).error.as_deref(),
        Some("That app is no longer installed.")
    );
}

#[test]
fn reports_the_reason_when_windows_refuses() {
    let find = |n: &str| Some(StoreTarget { full_name: n.into(), non_removable: false });
    let refuse = |_: &str| Err("Deployment failed with HRESULT: 0x80073CFA".to_owned());
    let out = remove_store_app_with("Some.App_1.0_x64__abc", &find, &refuse);
    assert_eq!(out.error.as_deref(), Some("Deployment failed with HRESULT: 0x80073CFA"));
}

// ------------------------------------------------- the restore-point guard

#[test]
fn judges_a_restore_point_by_the_newest_one_not_by_the_call() {
    use std::time::Duration;
    let made = judge(None, Ok(Some(Duration::from_secs(60))));
    assert_eq!(made, Guard { created: true, recent: false, reason: String::new() });
    // Windows' one-a-day limit: the call failed, yesterday's point still covers it.
    let limited = judge(Some("limit".into()), Ok(Some(Duration::from_secs(3 * 3600))));
    assert_eq!(limited, Guard { created: false, recent: true, reason: "limit".into() });
    let none = judge(None, Ok(None));
    assert_eq!(none.reason, "System Protection may be turned off for the Windows drive.");
    let unreadable = judge(None, Err("access denied".into()));
    assert_eq!(unreadable.reason, "access denied");
    assert!(!judge(None, Ok(Some(Duration::from_secs(30 * 3600)))).recent);
}

#[test]
fn the_elevated_side_checks_the_name_again_before_running_anything() {
    let bad = ElevatedRequest::DisableFeature { name: "x & calc".into(), allow_without_restore_point: true };
    assert!(handle(&bad).is_err());
    let protected = ElevatedRequest::DisableFeature {
        name: "Windows-Defender-Default-Definitions".into(),
        allow_without_restore_point: true,
    };
    assert!(handle(&protected).is_err());
    assert!(
        handle(&ElevatedRequest::UninstallUpdate { kb: "12; calc".into(), allow_without_restore_point: true }).is_err()
    );
    assert!(handle(&ElevatedRequest::ChocolateyUninstall { id: "x; rm".into() }).is_err());
}

// ---------------------------------------------------------- the rows

#[test]
fn feature_and_update_rows_carry_what_their_removal_needs() {
    let f = feature_rows(&[("Microsoft-Windows-Subsystem-Linux".into(), "Windows Subsystem for Linux".into())]);
    assert_eq!(f[0].feature_name.as_deref(), Some("Microsoft-Windows-Subsystem-Linux"));
    let u = update_rows(&[("kb5127694".into(), "Security Update".into(), None)]);
    assert_eq!(u[0].kb.as_deref(), Some("5127694"));
}

#[test]
fn reads_a_restore_points_cim_date_with_its_offset() {
    use prune_core::uninstall::restore_point::cim_seconds;
    assert_eq!(cim_seconds("20000101000000.000000+000"), Some(946_684_800));
    assert_eq!(cim_seconds("20000101020000.000000+120"), Some(946_684_800), "UTC+2 is two hours ahead");
    assert_eq!(cim_seconds("20261210031500.000000-000"), Some(1_796_872_500));
    assert_eq!(cim_seconds("not a date"), None);
}
