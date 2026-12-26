//! The Games shelf: what the launchers say is installed, what Steam says was
//! played, and which entry in the program list each game is. Files are made up
//! in a temporary folder.
use prune_core::games::{self, Game, Launcher, Order};
use prune_core::programs::launchers::LauncherApp;
use prune_core::programs::model::Program;

/// The shape of Steam's `localconfig.vdf`, with made-up numbers.
const CONFIG: &str = "\"UserLocalConfigStore\"\n{\n\t\"Software\"\n\t{\n\t\t\"Valve\"\n\t\t{\n\t\t\t\"Steam\"\n\t\t\t{\n\t\t\t\t\"apps\"\n\t\t\t\t{\n\t\t\t\t\t\"10\"\n\t\t\t\t\t{\n\t\t\t\t\t\t\"LastPlayed\"\t\t\"1700000000\"\n\t\t\t\t\t\t\"cloud\"\n\t\t\t\t\t\t{\n\t\t\t\t\t\t\t\"Playtime\"\t\t\"999999\"\n\t\t\t\t\t\t}\n\t\t\t\t\t\t\"Playtime\"\t\t\"600\"\n\t\t\t\t\t\t\"Playtime2wks\"\t\t\"45\"\n\t\t\t\t\t}\n\t\t\t\t\t\"20\"\n\t\t\t\t\t{\n\t\t\t\t\t\t\"name\"\t\t\"a \\\"quoted\\\" {brace}\"\n\t\t\t\t\t}\n\t\t\t\t}\n\t\t\t}\n\t\t}\n\t}\n}\n";

#[test]
fn play_time_is_read_from_the_apps_own_section_only() {
    let read = games::parse_playtime(CONFIG);
    assert_eq!(read.get("10"), Some(&games::Played { minutes: 600, recent: Some(45), last: Some(1_700_000_000) }));
    assert_eq!(read.get("20"), None, "no total is not a total of nothing");
}

fn manifest(id: &str, name: &str, dir: &str, size: u64) -> String {
    format!(
        "\"AppState\"\n{{\n\t\"appid\"\t\"{id}\"\n\t\"name\"\t\"{name}\"\n\t\"installdir\"\t\"{dir}\"\n\t\"SizeOnDisk\"\t\"{size}\"\n}}\n"
    )
}

#[test]
fn steams_games_carry_what_every_account_here_played() {
    let root = std::env::temp_dir().join(format!("prune-games-{}", std::process::id()));
    let apps = root.join("steamapps");
    std::fs::create_dir_all(&apps).unwrap();
    std::fs::write(apps.join("appmanifest_10.acf"), manifest("10", "Sample Quest", "Quest", 5000)).unwrap();
    std::fs::write(
        apps.join("appmanifest_228980.acf"),
        manifest("228980", "Steamworks Common Redistributables", "Redist", 7),
    )
    .unwrap();
    for (account, config) in
        [("1", CONFIG.to_owned()), ("2", CONFIG.replace("600", "60").replace("1700000000", "1800000000"))]
    {
        let dir = root.join("userdata").join(account).join("config");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("localconfig.vdf"), config).unwrap();
    }
    let found = games::steam_games(root.to_str().unwrap());
    std::fs::remove_dir_all(&root).unwrap();
    assert_eq!(found.len(), 1, "what Steam installs for itself is not a game: {found:?}");
    let game = &found[0];
    assert_eq!((game.name.as_str(), game.id.as_str(), game.size), ("Sample Quest", "10", Some(5000)));
    assert_eq!((game.minutes, game.last_played), (Some(660), Some(1_800_000_000)));
    assert_eq!(game.recent, Some(90), "both accounts' last two weeks");
    assert!(game.folder.as_deref().is_some_and(|f| f.ends_with("Quest")));
}

fn program(id: &str, name: &str, location: &str, uninstall: &str) -> Program {
    Program {
        id: id.into(),
        name: name.into(),
        install_location: (!location.is_empty()).then(|| location.into()),
        uninstall_string: (!uninstall.is_empty()).then(|| uninstall.into()),
        size_bytes: Some(1000),
        ..Program::default()
    }
}

fn game(launcher: Launcher, id: &str, name: &str, folder: &str, size: Option<u64>) -> Game {
    Game {
        launcher,
        id: id.into(),
        name: name.into(),
        folder: Some(folder.into()),
        size,
        minutes: None,
        recent: None,
        last_played: None,
        program: None,
        riot: None,
    }
}

