//! The popular apps' own logos, built in. Where they come from and on what
//! terms is in `assets/appicons/LICENSES.txt`, which ships with Prune.
use std::collections::HashMap;
use std::sync::LazyLock;

use iced::widget::svg::Handle;

pub struct Icon {
    pub handle: Handle,
    /// One shape with no colour of its own: it takes the text's.
    pub one_colour: bool,
}

macro_rules! icons {
    ($($id:literal => $file:literal $(, $one:ident)?;)*) => {
        LazyLock::new(|| {
            HashMap::from([$((
                $id,
                Icon {
                    handle: Handle::from_memory(
                        include_bytes!(concat!("../../assets/appicons/", $file, ".svg")).as_slice(),
                    ),
                    one_colour: false $(|| stringify!($one) == "one_colour")?,
                },
            )),*])
        })
    };
}

/// By winget's package id.
static ICONS: LazyLock<HashMap<&str, Icon>> = icons! {
    "Brave.Brave" => "brave";
    "Google.Chrome" => "google-chrome";
    "Mozilla.Firefox" => "firefox";
    "Opera.Opera" => "opera";
    "Vivaldi.Vivaldi" => "vivaldi";
    "LibreWolf.LibreWolf" => "librewolf";
    "Discord.Discord" => "discord";
    "Zoom.Zoom" => "zoom";
    "Telegram.TelegramDesktop" => "telegram";
    "Rakuten.Viber" => "viber";
    "OpenWhisperSystems.Signal" => "signal";
    "Microsoft.Teams" => "microsoft-teams";
    "VideoLAN.VLC" => "vlcmediaplayer", one_colour;
    "Spotify.Spotify" => "spotify";
    "OBSProject.OBSStudio" => "obsstudio", one_colour;
    "GIMP.GIMP.3" => "gimp";
    "Audacity.Audacity" => "audacity";
    "HandBrake.HandBrake" => "handbrake";
    "Valve.Steam" => "steam";
    "EpicGames.EpicGamesLauncher" => "epic-games";
    "GOG.Galaxy" => "gogdotcom", one_colour;
    "Ubisoft.Connect" => "ubisoft", one_colour;
    "ElectronicArts.EADesktop" => "electronic-arts";
    "7zip.7zip" => "7zip";
    "Microsoft.PowerToys" => "microsoft-powertoys";
    "ShareX.ShareX" => "sharex", one_colour;
    "KeePassXCTeam.KeePassXC" => "keepassxc";
    "qBittorrent.qBittorrent" => "qbittorrent";
    "TheDocumentFoundation.LibreOffice" => "libreoffice";
    "Obsidian.Obsidian" => "obsidian";
    "Notepad++.Notepad++" => "notepad-plus-plus";
    "Adobe.Acrobat.Reader.64-bit" => "adobe-acrobat";
    "Microsoft.VisualStudioCode" => "vscode";
    "Git.Git" => "git";
    "Python.Python.3.13" => "python";
    "OpenJS.NodeJS.LTS" => "nodejs";
    "Microsoft.WindowsTerminal" => "windows-terminal";
};

pub fn of(package: &str) -> Option<&'static Icon> {
    ICONS.get(package)
}
