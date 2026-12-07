//! Store apps, ported from 3.x's storeApps.test.js, and checked against what
//! 3.x's `/api/programs/store` returned on the same machine.

use prune_core::programs::model::{Arch, Source};
use prune_core::programs::store::*;

#[test]
fn a_real_display_name_wins_and_a_resource_reference_falls_back_to_the_identity() {
    assert_eq!(friendly_store_name("Paint", "Microsoft.Paint").as_deref(), Some("Paint"));
    assert_eq!(
        friendly_store_name("ms-resource:AppName", "Microsoft.XboxGameOverlay").as_deref(),
        Some("Xbox Game Overlay")
    );
    // A capital only starts a new word after a lowercase letter or digit.
    assert_eq!(friendly_store_name("", "Vendor.TCUI").as_deref(), Some("TCUI"));
    assert_eq!(friendly_store_name("", "Vendor.App2Go").as_deref(), Some("App2 Go"));
    assert_eq!(friendly_store_name("", ""), None);
}

#[test]
fn only_the_common_name_of_a_publisher_is_shown() {
    assert_eq!(
        publisher_from_dn("CN=Realtek Semiconductor Corp, O=Realtek, L=Hsinchu, C=TW").as_deref(),
        Some("Realtek Semiconductor Corp")
    );
    assert_eq!(publisher_from_dn(r#"CN="Acme, Inc.", O=Acme"#).as_deref(), Some("Acme, Inc."));
    assert_eq!(publisher_from_dn("Plain Name").as_deref(), Some("Plain Name"));
    assert_eq!(publisher_from_dn("  "), None);
}

#[test]
fn publisher_follows_3xs_two_patterns_in_order() {
    // The quoted pattern is tried over the whole subject first.
    assert_eq!(publisher_from_dn(r#"CN=Plain, O=X, CN="Quoted, Co""#).as_deref(), Some("Quoted, Co"));
    // An empty quoted name is no name, with no fallback to the plain pattern.
    assert_eq!(publisher_from_dn(r#"CN="", O=Acme"#), None);
    // An unterminated quote only matches the plain pattern.
    assert_eq!(publisher_from_dn(r#"CN="Acme"#).as_deref(), Some("\"Acme"));
    // Case-insensitive, spaces trimmed.
    assert_eq!(publisher_from_dn("cn=  Lower Co  ,o=x").as_deref(), Some("Lower Co"));
    // Non-ASCII before the CN does not shift anything.
    assert_eq!(publisher_from_dn("O=\u{130}stanbul, CN=Sonra").as_deref(), Some("Sonra"));
}

#[test]
fn the_manifest_display_name_is_read_and_cleaned() {
    let xml = "<Package><Identity Name=\"x\"/><Properties>\r\n<DisplayName>Calc &amp; \nMore</DisplayName></Properties></Package>";
    assert_eq!(manifest_display_name(xml), "Calc &  More");
    assert_eq!(manifest_display_name("<Package/>"), "");
}

#[test]
fn the_manifest_is_read_the_way_an_xml_parser_would() {
    let wrap = |inner: &str| format!("<Package><Properties>{inner}</Properties></Package>");
    // A CRLF is one line break to a parser, so one space, not two.
    assert_eq!(manifest_display_name(&wrap("<DisplayName>A\r\nB</DisplayName>")), "A B");
    // Numeric references, CDATA and attributes on the tag.
    assert_eq!(manifest_display_name(&wrap("<DisplayName>Caf&#233; &#x41;</DisplayName>")), "Caf\u{e9} A");
    assert_eq!(manifest_display_name(&wrap("<DisplayName><![CDATA[R&D <Lab>]]></DisplayName>")), "R&D <Lab>");
    assert_eq!(manifest_display_name(&wrap("<DisplayName xml:space=\"preserve\">  Padded  </DisplayName>")), "Padded");
    // An element of the same name outside Properties is not the display name.
    assert_eq!(
        manifest_display_name(
            "<Package><Applications><DisplayName>Tile</DisplayName></Applications><Properties><DisplayName>Real</DisplayName></Properties></Package>"
        ),
        "Real"
    );
    assert_eq!(manifest_display_name(&wrap("<DisplayName/>")), "");
    // Greek survives (the 3.x comment's mojibake case), through UTF-8 and UTF-16 files.
    let greek = wrap("<DisplayName>\u{395}\u{3bb}\u{3bb}\u{3b7}\u{3bd}\u{3b9}\u{3ba}\u{3ac}</DisplayName>");
    let expected = "\u{395}\u{3bb}\u{3bb}\u{3b7}\u{3bd}\u{3b9}\u{3ba}\u{3ac}";
    assert_eq!(manifest_display_name(&decode_manifest(greek.as_bytes())), expected);
    let mut utf16 = vec![0xFF, 0xFE];
    utf16.extend(greek.encode_utf16().flat_map(u16::to_le_bytes));
    assert_eq!(manifest_display_name(&decode_manifest(&utf16)), expected);
    let mut bom = vec![0xEF, 0xBB, 0xBF];
    bom.extend(wrap("<DisplayName>Bom</DisplayName>").bytes());
    assert_eq!(manifest_display_name(&decode_manifest(&bom)), "Bom");
}

#[test]
fn a_package_becomes_a_row_like_a_program() {
    let raw = RawPackage {
        name: "Microsoft.Paint".into(),
        package_full_name: "Microsoft.Paint_11.0_x64__8wekyb3d8bbwe".into(),
        publisher: "CN=Microsoft Corporation, O=Microsoft".into(),
        version: "11.0.0.0".into(),
        install_location: r"C:\Program Files\WindowsApps\Paint".into(),
        display_name: "ms-resource:AppName".into(),
        architecture: "X64".into(),
        size_bytes: Some(0),
        install_date: Some("2026-09-24".into()),
    };
    let p = normalize_store_app(&raw).unwrap();
    assert_eq!(p.id, "store:Microsoft.Paint_11.0_x64__8wekyb3d8bbwe");
    assert_eq!((p.name.as_str(), p.publisher.as_str(), p.source), ("Paint", "Microsoft Corporation", Source::Store));
    assert_eq!(p.architecture, Some(Arch::Bits64));
    assert_eq!(p.size_bytes, None, "zero would read as free");
    assert!(p.install_date_approximate);
    assert_eq!(p.package_name.as_deref(), Some("Microsoft.Paint"));
    assert!(normalize_store_app(&RawPackage::default()).is_none());
    assert_eq!(architecture_of("Neutral"), None);
}

#[test]
fn parity_details_of_a_row() {
    let base = RawPackage {
        name: "Vendor.Thing".into(),
        package_full_name: "Vendor.Thing_1_x86__abc".into(),
        architecture: "X86OnArm64".into(),
        ..RawPackage::default()
    };
    let p = normalize_store_app(&base).unwrap();
    // No publisher: 3.x's own words. No date: not approximate. An architecture 3.x has no word for: blank.
    assert_eq!(p.publisher, "Unknown Publisher");
    assert!(!p.install_date_approximate && p.install_date.is_none());
    assert_eq!((p.architecture, p.install_location, p.size_bytes), (None, None, None));
    assert_eq!(architecture_of("Arm64"), Some(Arch::Bits64));
    assert_eq!(architecture_of("X86"), Some(Arch::Bits32));
    assert_eq!(architecture_of("Arm"), Some(Arch::Bits32));
    // A package with no usable name is dropped, like 3.x's null.
    assert!(normalize_store_app(&RawPackage { name: String::new(), ..base }).is_none());
}

#[test]
fn the_non_removable_answer_parses_one_package_or_many() {
    let many = parse_non_removable(r#"[{"n":"A_1","r":true},{"n":"B_1","r":false},{"x":1}]"#);
    assert_eq!((many["A_1"], many["B_1"], many.len()), (true, false, 2));
    assert!(parse_non_removable(r#"{"n":"A_1","r":true}"#)["A_1"]);
    assert!(parse_non_removable("not json").is_empty());
    assert!(parse_non_removable("").is_empty());
}

/// Prune runs elevated from a per-user folder: PowerShell (and every program
/// it starts) is given by its full System32 path, never found by bare name.
#[cfg(windows)]
#[test]
fn powershell_is_started_from_system32_by_full_path() {
    let system = prune_core::system::system_directory().expect("System32");
    assert!(system.is_absolute(), "{}", system.display());
    let windows = std::env::var_os("SystemRoot").map(std::path::PathBuf::from).expect("SystemRoot");
    assert!(system.to_string_lossy().eq_ignore_ascii_case(&windows.join("System32").to_string_lossy()));
    let ps = prune_core::system::powershell().expect("PowerShell's path");
    assert!(ps.is_absolute() && ps.starts_with(&system), "{}", ps.display());
    assert!(ps.to_string_lossy().to_lowercase().ends_with(r"\windowspowershell\v1.0\powershell.exe"));
    assert!(ps.is_file(), "Windows PowerShell ships with every supported Windows");
    let explorer = prune_core::system::windows_directory().expect("Windows folder").join("explorer.exe");
    assert!(explorer.is_absolute() && explorer.is_file(), "{}", explorer.display());
    // No source file starts a program by bare name.
    let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut stack = vec![src];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(dir).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let text = std::fs::read_to_string(&path).unwrap();
                assert!(!text.contains("Command::new(\""), "a bare-name spawn in {}", path.display());
            }
        }
    }
}

#[cfg(windows)]
#[test]
fn lists_the_same_store_apps_as_3x() {
    let Some(dir) = std::env::var_os("PRUNE_3X_DIR").map(std::path::PathBuf::from) else { return };
    let theirs: serde_json::Value = serde_json::from_slice(&std::fs::read(dir.join("store.json")).unwrap()).unwrap();
    let theirs = theirs["apps"].as_array().unwrap();
    let ours = list_store_apps();
    let ids = |v: Vec<&str>| {
        let mut v = v;
        v.sort_unstable();
        v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>()
    };
    let our_ids = ids(ours.iter().map(|p| p.id.as_str()).collect());
    let their_ids = ids(theirs.iter().map(|p| p["id"].as_str().unwrap()).collect());
    let missing: Vec<_> = their_ids.iter().filter(|i| !our_ids.contains(i)).collect();
    let extra: Vec<_> = our_ids.iter().filter(|i| !their_ids.contains(i)).collect();
    assert!(missing.is_empty() && extra.is_empty(), "missing {missing:?}, extra {extra:?}");
    for p in &ours {
        let t = theirs.iter().find(|t| t["id"] == p.id.as_str()).unwrap();
        assert_eq!(p.name, t["name"].as_str().unwrap(), "{}", p.id);
        assert_eq!(p.publisher, t["publisher"].as_str().unwrap(), "{}", p.id);
        assert_eq!(p.version, t["version"].as_str().unwrap(), "{}", p.id);
        assert_eq!(p.install_location.as_deref(), t["installLocation"].as_str(), "{}", p.id);
        assert_eq!(p.architecture.map(|a| a.label()), t["architecture"].as_str(), "{}", p.id);
        assert_eq!(p.install_date.as_deref(), t["installDate"].as_str(), "{}", p.id);
        assert_eq!(p.size_bytes, t["sizeBytes"].as_u64(), "{}", p.id);
    }
    // The one flag with no API, from the one PowerShell call.
    let flags = read_non_removable();
    assert!(!flags.is_empty(), "the NonRemovable call answered nothing");
    for t in theirs {
        let id = t["packageFullName"].as_str().unwrap();
        assert_eq!(flags.get(id).copied(), t["nonRemovable"].as_bool(), "{id}");
    }
    eprintln!("compared {} Store apps with 3.x ({} NonRemovable flags)", ours.len(), flags.len());
}
