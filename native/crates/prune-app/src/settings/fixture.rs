//! Settings in every state worth looking at, for the rendered screens and the
//! tests, reached through the app's own messages. Everything in it is made up; the
//! work the messages would start is dropped.
use std::sync::Arc;

use prune_core::clean::actions::cookie_domains::{CookieDomains, DomainCount};
use prune_core::clean::cleaner_import::{Report, Skip, Tally};
use prune_core::clean::guards::Held;
use prune_core::clean::report::Run;
use prune_core::clean::scheduled_task::{TaskStatus, Unsupported};
use prune_core::clean::user_rules::ImportedEntry;
use prune_core::integration::{explorer_menu, run_as_admin, start_with_windows};
use prune_core::self_test::{Outcome, Step};
use prune_core::updates::Found;
use serde_json::json;

use super::state::{How, Import, Msg, Ran, Slot, Tab};
use crate::app::{App, Message, unix_ms};

const HOUR: u64 = 3_600_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shot {
    Appearance,
    General,
    /// Everything that can be said about a setting is.
    GeneralSaid,
    /// A copy that was never installed.
    GeneralPortable,
    Uninstall,
    UninstallPermanent,
    Cleanup,
    CleanupFull,
    /// What was written will not do.
    CleanupRefused,
    About,
}

pub const SHOTS: [Shot; 10] = [
    Shot::Appearance,
    Shot::General,
    Shot::GeneralSaid,
    Shot::GeneralPortable,
    Shot::Uninstall,
    Shot::UninstallPermanent,
    Shot::Cleanup,
    Shot::CleanupFull,
    Shot::CleanupRefused,
    Shot::About,
];

impl Shot {
    pub fn name(self) -> &'static str {
        match self {
            Shot::Appearance => "appearance",
            Shot::General => "general",
            Shot::GeneralSaid => "general-said",
            Shot::GeneralPortable => "general-portable",
            Shot::Uninstall => "uninstall",
            Shot::UninstallPermanent => "uninstall-permanent",
            Shot::Cleanup => "cleanup",
            Shot::CleanupFull => "cleanup-full",
            Shot::CleanupRefused => "cleanup-refused",
            Shot::About => "about",
        }
    }

    /// A window this high shows the whole tab.
    pub fn tall(self) -> f32 {
        match self {
            Shot::Appearance => 900.0,
            Shot::General | Shot::GeneralPortable => 1_900.0,
            Shot::GeneralSaid => 2_300.0,
            Shot::Uninstall | Shot::UninstallPermanent => 1_500.0,
            Shot::Cleanup | Shot::CleanupRefused => 3_100.0,
            Shot::CleanupFull => 4_300.0,
            Shot::About => 500.0,
        }
    }
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Settings(msg));
}

fn windows(app: &mut App, said: bool) {
    send(
        app,
        Msg::SignIn(
            How::Read,
            Ok(start_with_windows::Status {
                supported: true,
                enabled: said,
                minimized: said,
                run_as_admin: said,
                disabled_by_windows: said,
                ..Default::default()
            }),
        ),
    );
    let menu = explorer_menu::Status { enabled: true, incomplete: said, foreign: said, ..Default::default() };
    send(app, Msg::Menu(How::Read, Ok(menu)));
    send(
        app,
        Msg::Admin(
            How::Read,
            Ok(run_as_admin::Status { supported: true, enabled: said, elevated_now: false, starts_with_windows: said }),
        ),
    );
}

pub fn cookies() -> CookieDomains {
    let named = [("github.com", 14), ("google.com", 132), ("news.example.com", 1), ("youtube.com", 48)];
    let mut domains: Vec<_> = named.map(|(d, count)| DomainCount { domain: d.into(), count }).into();
    domains.extend((1..=30).map(|i| DomainCount { domain: format!("shop{i:02}.example.net"), count: i * 3 }));
    CookieDomains { domains, errors: vec![Held { path: r"C:\Users\you\Cookies".into(), reason: "locked".into() }] }
}

pub fn outcome() -> Outcome {
    let step = |name: &'static str, detail: &str, passed: bool| Step { name, detail: detail.into(), passed };
    Outcome {
        passed: false,
        steps: vec![
            step("Find the test folder", "3 files, 12 KB", true),
            step("Move it to Quarantine", "moved, and gone from where it was", true),
            step("Put it back", "1 of 3 files is not as it was", false),
        ],
        error: None,
    }
}

fn imported() -> (Import, Vec<ImportedEntry>) {
    let tally = |total, imported, skipped| Tally { total, imported, skipped };
    let skip = |kind: &str, detail: &str, count| Skip { kind: kind.into(), detail: detail.into(), count };
    let report = Report {
        options: tally(5, 4, 1),
        actions: tally(12, 9, 3),
        skipped: vec![skip("command", "winreg", 2), skip("os", "linux", 1)],
    };
    let entry = |id: &str, label: &str, rule_count| ImportedEntry {
        id: id.into(),
        label: label.into(),
        source: format!("{id}.xml"),
        imported_at: 1_765_000_000_000,
        rule_count,
        report: None,
    };
    let entries = vec![entry("sketchpad", "Sketchpad Pro", 4), entry("tapes", "Tape Archive", 1)];
    (Import { label: "Sketchpad Pro".into(), kept: true, report }, entries)
}

