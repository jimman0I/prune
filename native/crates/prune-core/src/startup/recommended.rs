//! Startup programs Prune is confident are safe to turn off: ones a person opens
//! themselves when they want them, which lose nothing by waiting. The list is
//! short on purpose. Anything not on it stays on, so Windows' own entries,
//! security software, drivers and updaters are never suggested.
use super::model::{Item, Source};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Why {
    Chat,
    Games,
    Music,
}

/// The program's file, the start of the maker's name written in it (both lower
/// case), and what it is.
const KNOWN: [(&str, &str, Why); 13] = [
    ("discord.exe", "discord", Why::Chat),
    ("telegram.exe", "telegram", Why::Chat),
    ("viber.exe", "viber", Why::Chat),
    ("slack.exe", "slack", Why::Chat),
    ("steam.exe", "valve", Why::Games),
    ("epicgameslauncher.exe", "epic games", Why::Games),
    ("riotclientservices.exe", "riot games", Why::Games),
    ("ubisoftconnect.exe", "ubisoft", Why::Games),
    ("eadesktop.exe", "electronic arts", Why::Games),
    ("galaxyclient.exe", "gog", Why::Games),
    ("battle.net.exe", "blizzard", Why::Games),
    ("robloxplayerbeta.exe", "roblox", Why::Games),
    ("spotify.exe", "spotify", Why::Music),
];

/// Apps that start through their installer's `Update.exe`: the folder it is in,
/// and the program it is told to start.
const THROUGH_UPDATER: [(&str, &str); 2] = [("discord", "discord.exe"), ("slack", "slack.exe")];

/// The known program an entry starts, as its file name, lower case.
fn program(item: &Item) -> Option<&'static str> {
    let path = item.executable.as_deref()?.to_lowercase();
    let leaf = path.rsplit(['\\', '/']).next()?;
    let publisher = item.publisher.as_deref().unwrap_or_default().to_lowercase();
    if leaf == "update.exe" {
        let command = item.command.to_lowercase();
        let (_, program) = THROUGH_UPDATER.iter().find(|(folder, program)| {
            path.ends_with(&format!(r"\{folder}\update.exe")) && command.contains(&format!("--processstart {program}"))
        })?;
        // That updater says it is GitHub's, whose tool it is.
        return (publisher.starts_with("github") || publisher.starts_with(program.trim_end_matches(".exe")))
            .then_some(*program);
    }
    KNOWN.iter().find(|(file, maker, _)| *file == leaf && publisher.starts_with(maker)).map(|(file, ..)| *file)
}

/// Why this entry is safe to turn off, or `None`: not known, already off, gone,
/// not switchable here, or a service, task or Store package.
pub fn why(item: &Item) -> Option<Why> {
    let ordinary = matches!(item.source, Source::Registry | Source::Folder);
    if !ordinary || !item.enabled || item.note.is_some() || item.exists == Some(false) {
        return None;
    }
    let program = program(item)?;
    KNOWN.iter().find(|(file, ..)| *file == program).map(|(.., why)| *why)
}
