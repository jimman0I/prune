//! Chocolatey and browser extensions, ported from 3.x's chocolateyApps.test.js,
//! browserExtensions.test.js and firefoxExtensions.test.js, and checked
//! against what 3.x returned on the same machine.

#[path = "support/gone.rs"]
mod gone;

use std::fs;
use std::path::{Path, PathBuf};

use prune_core::programs::chocolatey::*;
use prune_core::programs::extensions::*;
use prune_core::programs::model::Program;
use serde_json::json;

const NUSPEC: &str = "<?xml version=\"1.0\"?><package><metadata><id>python314</id><version>3.14.0</version>\
<title>Python 3.14</title><authors>Python Software Foundation &amp; friends</authors><summary><![CDATA[A <b>language</b>]]></summary></metadata></package>";

#[test]
fn a_nuspec_gives_the_fields_the_list_uses() {
    let n = parse_nuspec(NUSPEC).unwrap();
    assert_eq!((n.id.as_str(), n.version.as_str(), n.title.as_str()), ("python314", "3.14.0", "Python 3.14"));
    assert_eq!(n.authors, "Python Software Foundation & friends");
    assert_eq!(n.summary, "A <b>language</b>");
    assert!(parse_nuspec("<package/>").is_none());
    assert!(parse_nuspec("<metadata><version>1</version></metadata>").is_none());
}

#[test]
fn registry_snapshots_and_key_spellings() {
    let keys =
        parse_registry_snapshot("<k><KeyPath>HKEY_LOCAL_MACHINE\\SOFTWARE\\X</KeyPath></k><KeyPath>HKLM:\\Y</KeyPath>");
    assert_eq!(keys, [r"HKEY_LOCAL_MACHINE\SOFTWARE\X", r"HKLM:\Y"]);
    assert_eq!(canonical_key_path(r"HKEY_LOCAL_MACHINE\SOFTWARE\X"), canonical_key_path("hklm:/software//x/"));
    assert_eq!(canonical_key_path(r"HKCU:\a"), r"HKCU\A");
}

fn package(id: &str, keys: &[&str]) -> Package {
    Package {
        meta: Nuspec {
            id: id.into(),
            version: "1.0".into(),
            title: String::new(),
            authors: "me".into(),
            summary: String::new(),
        },
        folder: format!(r"C:\ProgramData\chocolatey\lib\{id}"),
        size_bytes: 42,
        registry_keys: keys.iter().map(|k| (*k).to_owned()).collect(),
    }
}

