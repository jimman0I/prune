//! Other accounts' programs (`otherAccounts.test.js`): which entries are
//! programs, how a scan treats an account it cannot read, and the real read of
//! a registry file through `RegLoadAppKey`.
#![cfg(windows)]

use std::cell::{Cell, RefCell};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use prune_core::programs::accounts::Profile;
use prune_core::programs::model::Source;
use prune_core::programs::other_accounts::{Refused, account_rows, is_account_sid, read_app_hive, scan_with};
use serde_json::{Value, json};

const SID_A: &str = "S-1-5-21-1111-2222-3333-1001";
const SID_B: &str = "S-1-5-21-1111-2222-3333-1002";

fn profile(sid: &str, name: &str) -> Profile {
    Profile { sid: sid.into(), name: name.into(), path: format!(r"C:\Users\{name}"), loaded: false }
}

#[test]
fn only_real_account_sids_are_asked_about() {
    assert!(is_account_sid(SID_A));
    for bad in ["S-1-5-18", "S-1-5-21-1-2-3", "S-1-5-21-1-2-3-x", "S-1-5-21-1-2-3-4-5", "", "S-1-5-21-1-2--3", r"..\x"]
    {
        assert!(!is_account_sid(bad), "{bad}");
    }
}

#[test]
fn an_entry_becomes_a_row_the_way_the_main_list_makes_one() {
    let entries = vec![
        json!({ "keyName": "Zed", "DisplayName": "Zed Editor", "Publisher": "Zed", "DisplayVersion": "1.2",
                "InstallLocation": r"C:\Users\pat\AppData\Local\Zed", "EstimatedSize": "2048", "InstallDate": "20260115" }),
        json!({ "keyName": "alpha", "DisplayName": "Alpha" }),
        json!({ "keyName": "hidden", "DisplayName": "Hidden", "SystemComponent": "1" }),
        json!({ "keyName": "kb", "DisplayName": "Patch", "ParentKeyName": "Other" }),
        json!({ "keyName": "upd", "DisplayName": "Update", "ReleaseType": "Security Update" }),
        json!({ "keyName": "fix", "DisplayName": "Fix", "ReleaseType": "Hotfix" }),
        json!({ "keyName": "none" }),
    ];
    let rows = account_rows(&entries, &profile(SID_A, "pat"));
    let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
    assert_eq!(names, ["Alpha", "Zed Editor"], "sorted, and only programs");
    let zed = &rows[1];
    assert_eq!(zed.id, format!("user:{SID_A}:Zed"));
    assert_eq!((zed.publisher.as_str(), zed.version.as_str()), ("Zed", "1.2"));
    assert_eq!(zed.size_bytes, Some(2048 * 1024), "EstimatedSize is kilobytes");
    assert_eq!(zed.install_location.as_deref(), Some(r"C:\Users\pat\AppData\Local\Zed"));
    assert_eq!(zed.install_date.as_deref(), Some("2026-01-15"));
    assert_eq!(zed.owner.as_deref(), Some("pat"));
    assert_eq!(zed.source, Source::OtherUser);
    assert_eq!(rows[0].size_bytes, None);
    assert_eq!(rows[0].install_location, None);
}

fn no_hive(_: &str) -> Result<Vec<Value>, String> {
    Err("not read".into())
}

#[test]
fn no_other_accounts_means_no_prompt() {
    let asked = Cell::new(false);
    let scan = scan_with(
        &[],
        &|_, _| {
            asked.set(true);
            Ok(json!({}))
        },
        &no_hive,
    )
    .unwrap();
    assert!(scan.accounts.is_empty() && scan.programs.is_empty());
    assert!(!asked.get(), "nothing to read, so nothing to ask for");
}

#[test]
fn a_declined_prompt_is_cancelled_and_any_other_failure_says_why() {
    let profiles = [profile(SID_A, "pat")];
    assert_eq!(scan_with(&profiles, &|_, _| Err(Refused::Cancelled), &no_hive).unwrap_err(), Refused::Cancelled);
    assert_eq!(
        scan_with(&profiles, &|_, _| Err(Refused::Failed("boom".into())), &no_hive).unwrap_err(),
        Refused::Failed("boom".into())
    );
}

#[test]
fn a_signed_in_account_is_read_where_it_is_and_a_signed_out_one_from_its_copy() {
    let profiles = [profile(SID_A, "pat"), profile(SID_B, "sam")];
    let folder = RefCell::new(String::new());
    let scan = scan_with(
        &profiles,
        &|sids, copy_dir| {
            assert_eq!(sids, [SID_A, SID_B]);
            *folder.borrow_mut() = copy_dir.to_owned();
            Ok(json!({ "accounts": [
                { "sid": SID_A, "programs": [{ "keyName": "A1", "DisplayName": "Pat App" }] },
                { "sid": SID_B, "copy": format!(r"{copy_dir}\account2.dat"), "logs": [] },
                { "sid": "S-1-5-21-9-9-9-9", "programs": [{ "keyName": "X", "DisplayName": "Stranger" }] }
            ] }))
        },
        &|copy| {
            assert!(copy.ends_with("account2.dat"));
            Ok(vec![json!({ "keyName": "S1", "DisplayName": "Sam App" })])
        },
    )
    .unwrap();
    let names: Vec<&str> = scan.programs.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["Pat App", "Sam App"], "an account nobody asked about is ignored");
    assert_eq!(scan.accounts.iter().map(|a| (a.name.as_str(), a.count)).collect::<Vec<_>>(), [("pat", 1), ("sam", 1)]);
    assert!(!PathBuf::from(&*folder.borrow()).exists(), "the copies are deleted afterwards");
}

