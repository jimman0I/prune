//! The apps the Installer shows before anything is searched for: well-known
//! ones, by the ids winget's own index has for them. Only the id is ever given
//! to winget; the name is what the person reads.
use crate::winget::{Package, Source};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Browsers,
    Chat,
    Media,
    Games,
    Tools,
    Documents,
    Development,
}

impl Category {
    pub const ALL: [Category; 7] = [
        Category::Browsers,
        Category::Chat,
        Category::Media,
        Category::Games,
        Category::Tools,
        Category::Documents,
        Category::Development,
    ];

    /// Its name in the catalog.
    pub fn key(self) -> &'static str {
        match self {
            Category::Browsers => "installer.browsers",
            Category::Chat => "installer.chat",
            Category::Media => "installer.media",
            Category::Games => "installer.games",
            Category::Tools => "installer.tools",
            Category::Documents => "installer.documents",
            Category::Development => "installer.development",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct App {
    pub category: Category,
    pub name: &'static str,
    pub id: &'static str,
}

impl App {
    pub fn package(&self) -> Package {
        Package { id: self.id.into(), name: self.name.into(), version: String::new(), source: Source::Winget }
    }
}

const fn app(category: Category, name: &'static str, id: &'static str) -> App {
    App { category, name, id }
}

use Category::*;

pub const APPS: &[App] = &[
    app(Browsers, "Brave", "Brave.Brave"),
    app(Browsers, "Chrome", "Google.Chrome"),
    app(Browsers, "Firefox", "Mozilla.Firefox"),
    app(Browsers, "Opera", "Opera.Opera"),
    app(Browsers, "Vivaldi", "Vivaldi.Vivaldi"),
    app(Browsers, "LibreWolf", "LibreWolf.LibreWolf"),
    app(Chat, "Discord", "Discord.Discord"),
    app(Chat, "Zoom", "Zoom.Zoom"),
    app(Chat, "Telegram", "Telegram.TelegramDesktop"),
    app(Chat, "Viber", "Rakuten.Viber"),
    app(Chat, "Signal", "OpenWhisperSystems.Signal"),
    app(Chat, "Teams", "Microsoft.Teams"),
    app(Media, "VLC", "VideoLAN.VLC"),
    app(Media, "Spotify", "Spotify.Spotify"),
    app(Media, "OBS Studio", "OBSProject.OBSStudio"),
    app(Media, "GIMP", "GIMP.GIMP.3"),
    app(Media, "Audacity", "Audacity.Audacity"),
    app(Media, "HandBrake", "HandBrake.HandBrake"),
    app(Games, "Steam", "Valve.Steam"),
    app(Games, "Epic Games Launcher", "EpicGames.EpicGamesLauncher"),
    app(Games, "GOG Galaxy", "GOG.Galaxy"),
    app(Games, "Ubisoft Connect", "Ubisoft.Connect"),
    app(Games, "EA app", "ElectronicArts.EADesktop"),
    app(Games, "Playnite", "Playnite.Playnite"),
    app(Tools, "7-Zip", "7zip.7zip"),
    app(Tools, "WinRAR", "RARLab.WinRAR"),
    app(Tools, "Everything", "voidtools.Everything"),
    app(Tools, "PowerToys", "Microsoft.PowerToys"),
    app(Tools, "ShareX", "ShareX.ShareX"),
    app(Tools, "KeePassXC", "KeePassXCTeam.KeePassXC"),
    app(Tools, "qBittorrent", "qBittorrent.qBittorrent"),
    app(Tools, "Rufus", "Rufus.Rufus"),
    app(Documents, "LibreOffice", "TheDocumentFoundation.LibreOffice"),
    app(Documents, "SumatraPDF", "SumatraPDF.SumatraPDF"),
    app(Documents, "Obsidian", "Obsidian.Obsidian"),
    app(Documents, "Notepad++", "Notepad++.Notepad++"),
    app(Documents, "Acrobat Reader", "Adobe.Acrobat.Reader.64-bit"),
    app(Development, "Visual Studio Code", "Microsoft.VisualStudioCode"),
    app(Development, "Git", "Git.Git"),
    app(Development, "Python 3.13", "Python.Python.3.13"),
    app(Development, "Node.js LTS", "OpenJS.NodeJS.LTS"),
    app(Development, "Windows Terminal", "Microsoft.WindowsTerminal"),
];