#[test]
fn only_packages_without_an_add_remove_entry_get_rows_and_the_rest_are_tagged() {
    let packages = [
        package("oscdimg", &[]),
        package("python314", &[r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{GUID}"]),
    ];
    let rows = chocolatey_rows(&packages);
    assert_eq!(rows.len(), 1);
    assert_eq!(
        (rows[0].id.as_str(), rows[0].name.as_str(), rows[0].chocolatey_id.as_deref()),
        ("chocolatey:oscdimg", "oscdimg", Some("oscdimg"))
    );

    let installed = Program {
        id: "{GUID}".into(),
        registry_key: Some(r"HKLM:\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{GUID}".into()),
        ..Program::default()
    };
    let other = Program { id: "x".into(), registry_key: Some(r"HKLM:\other".into()), ..Program::default() };
    let managed = managed_programs(&packages, &[installed, other]);
    assert_eq!(managed.len(), 1);
    assert_eq!(managed["{GUID}"], "python314");
}

#[test]
fn extension_names_resolve_through_the_locale_messages() {
    let messages = json!({"extName": {"message": " uBlock Origin "}});
    assert_eq!(resolve_extension_name("__MSG_extName__", Some(&messages)).as_deref(), Some("uBlock Origin"));
    // 3.x tries the key as written, then lowercased; it does not search the keys case-insensitively.
    assert_eq!(resolve_extension_name("__MSG_EXTNAME__", Some(&messages)), None);
    let lower = json!({"extension_name": {"message": "Bitwarden"}});
    assert_eq!(resolve_extension_name("__MSG_EXTENSION_NAME__", Some(&lower)).as_deref(), Some("Bitwarden"));
    assert_eq!(resolve_extension_name("__MSG_extName__", Some(&json!({"extName": {"message": "  "}}))), None);
    assert_eq!(resolve_extension_name("__MSG___", None).as_deref(), Some("__MSG___"));
    assert_eq!(resolve_extension_name("__MSG_missing__", Some(&messages)), None);
    assert_eq!(resolve_extension_name("__MSG_x__", None), None);
    assert_eq!(resolve_extension_name(" Plain ", None).as_deref(), Some("Plain"));
    assert_eq!(resolve_extension_name("  ", None), None);
}

#[test]
fn the_newest_version_folder_is_compared_numerically() {
    let v = |names: &[&str]| newest_version_dir(&names.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
    assert_eq!(v(&["1.0.9_0", "1.0.10_0", "1.0.2_0"]).as_deref(), Some("1.0.10_0"));
    assert_eq!(v(&[]), None);
}

#[test]
fn profiles_ini_relative_and_absolute() {
    let ini = "[Profile0]\nName=default\nIsRelative=1\nPath=Profiles/abc.default\n\n[Profile1]\nIsRelative=0\nPath=D:/Moved/profile\n\n[General]\nStartWithLastProfile=1";
    let base = Path::new(r"C:\Users\u\AppData\Roaming\Mozilla\Firefox");
    assert_eq!(parse_profiles_ini(ini, base), [base.join(r"Profiles\abc.default"), PathBuf::from(r"D:\Moved\profile")]);
}

#[test]
fn only_user_installed_extensions_with_the_fields_a_row_needs() {
    let ok = json!({"id":"a@b","location":"app-profile","type":"extension","defaultLocale":{"name":"Add-on"},"version":"2","active":true});
    let (id, name, version, path, enabled) = normalize_firefox_addon(&ok).unwrap();
    assert_eq!((id.as_str(), name.as_str(), version.as_str(), path, enabled), ("a@b", "Add-on", "2", None, true));
    assert!(
        normalize_firefox_addon(&json!({"id":"a","location":"app-builtin","defaultLocale":{"name":"x"}})).is_none()
    );
    assert!(
        normalize_firefox_addon(
            &json!({"id":"a","location":"app-profile","type":"theme","defaultLocale":{"name":"x"}})
        )
        .is_none()
    );
    assert!(normalize_firefox_addon(&json!({"id":"a","location":"app-profile"})).is_none());
    assert!(
        !normalize_firefox_addon(
            &json!({"id":"a","location":"app-profile","defaultLocale":{"name":"x"},"userDisabled":true})
        )
        .unwrap()
        .4
    );
}

// ---- parity pins against 3.x's own tests and edge cases ----

#[test]
fn nuspec_tags_ignore_case_cdata_is_unwrapped_once_and_non_ascii_does_not_shift_offsets() {
    let n = parse_nuspec("<Package><METADATA><ID>İx</ID><Version>1</Version><title><![CDATA[a &amp; <![CDATA[b]]></title></METADATA></Package>").unwrap();
    assert_eq!((n.id.as_str(), n.version.as_str()), ("İx", "1"));
    assert_eq!(n.title, "a & <![CDATA[b");
    assert_eq!(parse_registry_snapshot("<KEYPATH>HKLM:\\İ</KEYPATH><keypath> </keypath>"), [r"HKLM:\İ"]);
    assert_eq!(parse_nuspec("not xml"), None);
}

#[test]
fn key_spellings_strip_one_colon_and_junk_is_comparable() {
    assert_eq!(canonical_key_path("hkey_current_user::a"), "HKCU:A");
    assert_eq!(canonical_key_path(r"HKEY_USERS\S-1\x\\"), r"HKU\S-1\X");
    assert_eq!(canonical_key_path(r"software\x"), r"SOFTWARE\X");
}

#[test]
fn version_folders_compare_like_parse_int_and_ties_keep_the_first() {
    let v = |names: &[&str]| newest_version_dir(&names.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
    assert_eq!(v(&["1.0.0", "1.2.0", "1.1.9"]).as_deref(), Some("1.2.0"));
    assert_eq!(v(&["4.9.129_0", "4.9.100_0"]).as_deref(), Some("4.9.129_0"));
    assert_eq!(v(&["2.3.10"]).as_deref(), Some("2.3.10"));
    // parseInt reads leading digits: "10beta" is 10, and 1.0 equals 1.0.0 so the first listed stays.
    assert_eq!(v(&["1.10beta", "1.9"]).as_deref(), Some("1.10beta"));
    assert_eq!(v(&["1.0", "1.0.0"]).as_deref(), Some("1.0"));
    assert_eq!(v(&["1.0.0", "1.0"]).as_deref(), Some("1.0.0"));
}

#[test]
fn profiles_ini_edge_cases_match_3x() {
    let base = Path::new(r"C:\ff");
    assert_eq!(
        parse_profiles_ini("[Profile0]\r\nIsRelative=1\r\nPath=Profiles/a\r\n", base),
        [base.join(r"Profiles\a")]
    );
    assert_eq!(
        parse_profiles_ini("[Profile0]\nIsRelative=0\nPath=D:\\ff\\myprofile\n", base),
        [PathBuf::from(r"D:\ff\myprofile")]
    );
    assert!(parse_profiles_ini("[General]\nStartWithLastProfile=1\nVersion=2\n", base).is_empty());
    assert!(parse_profiles_ini("", base).is_empty());
    // an empty Path names nothing; a rooted path with no drive is absolute (Node's win32 rule)
    assert!(parse_profiles_ini("[Profile0]\nPath=\n", base).is_empty());
    assert_eq!(parse_profiles_ini("[Profile0]\nPath=/Moved/p\n", base), [PathBuf::from(r"\Moved\p")]);
    // IsRelative resets for each section
    assert_eq!(
        parse_profiles_ini("[Profile0]\nIsRelative=0\nPath=D:/x\n[Profile1]\nPath=rel\n", base),
        [PathBuf::from(r"D:\x"), base.join("rel")]
    );
}

#[test]
fn addon_type_uses_js_truthiness_and_themes_dictionaries_and_locales_are_out() {
    let addon = |extra: serde_json::Value| {
        let mut a = json!({"id":"a@b","location":"app-profile","defaultLocale":{"name":"x"}});
        a.as_object_mut().unwrap().extend(extra.as_object().unwrap().clone());
        a
    };
    for t in ["theme", "dictionary", "locale"] {
        assert!(normalize_firefox_addon(&addon(json!({"type": t}))).is_none());
    }
    assert!(normalize_firefox_addon(&addon(json!({"type": 5}))).is_none());
    assert!(normalize_firefox_addon(&addon(json!({"type": ""}))).is_some());
    assert!(normalize_firefox_addon(&addon(json!({"type": null}))).is_some());
    for location in ["app-builtin", "app-system-defaults", "app-global"] {
        assert!(normalize_firefox_addon(&addon(json!({"location": location}))).is_none());
    }
    assert!(normalize_firefox_addon(&addon(json!({"id": ""}))).is_none());
    assert!(normalize_firefox_addon(&addon(json!({"defaultLocale": {}}))).is_none());
    assert!(normalize_firefox_addon(&json!({})).is_none());
    assert!(normalize_firefox_addon(&json!(null)).is_none());
    assert!(normalize_firefox_addon(&json!("nonsense")).is_none());
    assert!(!normalize_firefox_addon(&addon(json!({"active": false}))).unwrap().4);
    assert!(normalize_firefox_addon(&addon(json!({"version": 3}))).unwrap().2.is_empty());
}

fn scratch(name: &str) -> PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static N: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "prune-sources-{}-{name}-{}",
        std::process::id(),
        N.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    gone::when_over(&dir);
    dir
}

fn write(path: &Path, text: &str) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

#[test]
fn chocolatey_packages_are_read_from_disk_the_way_3x_reads_them() {
    let root = scratch("choco");
    let nuspec = |id: &str, version: &str, title: &str| {
        format!(
            "<package><metadata><id>{id}</id><version>{version}</version><title>{title}</title></metadata></package>"
        )
    };
    write(&root.join(r"lib\python314\python314.NUSPEC"), &nuspec("python314", "3.14.5", "Python"));
    write(&root.join(r"lib\python314\tools\chocolateyInstall.ps1"), &"x".repeat(100));
    write(
        &root.join(r".chocolatey\python314.3.14.5\.registry"),
        r"<registrySnapshot><keys><key><KeyPath>HKEY_LOCAL_MACHINE\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{py}</KeyPath></key></keys></registrySnapshot>",
    );
    write(&root.join(r"lib\oscdimg\oscdimg.nuspec"), &nuspec("oscdimg", "10.1", "Oscdimg in PATH"));
    fs::create_dir_all(root.join(r"lib\broken")).unwrap(); // no nuspec: skipped
    write(&root.join(r"lib\notes.txt"), "a file, not a package");

    let mut packages = read_packages(&root);
    packages.sort_by(|a, b| a.meta.id.cmp(&b.meta.id));
    assert_eq!(packages.iter().map(|p| p.meta.id.as_str()).collect::<Vec<_>>(), ["oscdimg", "python314"]);
    assert_eq!(packages[1].registry_keys.len(), 1);
    assert!(packages[0].registry_keys.is_empty());
    #[cfg(windows)]
    assert!(packages[1].size_bytes >= 100);
    let rows = chocolatey_rows(&packages);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].name, "Oscdimg in PATH");
    assert_eq!(rows[0].version, "10.1");
    assert_eq!(rows[0].publisher, "");

    // the managed map matches whatever spelling the key has
    let listed = Program {
        id: "{py}".into(),
        registry_key: Some(r"HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\{PY}".into()),
        ..Program::default()
    };
    assert_eq!(managed_programs(&packages, &[listed])["{py}"], "python314");
    assert!(read_packages(&root.join("nothing-here")).is_empty());
    let _ = fs::remove_dir_all(&root);
}

fn roots(dir: &Path) -> Roots {
    Roots { local: Some(dir.to_owned()), roaming: Some(dir.to_owned()) }
}

#[test]
fn chromium_extensions_use_the_newest_manifest_resolve_names_and_skip_built_ins() {
    let root = scratch("chromium");
    let ext = root.join(r"Google\Chrome\User Data");
    let manifest = |name: &str, version: &str, locale: &str| {
        format!("{{\"name\":\"{name}\",\"version\":\"{version}\",\"default_locale\":\"{locale}\"}}")
    };
    // an old and a new version folder: the name comes from the new one, the size counts both
    write(&ext.join(r"Default\Extensions\aaaa\1.0.9_0\manifest.json"), &manifest("Old Name", "1.0.9", ""));
    write(&ext.join(r"Default\Extensions\aaaa\1.0.10_0\manifest.json"), &manifest("__MSG_extName__", "1.0.10", ""));
    write(
        &ext.join(r"Default\Extensions\aaaa\1.0.10_0\_locales\en\messages.json"),
        r#"{"extName":{"message":" Real Name "}}"#,
    );
    write(&ext.join(r"Profile 2\Extensions\bbbb\2.0_0\manifest.json"), &manifest("Second Profile", "2.0", "en"));
    write(
        &ext.join(r"Profile 2\Extensions\nmmhkkegccagdldgiimedpiccmgmieda\1_0\manifest.json"),
        &manifest("Payments", "1", "en"),
    );
    write(&ext.join(r"Profile 3\Extensions\cccc\1_0\manifest.json"), "{ not json");
    write(&ext.join(r"Profile 4\Extensions\dddd\1_0\manifest.json"), &manifest("__MSG_gone__", "1", "en"));
    write(&ext.join(r"Guest Profile\Extensions\eeee\1_0\manifest.json"), &manifest("Not A Profile", "1", "en"));
    write(&ext.join(r"Profile x\Extensions\ffff\1_0\manifest.json"), &manifest("Not A Profile", "1", "en"));

    let found = list_browser_extensions_in(&roots(&root));
    let mut names: Vec<_> = found.iter().map(|e| (e.name.as_str(), e.version.as_str(), e.id.as_str())).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            ("Real Name", "1.0.10", "extension:chrome:Default:aaaa"),
            ("Second Profile", "2.0", "extension:chrome:Profile 2:bbbb")
        ]
    );
    assert!(found.iter().all(|e| e.browser.as_deref() == Some("Chrome")));
    assert!(found.iter().any(|e| e.extension_id.as_deref() == Some("aaaa")
        && e.install_location.as_deref() == Some(ext.join(r"Default\Extensions\aaaa").to_str().unwrap())));
    #[cfg(windows)]
    {
        let aaaa = found.iter().find(|e| e.extension_id.as_deref() == Some("aaaa")).unwrap();
        let both = fs::metadata(ext.join(r"Default\Extensions\aaaa\1.0.9_0\manifest.json")).unwrap().len()
            + fs::metadata(ext.join(r"Default\Extensions\aaaa\1.0.10_0\manifest.json")).unwrap().len()
            + fs::metadata(ext.join(r"Default\Extensions\aaaa\1.0.10_0\_locales\en\messages.json")).unwrap().len();
        assert_eq!(aaaa.size_bytes, Some(both), "every version folder counts");
    }
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn an_empty_default_locale_falls_back_to_en() {
    let root = scratch("locale");
    let ext = root.join(r"Microsoft\Edge\User Data\Default\Extensions\aaaa\1_0");
    write(&ext.join("manifest.json"), r#"{"name":"__MSG_n__","version":"1","default_locale":""}"#);
    write(&ext.join(r"_locales\en\messages.json"), r#"{"N":{"message":"Via en"}}"#);
    // 3.x does not search keys case-insensitively beyond the lowercased spelling: "n" is missing
    assert!(list_browser_extensions_in(&roots(&root)).is_empty());
    write(&ext.join(r"_locales\en\messages.json"), r#"{"n":{"message":"Via en"}}"#);
    let found = list_browser_extensions_in(&roots(&root));
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].name.as_str(), found[0].browser.as_deref()), ("Via en", Some("Edge")));
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn gecko_profiles_come_from_the_ini_or_the_profiles_folder_and_merge_into_one_list() {
    let root = scratch("gecko");
    let base = root.join(r"Mozilla\Firefox");
    let profile = base.join(r"Profiles\abc.default-release");
    write(&base.join("profiles.ini"), "[Profile0]\nName=default\nIsRelative=1\nPath=Profiles/abc.default-release\n");
    write(&profile.join(r"extensions\demo@example.com.xpi"), &"x".repeat(2048));
    write(
        &profile.join("extensions.json"),
        r#"{"schemaVersion":35,"addons":[
            {"id":"demo@example.com","location":"app-profile","type":"extension","version":"2.1.0","active":true,"defaultLocale":{"name":"Demo Blocker"}},
            {"id":"builtin@mozilla.org","location":"app-builtin","type":"extension","version":"1.0","defaultLocale":{"name":"Shipped With Firefox"}},
            {"id":"off@example.com","location":"app-profile","userDisabled":true,"defaultLocale":{"name":"Turned Off"}}]}"#,
    );
    // no profiles.ini for LibreWolf: the Profiles folder is used
    write(
        &root.join(r"LibreWolf\Profiles\zzz.default\extensions.json"),
        r#"{"addons":[{"id":"solo@example.com","location":"app-profile","type":"extension","version":"1.0","defaultLocale":{"name":"Solo"}}]}"#,
    );
    // a malformed index gives nothing and no panic
    write(&root.join(r"Waterfox\Profiles\broken.default\extensions.json"), "{ this is not json");

    let found = list_browser_extensions_in(&roots(&root));
    let mut names: Vec<_> = found.iter().map(|e| (e.browser.as_deref().unwrap(), e.name.as_str(), e.enabled)).collect();
    names.sort_unstable();
    assert_eq!(
        names,
        [
            ("Firefox", "Demo Blocker", Some(true)),
            ("Firefox", "Turned Off", Some(false)),
            ("LibreWolf", "Solo", Some(true))
        ]
    );
    let demo = found.iter().find(|e| e.extension_id.as_deref() == Some("demo@example.com")).unwrap();
    assert_eq!(demo.id, format!("extension:firefox:{}:demo@example.com", profile.display()));
    #[cfg(windows)]
    assert_eq!(demo.size_bytes, Some(2048));
    assert!(list_browser_extensions_in(&roots(&scratch("empty"))).is_empty());
    assert!(list_browser_extensions_in(&Roots::default()).is_empty());
    let _ = fs::remove_dir_all(&root);
}
#[cfg(windows)]
#[ignore = "needs PRUNE_3X_DIR"]
#[test]
fn matches_3x_on_this_machine() {
    let Some(dir) = std::env::var_os("PRUNE_3X_DIR").map(PathBuf::from) else { return };
    let read = |f: &str| -> serde_json::Value { serde_json::from_slice(&std::fs::read(dir.join(f)).unwrap()).unwrap() };

    let packages = read_packages(&chocolatey_root());
    let rows = chocolatey_rows(&packages);
    let theirs = read("chocolatey.json");
    let mut ours: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    let mut want: Vec<&str> = theirs["apps"].as_array().unwrap().iter().map(|r| r["id"].as_str().unwrap()).collect();
    ours.sort_unstable();
    want.sort_unstable();
    assert_eq!(ours, want, "the same package-only rows");
    let managed = managed_programs(&packages, &prune_core::programs::registry::list_installed_programs());
    assert_eq!(managed.len(), theirs["managed"].as_object().unwrap().len());

    let extensions = list_browser_extensions();
    let theirs = read("extensions.json");
    let want = theirs["extensions"].as_array().unwrap();
    assert_eq!(extensions.len(), want.len());
    for t in want {
        let e = extensions
            .iter()
            .find(|e| e.id == t["id"].as_str().unwrap())
            .unwrap_or_else(|| panic!("{} missing", t["id"]));
        assert_eq!(e.name, t["name"].as_str().unwrap());
        assert_eq!(e.version, t["version"].as_str().unwrap());
        assert_eq!(e.browser.as_deref(), t["browser"].as_str());
        assert_eq!(e.install_location.as_deref(), t["installLocation"].as_str());
    }
    let sizes: Vec<_> = extensions.iter().map(|e| e.size_bytes.unwrap_or(0)).collect();
    assert!(sizes.windows(2).all(|w| w[0] >= w[1]), "largest first");
}

