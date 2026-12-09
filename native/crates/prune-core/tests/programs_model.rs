//! The row model and the path rules, ported from 3.x's programs.test.js,
//! uninstallerPath.test.js, iconSource.test.js, programHealth.test.js and
//! installSize.test.js.

use prune_core::programs::model::*;
use prune_core::programs::paths::*;

fn raw(id: &str, name: &str) -> RawEntry {
    RawEntry {
        id: id.into(),
        display_name: name.into(),
        hive: Some(Hive::LocalMachine),
        subkey_path: format!(r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{id}"),
        ..RawEntry::default()
    }
}

fn program(uninstall: Option<&str>, location: Option<&str>) -> Program {
    Program {
        id: "p".into(),
        name: "P".into(),
        uninstall_string: uninstall.map(Into::into),
        install_location: location.map(Into::into),
        ..Program::default()
    }
}

#[test]
fn registry_dates_are_calendar_dates_or_nothing() {
    assert_eq!(parse_registry_date("20260819").as_deref(), Some("2026-08-19"));
    assert_eq!(parse_registry_date("20240229").as_deref(), Some("2024-02-29"));
    // Squirrel writes the minutes where the month belongs.
    assert_eq!(parse_registry_date("20252515"), None);
    assert_eq!(parse_registry_date("20260231"), None);
    assert_eq!(parse_registry_date("19700101"), None);
    assert_eq!(parse_registry_date("2026-08-19"), None);
    assert_eq!(parse_registry_date(""), None);
}

#[test]
fn normalize_fills_the_rules_3x_applies() {
    let mut r = raw("App", "App");
    r.estimated_size_kb = Some(EstimatedSize::Dword(10));
    r.url_info_about = Some("not a url".into());
    r.help_link = Some("  https://example.com/help ".into());
    let p = normalize_program(&r);
    assert_eq!(p.publisher, "Unknown Publisher");
    assert_eq!(p.version, "");
    assert_eq!(p.size_bytes, Some(10 * 1024));
    assert_eq!(p.website.as_deref(), Some("https://example.com/help"));
    assert_eq!(p.architecture, Some(Arch::Bits64));
    assert_eq!(p.registry_key.as_deref(), Some(r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\App"));
}

#[test]
fn architecture_comes_from_where_the_entry_lives() {
    assert_eq!(architecture_from(Some(Hive::LocalMachine), true), Some(Arch::Bits32));
    assert_eq!(architecture_from(Some(Hive::LocalMachine), false), Some(Arch::Bits64));
    // A per-user entry carries none: blank rather than a confident guess.
    assert_eq!(architecture_from(Some(Hive::CurrentUser), false), None);
}

#[test]
fn a_size_windows_would_read_as_negative_is_not_a_size() {
    let mut r = raw("A", "A");
    r.estimated_size_kb = Some(EstimatedSize::Dword(0xFFFF_FFFF));
    assert_eq!(normalize_program(&r).size_bytes, None);
    r.estimated_size_kb = Some(EstimatedSize::Dword(0x8000_0000));
    assert_eq!(normalize_program(&r).size_bytes, None);
    r.estimated_size_kb = Some(EstimatedSize::Dword(0x7FFF_FFFF));
    assert_eq!(normalize_program(&r).size_bytes, Some(0x7FFF_FFFF * 1024));
    r.estimated_size_kb = Some(EstimatedSize::Dword(0));
    assert_eq!(normalize_program(&r).size_bytes, Some(0));
}

#[test]
fn a_qword_size_is_shown_as_3x_shows_it() {
    // PowerShell reads a REG_QWORD as an Int64, so 3.x showed it, including
    // values a DWORD could not hold or would read as negative.
    let mut r = raw("Q", "Q");
    r.estimated_size_kb = Some(EstimatedSize::Qword(10));
    assert_eq!(normalize_program(&r).size_bytes, Some(10 * 1024));
    r.estimated_size_kb = Some(EstimatedSize::Qword(0x8000_0000));
    assert_eq!(normalize_program(&r).size_bytes, Some(0x8000_0000 * 1024));
    r.estimated_size_kb = Some(EstimatedSize::Qword(0x1_0000_0000));
    assert_eq!(normalize_program(&r).size_bytes, Some(0x1_0000_0000 * 1024));
    // Past Int64 is negative to PowerShell; too big for bytes is no size either.
    r.estimated_size_kb = Some(EstimatedSize::Qword(1 << 63));
    assert_eq!(normalize_program(&r).size_bytes, None);
    r.estimated_size_kb = Some(EstimatedSize::Qword(u64::MAX / 1024 + 1));
    assert_eq!(normalize_program(&r).size_bytes, None);
}

#[test]
fn only_http_addresses_become_a_website() {
    assert_eq!(first_http_url(&[Some("ftp://x"), Some("HTTP://a.b")]).as_deref(), Some("HTTP://a.b"));
    assert_eq!(first_http_url(&[Some("https://"), None]), None);
    assert_eq!(first_http_url(&[None, Some("")]), None);
}

#[test]
fn duplicate_ids_get_a_suffix_and_the_first_keeps_its_own() {
    // 7-Zip registers "7-Zip" in both the 64-bit and the WOW6432Node hive.
    let mut list: Vec<Program> =
        ["7-Zip", "x", "7-Zip", "7-Zip"].iter().map(|id| Program { id: (*id).into(), ..Program::default() }).collect();
    dedupe_ids(&mut list);
    assert_eq!(list.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["7-Zip", "x", "7-Zip#2", "7-Zip#3"]);
    // Running it again on a unique list is a no-op.
    let before = list.clone();
    dedupe_ids(&mut list);
    assert_eq!(list, before);
}

#[test]
fn uninstaller_paths_like_3x() {
    let exe = |s: &str| parse_uninstaller_path(s).executable;
    assert_eq!(
        exe(r#""C:\Program Files\App\uninstall.exe" /S"#).as_deref(),
        Some(r"C:\Program Files\App\uninstall.exe")
    );
    assert_eq!(exe(r"C:\Apps\thing\uninst.exe /quiet").as_deref(), Some(r"C:\Apps\thing\uninst.exe"));
    assert_eq!(exe(r"C:\Program Files\App\uninstall.exe /S").as_deref(), Some(r"C:\Program Files\App\uninstall.exe"));
    assert_eq!(exe(""), None);
    assert_eq!(exe("   "), None);
    assert!(
        exe("rundll32.exe advpack.dll,LaunchINFSection thing.inf").unwrap().to_lowercase().contains("rundll32.exe")
    );
    for msi in ["MsiExec.exe /X{1234-5678}", "msiexec /x {1234-5678}", r#""C:\Windows\System32\msiexec.exe" /I{ABC}"#] {
        assert!(parse_uninstaller_path(msi).is_msi, "{msi}");
    }
    assert!(!parse_uninstaller_path(r#""C:\Games\uninstall.exe" /S"#).is_msi);
    assert!(!parse_uninstaller_path(r"C:\msiexecutor\u.exe").is_msi);
}

#[test]
fn display_icon_splits_file_and_index_only_at_the_end() {
    let src = |s: &str| parse_icon_source(s).map(|i| (i.path, i.index));
    assert_eq!(src(r"C:\Program Files\7-Zip\7zFM.exe"), Some((r"C:\Program Files\7-Zip\7zFM.exe".into(), 0)));
    assert_eq!(src(r"C:\P\uninstall.exe,0"), Some((r"C:\P\uninstall.exe".into(), 0)));
    assert_eq!(src(r#""C:\P\a.ico""#), Some((r"C:\P\a.ico".into(), 0)));
    assert_eq!(src(r"C:\P\x.dll, -102"), Some((r"C:\P\x.dll".into(), -102)));
    // A comma inside a path is not an index.
    assert_eq!(src(r"C:\Program Files\Foo, Inc\app.exe"), Some((r"C:\Program Files\Foo, Inc\app.exe".into(), 0)));
    assert_eq!(src(""), None);
}

#[test]
fn the_uninstaller_is_an_icon_source_only_when_it_is_a_real_file() {
    let from = |s: &str| icon_source_from_uninstaller(&program(Some(s), None)).map(|i| i.path);
    assert_eq!(from(r#""C:\A\unins.exe" /S"#).as_deref(), Some(r"C:\A\unins.exe"));
    assert_eq!(from("MsiExec.exe /X{AAAA}"), None);
    assert_eq!(from("winget uninstall"), None);
}

#[test]
fn health_needs_positive_evidence() {
    let exists_none = |_: &str| false;
    let exists_all = |_: &str| true;
    // A gone uninstaller.
    let h = assess_health(&program(Some(r#""C:\A\u.exe""#), None), &exists_none);
    assert!(h.orphaned);
    assert_eq!(h.uninstaller_missing, Some(true));
    // No command at all.
    assert!(assess_health(&program(None, None), &exists_all).orphaned);
    // A PATH-resolved command (winget) is not a path: left alone.
    let h = assess_health(&program(Some("winget uninstall"), None), &exists_none);
    assert!(!h.orphaned);
    assert_eq!(h.uninstaller_missing, None);
    // MSI: msiexec always exists, so only a missing install folder counts.
    let h = assess_health(&program(Some("MsiExec.exe /X{A}"), Some(r"C:\Gone\")), &exists_none);
    assert!(h.orphaned);
    assert!(h.reason.unwrap().contains(r"C:\Gone"));
    assert!(!assess_health(&program(Some("MsiExec.exe /X{A}"), None), &exists_none).orphaned);
}

#[test]
fn a_size_folder_is_one_programs_own_or_nothing() {
    let src = |u: Option<&str>, l: Option<&str>| size_source_for(&program(u, l));
    assert_eq!(src(None, Some(r"C:\Program Files\App\")).as_deref(), Some(r"C:\Program Files\App"));
    assert_eq!(src(None, Some(r"C:\Program Files")), None);
    assert_eq!(src(None, Some(r"C:\Windows\System32")), None);
    assert_eq!(src(None, Some(r"C:\ProgramData\X")), None);
    assert_eq!(src(None, Some(r"C:\Program Files\Common Files\X")), None);
    // The uninstaller's folder stands in when there is no InstallLocation...
    assert_eq!(
        src(Some(r#""C:\Program Files\EqualizerAPO\Uninstall.exe""#), None).as_deref(),
        Some(r"C:\Program Files\EqualizerAPO")
    );
    // ...but never msiexec's, a PATH command's, or a drive root's.
    assert_eq!(src(Some("MsiExec.exe /X{A}"), None), None);
    assert_eq!(src(Some("winget uninstall"), None), None);
    assert_eq!(src(Some(r"C:\u.exe"), None), None);
}

#[test]
fn nested_folders_compare_across_slash_styles() {
    assert!(is_strictly_inside("C:/Program Files (x86)/Ubisoft/games/R6", r"C:\Program Files (x86)\Ubisoft"));
    assert!(!is_strictly_inside(r"C:\AppData", r"C:\App"));
    assert!(!is_strictly_inside(r"C:\App\", r"C:\app"));
}

#[test]
fn msi_product_codes() {
    assert_eq!(
        product_code_from("MsiExec.exe /X{0a1b2c3d-0000-1111-2222-333344445555}").as_deref(),
        Some("{0A1B2C3D-0000-1111-2222-333344445555}")
    );
    assert_eq!(product_code_from(r#""C:\a\setup.exe" /X{0a1b2c3d-0000-1111-2222-333344445555}"#), None);
    assert_eq!(product_code_from("msiexec /i nothing"), None);
    // Windows Installer's packed key: groups 1-3 reversed whole, 4-5 in pairs.
    assert_eq!(
        pack_product_code("{12345678-9ABC-DEF0-1234-56789ABCDEF0}").as_deref(),
        Some("87654321CBA90FED21436587A9CBED0F")
    );
    assert_eq!(pack_product_code("{nope}"), None);
}

#[test]
fn the_vendor_quiet_uninstall_string_is_carried() {
    let mut r = raw("acme", "Acme");
    r.quiet_uninstall_string = Some(r#""C:\Acme\unins000.exe" /VERYSILENT"#.into());
    assert_eq!(normalize_program(&r).quiet_uninstall_string.as_deref(), Some(r#""C:\Acme\unins000.exe" /VERYSILENT"#));
    r.quiet_uninstall_string = Some(String::new());
    assert_eq!(normalize_program(&r).quiet_uninstall_string, None);
}