fn full(app: &mut App) {
    send(app, Msg::Schedule("enabled", json!(true)));
    send(app, Msg::Schedule("task", json!("clean")));
    let now = unix_ms();
    let run = Run {
        id: now - 26 * HOUR,
        at: now - 26 * HOUR,
        started_at: now - 26 * HOUR,
        mode: "quarantine".into(),
        ok: true,
        rules_run: 40,
        rules_cleaned: 31,
        rules_failed: 0,
        freed_bytes: 0,
        moved_bytes: 1_288_490_188,
        skipped_count: 0,
        errors: Vec::new(),
    };
    let result = json!({ "at": now - 50 * HOUR, "ok": true, "summary": "Moved 1.2 GB to Quarantine" });
    send(app, Msg::Ran(Box::new(Ran { result: Some(result), by_windows: false, closed: Some(run) })));
    let at = i64::try_from(now).unwrap_or(0);
    let task = TaskStatus {
        unsupported: None,
        exists: true,
        in_sync: Some(false),
        next_run: Some(at + 90 * HOUR as i64),
        last_run: Some(at - 26 * HOUR as i64),
        last_task_result: Some(2_147_942_402),
    };
    send(app, Msg::Task(How::Read, Ok(task)));
    send(app, Msg::Set("deepCleanRemoval", json!("delete")));
    send(app, Msg::Set("overwriteBeforeDelete", json!(true)));
    send(app, Msg::Set("quarantineRetentionDays", json!(30)));
    send(app, Msg::Set("quarantineMaxSizeGb", json!(2.5)));
    let long = r"D:\Projects\Kitchen Planner Professional Edition\autosave and drawings from the three builders\cache\a_name_without_a_place_to_break_it_that_goes_on_for_longer_than_the_row_is_wide\*.tmp";
    send(app, Msg::Set("customLocations", json!([r"D:\Games\Cache", long])));
    send(app, Msg::Set("excludeFolders", json!([r"D:\Games", r"E:\Photos and drawings"])));
    send(app, Msg::Set("excludeExtensions", json!([".iso"])));
    send(app, Msg::Set("excludeRegistryKeys", json!([r"HKCU\Software\Example Vendor"])));
    send(app, Msg::Set("acknowledgedCleanWarnings", json!(["a", "b"])));
    send(app, Msg::Set("cookieKeepList", json!(["github.com", "old-forum.example.org"])));
    let (import, entries) = imported();
    send(app, Msg::Imported(Some(Ok(import))));
    send(app, Msg::Cleaners(entries));
    let own = json!([
        { "pattern": "*.tmp", "enabled": true },
        { "pattern": "*.log", "enabled": false },
        { "pattern": "*.crash", "enabled": true },
    ]);
    send(app, Msg::Set("junkPatterns", own));
    send(app, Msg::AskReset);
    send(app, Msg::Cookies(Ok(Arc::new(cookies()))));
    send(app, Msg::Tested(outcome()));
}

/// Puts the app's Settings screen in the state `shot`.
pub fn show(app: &mut App, shot: Shot) {
    match shot {
        Shot::Appearance => send(app, Msg::Show(Tab::Appearance)),
        Shot::General => {
            windows(app, false);
            send(app, Msg::Scans(6, 48_234_496));
        }
        Shot::GeneralSaid => {
            windows(app, true);
            send(app, Msg::SetMenu(false));
            send(app, Msg::Menu(How::Changed, Err("Access is denied.".into())));
            send(app, Msg::Set("updateCheck", json!(true)));
            send(app, Msg::Checked(Ok(Found { latest: [4, 1, 0], newer: true, notes: Vec::new() })));
            send(app, Msg::Scans(6, 48_234_496));
            send(app, Msg::Remember(false));
            send(app, Msg::Saved(Some("There is not enough space on the disk.".into())));
        }
        Shot::GeneralPortable => {
            send(app, Msg::SignIn(How::Read, Ok(Default::default())));
            let menu =
                explorer_menu::Status { unsupported: Some(explorer_menu::Reason::NotInstalled), ..Default::default() };
            send(app, Msg::Menu(How::Read, Ok(menu)));
            send(app, Msg::Admin(How::Read, Ok(Default::default())));
            send(app, Msg::Set("updateCheck", json!(true)));
            send(app, Msg::Checked(Err("The server name could not be resolved.".into())));
        }
        Shot::Uninstall | Shot::UninstallPermanent => {
            send(app, Msg::Show(Tab::Uninstall));
            if shot == Shot::UninstallPermanent {
                send(app, Msg::Set("leftoverDestination", json!("permanent")));
            }
        }
        Shot::Cleanup => send(app, Msg::Show(Tab::Cleanup)),
        Shot::CleanupFull => {
            send(app, Msg::Show(Tab::Cleanup));
            full(app);
        }
        Shot::CleanupRefused => {
            send(app, Msg::Show(Tab::Cleanup));
            send(app, Msg::Schedule("enabled", json!(true)));
            let task = TaskStatus { unsupported: Some(Unsupported::Unpackaged), ..Default::default() };
            send(app, Msg::Task(How::Read, Ok(task)));
            for (slot, text) in [(Slot::Exclusion, "photos"), (Slot::Location, r"C:\Windows"), (Slot::Pattern, "*.*")] {
                send(app, Msg::Type(slot, text.into()));
                send(app, Msg::Submit(slot));
            }
            send(app, Msg::Imported(Some(Err(("notXml".into(), String::new())))));
            send(app, Msg::Cookies(Err("Nothing could be read.".into())));
            send(app, Msg::RunTest);
        }
        Shot::About => send(app, Msg::Show(Tab::About)),
    }
}