const ID: &str = "abcdefghijklmnopabcdefghijklmnop";

#[test]
fn a_chromium_extension_gets_its_own_page_in_that_browser() {
    assert_eq!(
        extension_page_address("Chrome", ID).as_deref(),
        Some("chrome://extensions/?id=abcdefghijklmnopabcdefghijklmnop")
    );
    assert_eq!(
        extension_page_address("Edge", ID).as_deref(),
        Some("edge://extensions/?id=abcdefghijklmnopabcdefghijklmnop")
    );
    for (browser, scheme) in [("Brave", "brave"), ("Vivaldi", "vivaldi"), ("Opera", "opera")] {
        assert_eq!(extension_page_address(browser, ID), Some(format!("{scheme}://extensions/?id={ID}")));
    }
}

#[test]
fn a_gecko_browser_gets_the_add_ons_page_whatever_the_id() {
    for browser in ["Firefox", "LibreWolf", "Waterfox", "Zen", "SeaMonkey"] {
        assert_eq!(extension_page_address(browser, "{some-uuid}").as_deref(), Some("about:addons"));
    }
}

#[test]
fn an_unknown_browser_or_a_bad_id_gets_no_address() {
    assert_eq!(extension_page_address("Netscape", ID), None);
    assert_eq!(extension_page_address("Chrome", "short"), None);
    assert_eq!(extension_page_address("Chrome", "ABCDEFGHIJKLMNOPABCDEFGHIJKLMNOP"), None);
    assert_eq!(extension_page_address("Chrome", "abcdefghijklmnopabcdefghijklmnoq"), None);
    assert_eq!(extension_page_address("Chrome", &format!("{ID}x")), None);
    assert!(is_chromium_id(ID));
}