#[test]
fn each_game_is_matched_to_the_entry_that_removes_it() {
    let found = vec![
        game(Launcher::Steam, "10", "Sample Quest", r"D:\Steam\steamapps\common\Quest", Some(5000)),
        game(Launcher::Gog, "7", "Sample Tale", r"D:\GOG\Tale", None),
        game(Launcher::Epic, "x", "Sample Racer", r"D:\Epic\Racer", Some(9000)),
    ];
    let programs = [
        program("a", "Sample Quest", "", "\"C:\\Steam\\steam.exe\" steam://uninstall/10"),
        program("b", "Sample Tale", r"D:\GOG\Tale\", "unins000.exe"),
        program("u", "Sample Siege", r"D:\Ubi\Siege", "\"C:\\Ubi\\upc.exe\" uplay://uninstall/5"),
    ];
    let shelf = games::shelve(&found, &programs);
    let by = |name: &str| shelf.iter().find(|g| g.name == name).unwrap_or_else(|| panic!("no {name}"));
    assert_eq!(by("Sample Quest").program.as_deref(), Some("a"));
    assert_eq!((by("Sample Tale").program.as_deref(), by("Sample Tale").size), (Some("b"), Some(1000)));
    assert_eq!(by("Sample Racer").program, None, "no entry, so no Uninstall");
    assert_eq!((by("Sample Siege").launcher, by("Sample Siege").program.as_deref()), (Launcher::Ubisoft, Some("u")));
}

#[test]
fn riot_battle_net_and_ea_games_are_known_by_their_uninstall_command() {
    let programs = [
        program("r", "Sample Arena", "", r#""C:\Riot\RiotClientServices.exe" --uninstall-product=arena"#),
        program("b", "Sample Realm", "", r#""C:\ProgramData\Battle.net\Agent\Blizzard Uninstaller.exe" --uid=x"#),
        program(
            "e",
            "Sample Pitch",
            "",
            r#""C:\Program Files\Common Files\EAInstaller\Pitch\Cleanup.exe" uninstall_game"#,
        ),
        program("n", "Sample Editor", r"C:\Apps\Editor", "unins000.exe"),
    ];
    let shelf = games::shelve(&[], &programs);
    let found: Vec<_> = shelf.iter().map(|g| (g.program.as_deref(), g.launcher)).collect();
    assert_eq!(found, [(Some("r"), Launcher::Riot), (Some("b"), Launcher::BattleNet), (Some("e"), Launcher::Ea)]);
}

#[test]
fn epic_and_gog_records_become_games() {
    let app = |name: &str| LauncherApp {
        name: Some(name.into()),
        display_name: Some(name.into()),
        install_location: format!(r"D:\{name}"),
        size_bytes: Some(3),
        version: None,
    };
    let found = games::from_launcher(Launcher::Epic, vec![app("Sample Racer")]);
    assert_eq!((found[0].name.as_str(), found[0].size, found[0].launcher), ("Sample Racer", Some(3), Launcher::Epic));
}

#[test]
fn the_shelf_is_ordered_as_asked_with_the_unknown_last() {
    let mut list = vec![
        game(Launcher::Steam, "1", "Small", "a", Some(1)),
        game(Launcher::Steam, "2", "Big", "b", Some(9)),
        game(Launcher::Epic, "3", "Unknown", "c", None),
    ];
    (list[0].minutes, list[0].last_played) = (Some(500), Some(100));
    (list[1].minutes, list[1].last_played) = (Some(5), Some(900));
    let names = |list: &[Game]| list.iter().map(|g| g.name.clone()).collect::<Vec<_>>();
    games::sort(&mut list, Order::Size);
    assert_eq!(names(&list), ["Big", "Small", "Unknown"]);
    games::sort(&mut list, Order::LongestAgo);
    assert_eq!(names(&list), ["Small", "Big", "Unknown"]);
    games::sort(&mut list, Order::MostPlayed);
    assert_eq!(names(&list), ["Small", "Big", "Unknown"]);
}

/// Only what is known to have been left alone for half a year, biggest first.
#[test]
fn only_games_known_to_be_left_alone_are_suggested() {
    const DAY: u64 = 86_400;
    let now = 1_000 * DAY;
    let mut list = vec![
        game(Launcher::Steam, "1", "Old", "a", Some(1)),
        game(Launcher::Steam, "2", "Old and big", "b", Some(9)),
        game(Launcher::Steam, "3", "Recent", "c", Some(99)),
        game(Launcher::Epic, "4", "Unknown", "d", Some(99)),
    ];
    list[0].last_played = Some(now - 200 * DAY);
    list[1].last_played = Some(now - 300 * DAY);
    list[2].last_played = Some(now - 100 * DAY);
    let names: Vec<&str> = games::left_alone(&list, now).iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, ["Old and big", "Old"]);
}

#[test]
fn the_most_played_take_their_share_and_the_rest_are_one() {
    let played = |name: &str, minutes: Option<u64>| {
        let mut game = game(Launcher::Steam, name, name, "f", None);
        game.minutes = minutes;
        game
    };
    let games = [
        played("C", Some(40)),
        played("A", Some(60)),
        played("Unknown", None),
        played("D", Some(30)),
        played("Never", Some(0)),
        played("B", Some(50)),
        played("E", Some(20)),
    ];
    assert_eq!(games::shares(&games, 3), (vec![("A", 60), ("B", 50), ("C", 40)], 50));
    assert_eq!(games::shares(&games[2..3], 3), (Vec::new(), 0));
}

#[test]
fn a_poster_is_found_wherever_steam_keeps_it() {
    let root = std::env::temp_dir().join(format!("PruneTest-{}-posters", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let art = root.join("appcache").join("librarycache");
    for file in ["10/library_600x900.jpg", "20/abc123/library_capsule.jpg", "30_library_600x900.jpg", "40/header.jpg"] {
        let file = file.split('/').fold(art.clone(), |p, part| p.join(part));
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "x").unwrap();
    }
    let found = |id: &str| {
        games::poster(root.to_str().unwrap(), id)
            .map(|p| p.strip_prefix(&art).unwrap().to_string_lossy().replace('\\', "/"))
    };
    assert_eq!(found("10").as_deref(), Some("10/library_600x900.jpg"));
    assert_eq!(found("20").as_deref(), Some("20/abc123/library_capsule.jpg"));
    assert_eq!(found("30").as_deref(), Some("30_library_600x900.jpg"));
    // A wide banner is no poster, and an id is digits and nothing else.
    assert_eq!(found("40"), None);
    assert_eq!(found(r"10\..\10"), None);
    let _ = std::fs::remove_dir_all(&root);
}
