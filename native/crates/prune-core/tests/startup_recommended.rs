//! Which startup programs Prune is confident are safe to turn off. The list is
//! short on purpose: everything it does not know stays on.
use prune_core::startup::model::{Item, Source};
use prune_core::startup::recommended::{Why, why};

fn item(path: &str, publisher: &str, args: &str) -> Item {
    Item {
        executable: Some(path.into()),
        command: format!("\"{path}\" {args}"),
        publisher: Some(publisher.into()).filter(|p: &String| !p.is_empty()),
        source: Source::Registry,
        exists: Some(true),
        enabled: true,
        ..Item::default()
    }
}

#[test]
fn chat_apps_game_launchers_and_music_are_known() {
    for (path, publisher, expected) in [
        (r"C:\Users\A\AppData\Local\Discord\app-1.0.1\Discord.exe", "Discord Inc.", Why::Chat),
        (r"C:\Users\A\AppData\Roaming\Telegram Desktop\Telegram.exe", "Telegram FZ-LLC", Why::Chat),
        (r"C:\Users\A\AppData\Local\Viber\Viber.exe", "Viber Media S.a r.l.", Why::Chat),
        (r"C:\Users\A\AppData\Local\slack\slack.exe", "Slack Technologies Inc.", Why::Chat),
        (r"C:\Program Files (x86)\Steam\steam.exe", "Valve Corporation", Why::Games),
        (r"C:\P\Epic Games\EpicGamesLauncher.exe", "Epic Games, Inc.", Why::Games),
        (r"C:\Riot Games\Riot Client\RiotClientServices.exe", "Riot Games, Inc.", Why::Games),
        (r"C:\P\Ubisoft\UbisoftConnect.exe", "Ubisoft", Why::Games),
        (r"C:\P\EA Desktop\EADesktop.exe", "Electronic Arts", Why::Games),
        (r"C:\P\GOG Galaxy\GalaxyClient.exe", "GOG.com", Why::Games),
        (r"C:\P\Battle.net\Battle.net.exe", "Blizzard Entertainment", Why::Games),
        (r"C:\U\Roblox\RobloxPlayerBeta.exe", "Roblox Corporation", Why::Games),
        (r"C:\Users\A\AppData\Roaming\Spotify\Spotify.exe", "Spotify Ltd", Why::Music),
    ] {
        assert_eq!(why(&item(path, publisher, "")), Some(expected), "{path}");
    }
}

/// Discord and Slack start through their installer's `Update.exe`, which says it
/// is GitHub's; what it starts is in its arguments.
#[test]
fn an_app_that_starts_through_its_updater_is_still_known() {
    let discord = item(r"C:\Users\A\AppData\Local\Discord\Update.exe", "GitHub", "--processStart Discord.exe");
    assert_eq!(why(&discord), Some(Why::Chat));
    let elsewhere = item(r"C:\Users\A\AppData\Local\Thing\Update.exe", "GitHub", "--processStart Discord.exe");
    assert_eq!(why(&elsewhere), None, "another program's updater");
    let other = item(r"C:\Users\A\AppData\Local\Discord\Update.exe", "GitHub", "--processStart Other.exe");
    assert_eq!(why(&other), None);
}

#[test]
fn windows_security_drivers_updaters_and_strangers_are_never_suggested() {
    for (path, publisher) in [
        (r"C:\Windows\System32\SecurityHealthSystray.exe", "Microsoft Corporation"),
        (r"C:\P\Microsoft\Edge\msedge.exe", "Microsoft Corporation"),
        (r"C:\Windows\System32\RtkAudUService64.exe", "Realtek Semiconductor"),
        (r"C:\P\Riot Vanguard\vgtray.exe", "Riot Games, Inc."),
        (r"C:\P\Common Files\Java\jusched.exe", "Oracle Corporation"),
        (r"C:\P\iTunes\iTunesHelper.exe", "Apple Inc."),
        (r"C:\P\Dropbox\Dropbox.exe", "Dropbox, Inc."),
        (r"C:\P\KeePassXC\KeePassXC.exe", "KeePassXC Team"),
        (r"C:\P\NVIDIA\NVIDIA Broadcast.exe", "NVIDIA"),
        (r"C:\P\Who\knows.exe", ""),
    ] {
        assert_eq!(why(&item(path, publisher, "")), None, "{path}");
    }
}

/// A file that only borrows the name is not the program.
#[test]
fn the_name_alone_is_not_enough() {
    assert_eq!(why(&item(r"C:\temp\steam.exe", "", "")), None);
    assert_eq!(why(&item(r"C:\temp\steam.exe", "Somebody Else", "")), None);
}

#[test]
fn only_what_is_on_there_and_switchable_and_never_a_service_or_a_task() {
    let steam = item(r"C:\P\Steam\steam.exe", "Valve Corporation", "");
    assert_eq!(why(&steam), Some(Why::Games));
    assert_eq!(why(&Item { enabled: false, ..steam.clone() }), None);
    assert_eq!(why(&Item { exists: Some(false), ..steam.clone() }), None);
    assert_eq!(why(&Item { note: Some("cannot"), ..steam.clone() }), None);
    for source in [Source::Service, Source::Task, Source::Appx] {
        assert_eq!(why(&Item { source, ..steam.clone() }), None, "{source:?}");
    }
    assert_eq!(why(&Item { source: Source::Folder, ..steam }), Some(Why::Games));
}