#[test]
fn an_account_that_cannot_be_read_is_listed_with_why_and_the_others_still_are() {
    let profiles = [profile(SID_A, "pat"), profile(SID_B, "sam")];
    let scan = scan_with(
        &profiles,
        &|_, copy_dir| {
            Ok(json!({ "accounts": [
                { "sid": SID_A, "error": "This account has no registry file." },
                { "sid": SID_B, "copy": format!(r"{copy_dir}\account2.dat") }
            ] }))
        },
        &|_| Err("The registry file could not be opened.".into()),
    )
    .unwrap();
    assert_eq!(scan.accounts[0].error.as_deref(), Some("This account has no registry file."));
    assert_eq!(scan.accounts[1].error.as_deref(), Some("The registry file could not be opened."));
    assert!(scan.programs.is_empty());
}

#[test]
fn a_copy_that_is_not_inside_the_scans_own_folder_is_never_opened() {
    let opened = Cell::new(false);
    let scan = scan_with(
        &[profile(SID_A, "pat")],
        &|_, _| Ok(json!({ "accounts": [{ "sid": SID_A, "copy": r"C:\Windows\System32\config\SAM" }] })),
        &|_| {
            opened.set(true);
            Ok(vec![])
        },
    )
    .unwrap();
    assert!(!opened.get());
    assert!(scan.accounts[0].error.is_some());
}

#[test]
fn two_scans_at_once_never_share_a_folder_so_one_cannot_delete_the_others_copies() {
    let profiles = [profile(SID_A, "pat")];
    // One scan inside another: the closest two can start to each other.
    for _ in 0..50 {
        scan_with(
            &profiles,
            &|_, outer| {
                scan_with(
                    &profiles,
                    &|_, inner| {
                        assert_ne!(inner, outer);
                        Ok(json!({ "accounts": [] }))
                    },
                    &no_hive,
                )
                .unwrap();
                assert!(PathBuf::from(outer).is_dir(), "the other scan's cleanup took this one's folder");
                Ok(json!({ "accounts": [] }))
            },
            &no_hive,
        )
        .unwrap();
    }
}

// ----------------------------------------------------- a real registry file

struct Dir(PathBuf);
impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Makes a registry file with one Add/Remove entry in it, the way Windows
/// would have, and reads it back through the production path.
#[test]
fn reads_programs_out_of_a_real_registry_file() {
    use windows::Win32::System::Registry::{
        HKEY, KEY_ALL_ACCESS, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey, RegCreateKeyExW, RegLoadAppKeyW,
        RegSetValueExW,
    };
    use windows::core::HSTRING;
    static N: AtomicU64 = AtomicU64::new(0);
    let dir = Dir(std::env::temp_dir().join(format!(
        "PruneTest-hive-{}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    )));
    std::fs::create_dir_all(&dir.0).unwrap();
    let file = dir.0.join("NTUSER-copy.dat");
    let path = file.display().to_string();

    // SAFETY: handles are closed; strings outlive the calls.
    unsafe {
        let mut root = HKEY::default();
        RegLoadAppKeyW(&HSTRING::from(path.as_str()), &mut root, KEY_ALL_ACCESS.0, 0, None)
            .ok()
            .expect("a new hive file");
        let mut app = HKEY::default();
        RegCreateKeyExW(
            root,
            &HSTRING::from(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Moon App"),
            None,
            None,
            REG_OPTION_NON_VOLATILE,
            KEY_ALL_ACCESS,
            None,
            &mut app,
            None,
        )
        .ok()
        .expect("a key in it");
        for (name, value) in [("DisplayName", "Moon App"), ("Publisher", "Moon Co"), ("EstimatedSize", "512")] {
            let wide: Vec<u8> = value.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
            RegSetValueExW(app, &HSTRING::from(name), None, REG_SZ, Some(&wide)).ok().expect("a value");
        }
        let _ = RegCloseKey(app);
        let _ = RegCloseKey(root);
    }

    let entries = read_app_hive(&path).expect("the production reader opens it");
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["keyName"], "Moon App");
    assert_eq!(entries[0]["DisplayName"], "Moon App");
    assert_eq!(entries[0]["EstimatedSize"], "512");
    let rows = account_rows(&entries, &profile(SID_A, "pat"));
    assert_eq!(
        (rows[0].name.as_str(), rows[0].publisher.as_str(), rows[0].size_bytes),
        ("Moon App", "Moon Co", Some(512 * 1024))
    );
    // And a file that is no registry file is an error, not a crash.
    let junk = dir.0.join("junk.dat");
    std::fs::write(&junk, b"not a hive").unwrap();
    assert!(read_app_hive(&junk.display().to_string()).is_err());
}
