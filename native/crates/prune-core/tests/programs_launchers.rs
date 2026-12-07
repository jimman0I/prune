//! Launcher records and the size plan, ported from 3.x's steamApps.test.js,
//! epicApps.test.js, gogApps.test.js, launcherMatch.test.js and
//! programSizes.test.js / programSizes.shared.test.js.

use std::collections::HashMap;

use prune_core::programs::launchers::*;
use prune_core::programs::model::Program;
use prune_core::programs::sizes::plan_sizes;

fn program(id: &str, name: &str, uninstall: Option<&str>, location: Option<&str>) -> Program {
    Program {
        id: id.into(),
        name: name.into(),
        uninstall_string: uninstall.map(Into::into),
        install_location: location.map(Into::into),
        ..Program::default()
    }
}

const ACF: &str = r#""AppState"
{
	"appid"		"230410"
	"name"		"Warframe"
	"installdir"		"Warframe"
	"SizeOnDisk"		"51300000000"
}"#;

#[test]
fn steam_ids_manifests_and_libraries() {
    assert_eq!(parse_steam_app_id(r#""C:\Steam\steam.exe" steam://uninstall/230410"#).as_deref(), Some("230410"));
    assert_eq!(parse_steam_app_id("C:\\x\\u.exe /S"), None);
    let m = parse_app_manifest(ACF).unwrap();
    assert_eq!((m.appid.as_str(), m.name.as_deref(), m.size_bytes), ("230410", Some("Warframe"), Some(51_300_000_000)));
    // Queued or downloading: 0 is not a size.
    assert_eq!(parse_app_manifest(&ACF.replace("51300000000", "0")).unwrap().size_bytes, None);
    assert!(parse_app_manifest("nothing").is_none());
    let vdf = "\"libraryfolders\"\n{\n\t\"0\"\n\t{\n\t\t\"path\"\t\t\"C:\\\\Program Files (x86)\\\\Steam\"\n\t}\n\t\"1\"\n\t{\n\t\t\"path\"\t\t\"D:\\\\Games\\\\SteamLibrary\"\n\t}\n}";
    assert_eq!(parse_library_paths(vdf), [r"C:\Program Files (x86)\Steam", r"D:\Games\SteamLibrary"]);
}

#[test]
fn steam_is_found_from_its_own_entry() {
    let steam = program("Steam", "Steam", Some(r#""C:\Games\Steam\uninstall.exe""#), None);
    assert_eq!(steam_root_from(&[steam]).as_deref(), Some(r"C:\Games\Steam"));
    let located = program("Steam", "steam", None, Some(r"D:\Steam\"));
    assert_eq!(steam_root_from(&[located]).as_deref(), Some(r"D:\Steam"));
    assert_eq!(steam_root_from(&[program("a", "Other", None, None)]), None);
}

#[test]
fn epic_manifests_normalize_slashes_and_skip_unfinished_installs() {
    let item = r#"{"AppName":"Fortnite","DisplayName":"Fortnite","InstallLocation":"C:/Epic Games/Fortnite/","InstallSize":123}"#;
    let app = parse_epic_manifest(item).unwrap();
    assert_eq!((app.install_location.as_str(), app.size_bytes), (r"C:\Epic Games\Fortnite", Some(123)));
    assert!(parse_epic_manifest(r#"{"InstallLocation":"C:/x","bIsIncompleteInstall":true}"#).is_none());
    assert!(parse_epic_manifest("{half written").is_none());
    assert!(parse_epic_manifest(r#"{"AppName":"x"}"#).is_none());
}

#[test]
fn gog_keeps_the_version_and_the_folder() {
    let raw = GogRaw {
        game_name: "Witcher 3".into(),
        path: "C:/GOG/Witcher 3/".into(),
        working_dir: String::new(),
        ver: " 4.04 ".into(),
    };
    let app = normalize_gog_game(&raw).unwrap();
    assert_eq!((app.install_location.as_str(), app.version.as_deref()), (r"C:\GOG\Witcher 3", Some("4.04")));
    assert!(normalize_gog_game(&GogRaw::default()).is_none());
}

#[test]
fn a_launcher_record_matches_by_folder_then_by_exact_name() {
    let apps = vec![
        LauncherApp {
            name: None,
            display_name: Some("Fortnite Festival Companion".into()),
            install_location: r"C:\E\FFC".into(),
            size_bytes: Some(1),
            version: None,
        },
        LauncherApp {
            name: None,
            display_name: Some("The Witcher 3: Wild Hunt".into()),
            install_location: r"C:\GOG\W3".into(),
            size_bytes: None,
            version: None,
        },
    ];
    let by_folder = program("a", "Whatever", None, Some("c:/gog/w3/"));
    assert_eq!(match_launcher_app(&by_folder, &apps).unwrap().install_location, r"C:\GOG\W3");
    let by_name = program("b", "The Witcher 3 Wild Hunt", None, None);
    assert!(match_launcher_app(&by_name, &apps).is_some());
    // A prefix is never a hit.
    assert!(match_launcher_app(&program("c", "Fortnite", None, None), &apps).is_none());
}

#[test]
fn sizes_come_from_the_most_trusted_source_and_never_from_a_shared_folder() {
    let steam_game = program("sg", "A Game", Some("\"C:\\Steam\\steam.exe\" steam://uninstall/10"), None);
    let steam_entry = program("steam", "Steam", Some(r#""C:\Games\Steam\uninstall.exe""#), None);
    // Two programs fall back to the same launcher folder: neither is measured.
    let shared_a = program("ua", "Ubi A", Some(r#""C:\Ubisoft\Launcher\uninstall.exe""#), None);
    let shared_b = program("ub", "Ubi B", Some(r#""C:\Ubisoft\Launcher\uninstall.exe""#), None);
    // One program, one folder: measured.
    let alone = program("al", "Alone", Some(r#""C:\Program Files\Alone\unins.exe""#), None);
    let located = program("lo", "Located", None, Some(r"C:\Program Files\Located"));
    let declared =
        Program { size_bytes: Some(5), ..program("de", "Declared", None, Some(r"C:\Program Files\Declared")) };

    let steam: HashMap<String, SteamApp> = HashMap::from([(
        "10".into(),
        SteamApp { size_bytes: Some(777), name: None, path: Some(r"C:\Games\Steam\steamapps\common\AGame".into()) },
    )]);
    let plan = plan_sizes(&[steam_game, steam_entry, shared_a, shared_b, alone, located, declared], &steam, &[]);

    assert_eq!(plan.direct.get("sg"), Some(&777));
    let assigned: HashMap<&str, &str> = plan.assign.iter().map(|(i, f)| (i.as_str(), f.as_str())).collect();
    assert_eq!(assigned.get("al"), Some(&r"C:\Program Files\Alone"));
    assert_eq!(assigned.get("lo"), Some(&r"C:\Program Files\Located"));
    assert!(
        !assigned.contains_key("ua") && !assigned.contains_key("ub"),
        "a shared folder is a launcher's, not theirs"
    );
    assert!(!assigned.contains_key("de"), "a declared size is never replaced");
    // Steam's own entry is measured but leaves every game's folder out.
    assert_eq!(assigned.get("steam"), Some(&r"C:\Games\Steam"));
    let job = plan.jobs.iter().find(|j| j.folder == r"C:\Games\Steam").unwrap();
    assert_eq!(job.nested, [r"C:\Games\Steam\steamapps\common\AGame"]);
    assert_eq!(job.exclusions, r"c:\games\steam\steamapps\common\agame");
}

#[test]
fn a_launcher_folder_is_the_games_own_even_when_the_uninstaller_is_shared() {
    let ubi = LauncherApp {
        name: Some("Rainbow".into()),
        display_name: Some("Rainbow".into()),
        install_location: r"C:\GOG\Games\Rainbow".into(),
        size_bytes: None,
        version: None,
    };
    let a = program("ra", "Rainbow", Some(r#""C:\Ubisoft\Launcher\uninstall.exe""#), None);
    let b = program("rb", "Other", Some(r#""C:\Ubisoft\Launcher\uninstall.exe""#), None);
    let plan = plan_sizes(&[a, b], &HashMap::new(), &[ubi]);
    assert_eq!(plan.assign, [("ra".to_owned(), r"C:\GOG\Games\Rainbow".to_owned())]);
}

#[test]
fn a_manifest_with_an_empty_installdir_has_no_folder() {
    // 3.x: `installdir ? path.join(...) : null`. Joined, an empty one would
    // name `steamapps\common\` itself, every game's parent.
    let root = std::env::temp_dir().join(format!("prune-steam-empty-{}", std::process::id()));
    let steamapps = root.join("steamapps");
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&steamapps).unwrap();
    let queued = "\"AppState\"\n{\n\t\"appid\"\t\t\"10\"\n\t\"name\"\t\t\"Queued\"\n\t\"installdir\"\t\t\"\"\n}";
    std::fs::write(steamapps.join("appmanifest_10.acf"), queued).unwrap();
    std::fs::write(steamapps.join("appmanifest_230410.acf"), ACF).unwrap();
    let apps = read_steam_apps(root.to_str());
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(apps["10"].path, None, "{:?}", apps["10"]);
    let named = apps["230410"].path.as_deref().unwrap();
    assert!(named.ends_with(r"steamapps\common\Warframe"), "{named}");
}
