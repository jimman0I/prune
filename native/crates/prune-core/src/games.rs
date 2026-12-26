//! The Games shelf: every game the launchers on this PC have installed, what
//! Steam says was played, and the entry in the program list that removes each
//! one. Read-only: removing a game is the program list's own uninstall.
//!
//! Steam, Epic and GOG keep records of their own. Ubisoft, Riot, Battle.net
//! and EA games are known by the uninstall command they register. Only Steam
//! keeps a total of the time played, so only its games show one.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::programs::launchers::{
    LauncherApp, match_launcher_app, parse_steam_app_id, read_epic_apps, read_gog_apps, read_steam_apps,
};
use crate::programs::model::Program;
use crate::riot_hours::{self, Hours, Riot};

/// Not played for this long is worth a second look: half a year.
pub const LEFT_ALONE_DAYS: u64 = 182;

/// What Steam installs for itself, listed beside the games.
const NOT_GAMES: [&str; 1] = ["228980"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Launcher {
    Steam,
    Epic,
    Gog,
    Ubisoft,
    Riot,
    BattleNet,
    Ea,
}

impl Launcher {
    /// The launcher's own name, the same in every language.
    pub fn name(self) -> &'static str {
        match self {
            Launcher::Steam => "Steam",
            Launcher::Epic => "Epic Games",
            Launcher::Gog => "GOG",
            Launcher::Ubisoft => "Ubisoft Connect",
            Launcher::Riot => "Riot",
            Launcher::BattleNet => "Battle.net",
            Launcher::Ea => "EA",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    pub launcher: Launcher,
    /// The launcher's own id for it, or the program entry's.
    pub id: String,
    pub name: String,
    pub folder: Option<String>,
    pub size: Option<u64>,
    /// All the time played, where the launcher keeps it.
    pub minutes: Option<u64>,
    /// Played in the two weeks before the launcher last counted, so only as
    /// fresh as `last_played`.
    pub recent: Option<u64>,
    /// Seconds since 1970.
    pub last_played: Option<u64>,
    /// The program entry that uninstalls it.
    pub program: Option<String>,
    /// League or TFT, whose time Prune records itself.
    pub riot: Option<Riot>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Played {
    pub minutes: u64,
    pub recent: Option<u64>,
    pub last: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Order {
    #[default]
    Size,
    LongestAgo,
    MostPlayed,
}

/// One piece of Valve's KeyValues text.
enum Token {
    Text(String),
    Open,
    Close,
}

fn tokens(text: &str) -> impl Iterator<Item = Token> + '_ {
    let mut chars = text.chars();
    std::iter::from_fn(move || {
        loop {
            match chars.next()? {
                '{' => return Some(Token::Open),
                '}' => return Some(Token::Close),
                '"' => {
                    let mut out = String::new();
                    while let Some(c) = chars.next() {
                        match c {
                            '"' => break,
                            '\\' => out.extend(chars.next()),
                            c => out.push(c),
                        }
                    }
                    return Some(Token::Text(out));
                }
                _ => {}
            }
        }
    })
}

/// The time each app was played, by app id, from an account's
/// `localconfig.vdf`. An app with no total is left out.
pub fn parse_playtime(text: &str) -> HashMap<String, Played> {
    const APPS: [&str; 5] = ["userlocalconfigstore", "software", "valve", "steam", "apps"];
    // Total, last two weeks, last played.
    let mut read: HashMap<String, [Option<u64>; 3]> = HashMap::new();
    let mut inside: Vec<String> = Vec::new();
    let mut key: Option<String> = None;
    for token in tokens(text) {
        match token {
            Token::Open => inside.push(key.take().unwrap_or_default().to_ascii_lowercase()),
            Token::Close => {
                inside.pop();
                key = None;
            }
            Token::Text(value) => {
                let Some(name) = key.take() else {
                    key = Some(value);
                    continue;
                };
                // Only what stands directly in one app's own section.
                if inside.len() != APPS.len() + 1 || inside[..APPS.len()] != APPS {
                    continue;
                }
                let entry = read.entry(inside[APPS.len()].clone()).or_default();
                if name.eq_ignore_ascii_case("Playtime") {
                    entry[0] = value.parse().ok();
                } else if name.eq_ignore_ascii_case("Playtime2wks") {
                    entry[1] = value.parse().ok();
                } else if name.eq_ignore_ascii_case("LastPlayed") {
                    entry[2] = value.parse().ok().filter(|at| *at > 0);
                }
            }
        }
    }
    let played = |[minutes, recent, last]: [Option<u64>; 3]| Some(Played { minutes: minutes?, recent, last });
    read.into_iter().filter_map(|(id, read)| Some((id, played(read)?))).collect()
}

/// What every account on this PC played, added up.
fn steam_playtime(root: &str) -> HashMap<String, Played> {
    let mut all: HashMap<String, Played> = HashMap::new();
    let Ok(accounts) = std::fs::read_dir(Path::new(root).join("userdata")) else { return all };
    for account in accounts.flatten() {
        let config = account.path().join("config").join("localconfig.vdf");
        let Ok(bytes) = std::fs::read(config) else { continue };
        for (id, played) in parse_playtime(&String::from_utf8_lossy(&bytes)) {
            let entry = all.entry(id).or_insert(Played { minutes: 0, recent: None, last: None });
            entry.minutes += played.minutes;
            if let Some(recent) = played.recent {
                *entry.recent.get_or_insert(0) += recent;
            }
            entry.last = entry.last.max(played.last);
        }
    }
    all
}

/// Every game in every Steam library.
pub fn steam_games(root: &str) -> Vec<Game> {
    let played = steam_playtime(root);
    let mut games: Vec<Game> = read_steam_apps(Some(root))
        .into_iter()
        .filter(|(id, _)| !NOT_GAMES.contains(&id.as_str()))
        .filter_map(|(id, app)| {
            let time = played.get(&id);
            Some(Game {
                launcher: Launcher::Steam,
                name: app.name.filter(|n| !n.is_empty())?,
                folder: app.path,
                size: app.size_bytes,
                minutes: time.map(|t| t.minutes),
                recent: time.and_then(|t| t.recent),
                last_played: time.and_then(|t| t.last),
                program: None,
                riot: None,
                id,
            })
        })
        .collect();
    games.sort_by(|a, b| a.id.cmp(&b.id));
    games
}

/// Epic's or GOG's records as games.
pub fn from_launcher(launcher: Launcher, apps: Vec<LauncherApp>) -> Vec<Game> {
    apps.into_iter()
        .filter_map(|app| {
            let name = app.display_name.or(app.name)?;
            Some(Game {
                launcher,
                id: app.install_location.clone(),
                name,
                folder: Some(app.install_location),
                size: app.size_bytes,
                minutes: None,
                recent: None,
                last_played: None,
                program: None,
                riot: None,
            })
        })
        .collect()
}

/// The launcher a program's own uninstall command names.
fn marked(program: &Program) -> Option<Launcher> {
    let command = program.uninstall_string.as_deref()?.to_ascii_lowercase();
    let marks = [
        ("uplay://uninstall/", Launcher::Ubisoft),
        ("--uninstall-product=", Launcher::Riot),
        ("blizzard uninstaller.exe", Launcher::BattleNet),
        (r"\eainstaller\", Launcher::Ea),
    ];
    marks.into_iter().find(|(mark, _)| command.contains(mark)).map(|(_, launcher)| launcher)
}

/// The entry that removes `game`: Steam's by the app id in its command,
/// another launcher's by its folder or its exact name.
fn entry_of<'a>(game: &Game, programs: &'a [Program]) -> Option<&'a Program> {
    if game.launcher == Launcher::Steam {
        let id = Some(game.id.as_str());
        return programs.iter().find(|p| p.uninstall_string.as_deref().and_then(parse_steam_app_id).as_deref() == id);
    }
    let record = [LauncherApp {
        name: Some(game.name.clone()),
        display_name: None,
        install_location: game.folder.clone().unwrap_or_default(),
        size_bytes: None,
        version: None,
    }];
    programs.iter().find(|p| match_launcher_app(p, &record).is_some())
}

/// `found` matched to the program list, with the games only that list knows.
pub fn shelve(found: &[Game], programs: &[Program]) -> Vec<Game> {
    let mut shelf: Vec<Game> = found.to_vec();
    for game in &mut shelf {
        if let Some(program) = entry_of(game, programs) {
            game.program = Some(program.id.clone());
            game.size = game.size.or(program.size_bytes);
        }
    }
    for program in programs {
        let Some(launcher) = marked(program) else { continue };
        if shelf.iter().any(|g| g.program.as_deref() == Some(program.id.as_str())) {
            continue;
        }
        shelf.push(Game {
            launcher,
            id: program.id.clone(),
            name: program.name.clone(),
            folder: program.install_location.clone(),
            size: program.size_bytes,
            minutes: None,
            recent: None,
            last_played: None,
            program: Some(program.id.clone()),
            riot: program.uninstall_string.as_deref().and_then(riot_hours::of_command),
        });
    }
    shelf
}

/// Fills League's and TFT's time in from Prune's own record.
pub fn add_hours(games: &mut [Game], hours: &Hours, now_secs: u64) {
    for game in games {
        let Some(riot) = game.riot else { continue };
        game.minutes = hours.minutes(riot);
        game.recent = hours.recent(riot, now_secs);
        game.last_played = hours.last(riot);
    }
}

/// What the launchers on this PC have installed; [`shelve`] matches it to the
/// program list. `steam` is Steam's own folder.
pub fn installed(steam: Option<&str>) -> Vec<Game> {
    let mut found = steam.map(steam_games).unwrap_or_default();
    found.extend(from_launcher(Launcher::Epic, read_epic_apps()));
    found.extend(from_launcher(Launcher::Gog, read_gog_apps()));
    found
}

/// Unknown values go last, whichever way the rest run; ties go by name.
pub fn sort(games: &mut [Game], order: Order) {
    games.sort_by(|a, b| {
        let by = match order {
            Order::Size => (a.size.is_none(), b.size).cmp(&(b.size.is_none(), a.size)),
            Order::LongestAgo => {
                (a.last_played.is_none(), a.last_played).cmp(&(b.last_played.is_none(), b.last_played))
            }
            Order::MostPlayed => (a.minutes.is_none(), b.minutes).cmp(&(b.minutes.is_none(), a.minutes)),
        };
        by.then_with(|| a.name.to_lowercase().cmp(&b.name.to_lowercase()))
    });
}

/// Games known not to have been played for half a year, biggest first.
pub fn left_alone(games: &[Game], now_secs: u64) -> Vec<&Game> {
    let limit = now_secs.saturating_sub(LEFT_ALONE_DAYS * 86_400);
    let mut left: Vec<&Game> = games.iter().filter(|g| g.last_played.is_some_and(|at| at < limit)).collect();
    left.sort_by_key(|g| std::cmp::Reverse(g.size.unwrap_or(0)));
    left
}

/// The `most` played games, most first, and the minutes of all the others.
pub fn shares(games: &[Game], most: usize) -> (Vec<(&str, u64)>, u64) {
    let mut played: Vec<(&str, u64)> =
        games.iter().filter_map(|g| Some((g.name.as_str(), g.minutes.filter(|m| *m > 0)?))).collect();
    played.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0)));
    let others = played.iter().skip(most).map(|p| p.1).sum();
    played.truncate(most);
    (played, others)
}

/// The portrait art Steam keeps on this PC for a game in its library: nothing
/// is fetched. Where it keeps it has changed over the years.
pub fn poster(steam: &str, id: &str) -> Option<PathBuf> {
    // An app id is digits: anything else could name a file elsewhere.
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    const NAMES: [&str; 2] = ["library_600x900.jpg", "library_capsule.jpg"];
    let art = Path::new(steam).join("appcache").join("librarycache");
    let own = art.join(id);
    let inside = std::fs::read_dir(&own).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.is_dir());
    let flat = art.join(format!("{id}_library_600x900.jpg"));
    std::iter::once(own.clone())
        .chain(inside)
        .flat_map(|folder| NAMES.map(|name| folder.join(name)))
        .chain([flat])
        .find(|p| p.is_file())
}
