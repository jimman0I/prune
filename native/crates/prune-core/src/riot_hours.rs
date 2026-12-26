//! Time played in League of Legends and Teamfight Tactics. Riot keeps no total
//! on the PC, so Prune keeps one: each game's log says how long it ran, the
//! count is saved before those logs are cleared, and the figure the person
//! typed from a stats website covers what came before.
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::data_dirs;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Riot {
    League,
    Tft,
}

/// The total the person gave, and when.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Typed {
    pub minutes: u64,
    pub at: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
struct Counted {
    game: Riot,
    seconds: u64,
    /// When it ended, in seconds since 1970.
    at: u64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hours {
    typed: BTreeMap<Riot, Typed>,
    /// By the log folder's name, or the TFT app's own game id.
    games: BTreeMap<String, Counted>,
}

/// Anything shorter never got into the game; anything longer is a log that
/// was copied or left open.
const PLAUSIBLE: std::ops::RangeInclusive<u64> = 60..=4 * 3600;

/// Teamfight Tactics is played on map 22.
const TFT_MAP: &[u8] = b"map22";

/// "The last two weeks".
const RECENT_SECS: u64 = 14 * 86_400;

fn secs(at: io::Result<SystemTime>) -> Option<u64> {
    Some(at.ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs())
}

/// When a folder's files were begun and last written, and the game's own log.
fn span(folder: &Path) -> Option<(u64, u64, Vec<PathBuf>)> {
    let (mut begun, mut ended, mut logs) = (u64::MAX, 0, Vec::new());
    for entry in std::fs::read_dir(folder).ok()?.flatten() {
        let Ok(about) = entry.metadata() else { continue };
        let (true, Some(made), Some(written)) = (about.is_file(), secs(about.created()), secs(about.modified())) else {
            continue;
        };
        (begun, ended) = (begun.min(made), ended.max(written));
        if entry.file_name().to_string_lossy().ends_with("_r3dlog.txt") {
            logs.push(entry.path());
        }
    }
    (ended >= begun).then_some((begun, ended, logs))
}

fn on_tft_map(log: &Path) -> bool {
    std::fs::read(log).is_ok_and(|bytes| bytes.windows(TFT_MAP.len()).any(|w| w.eq_ignore_ascii_case(TFT_MAP)))
}

#[derive(Deserialize)]
struct LastGame {
    #[serde(rename = "gameId")]
    id: u64,
    #[serde(rename = "statsBlock")]
    stats: Stats,
}

#[derive(Deserialize)]
struct Stats {
    #[serde(rename = "gameLengthSeconds")]
    seconds: u64,
}

impl Hours {
    /// Counts every game that still has a log under `game_logs`. A game seen
    /// before changes only if it has grown, as one still running does.
    pub fn count_logs(&mut self, game_logs: &Path) -> bool {
        let mut changed = false;
        for folder in std::fs::read_dir(game_logs).into_iter().flatten().flatten() {
            let Some((begun, ended, logs)) = span(&folder.path()) else { continue };
            let (seconds, name) = (ended - begun, folder.file_name().to_string_lossy().into_owned());
            if !PLAUSIBLE.contains(&seconds) || self.games.get(&name).is_some_and(|g| g.seconds >= seconds) {
                continue;
            }
            let game = if logs.iter().any(|log| on_tft_map(log)) { Riot::Tft } else { Riot::League };
            self.games.insert(name, Counted { game, seconds, at: ended });
            changed = true;
        }
        changed
    }

    /// The separate TFT app records the length of the last game it ran.
    pub fn count_tft_app(&mut self, stats: &Path) -> bool {
        let Some(at) = secs(stats.metadata().and_then(|m| m.modified())) else { return false };
        let Ok(text) = std::fs::read_to_string(stats) else { return false };
        let Ok(last) = serde_json::from_str::<LastGame>(text.trim_start_matches('\u{feff}')) else { return false };
        let name = format!("tft-app-{}", last.id);
        let seconds = last.stats.seconds;
        if !PLAUSIBLE.contains(&seconds) || self.games.contains_key(&name) {
            return false;
        }
        self.games.insert(name, Counted { game: Riot::Tft, seconds, at });
        true
    }

    pub fn type_in(&mut self, game: Riot, minutes: u64, now: u64) {
        self.typed.insert(game, Typed { minutes, at: now });
    }

    pub fn typed(&self, game: Riot) -> Option<Typed> {
        self.typed.get(&game).copied()
    }

    fn of(&self, game: Riot) -> impl Iterator<Item = &Counted> {
        self.games.values().filter(move |g| g.game == game)
    }

    /// The games counted on top of the typed figure (all of them without one),
    /// and their seconds.
    pub fn counted(&self, game: Riot) -> (usize, u64) {
        let after = self.typed(game).map_or(0, |t| t.at);
        self.of(game).filter(|g| g.at > after).fold((0, 0), |(n, total), g| (n + 1, total + g.seconds))
    }

    /// All the time played that is known of.
    pub fn minutes(&self, game: Riot) -> Option<u64> {
        let typed = self.typed(game).map(|t| t.minutes);
        let (games, seconds) = self.counted(game);
        (typed.is_some() || games > 0).then(|| typed.unwrap_or(0) + seconds / 60)
    }

    pub fn recent(&self, game: Riot, now: u64) -> Option<u64> {
        let since = now.saturating_sub(RECENT_SECS);
        let seconds: Vec<u64> = self.of(game).filter(|g| g.at > since).map(|g| g.seconds).collect();
        (!seconds.is_empty()).then(|| seconds.iter().sum::<u64>() / 60)
    }

    pub fn last(&self, game: Riot) -> Option<u64> {
        self.of(game).map(|g| g.at).max()
    }
}

/// Which of the two a program's uninstall command removes.
pub fn of_command(uninstall: &str) -> Option<Riot> {
    let command = uninstall.to_ascii_lowercase();
    let product = command.split("--uninstall-product=").nth(1)?.split_whitespace().next()?;
    match product {
        "league_of_legends" => Some(Riot::League),
        "teamfighttactics" => Some(Riot::Tft),
        _ => None,
    }
}

/// `UNREVO_RIOT_HOURS_PATH`, else `%APPDATA%\Prune\riot-hours.json`.
pub fn file() -> PathBuf {
    std::env::var_os("UNREVO_RIOT_HOURS_PATH")
        .filter(|v| !v.is_empty())
        .map_or_else(|| data_dirs::app_data().join("riot-hours.json"), PathBuf::from)
}

pub fn load(file: &Path) -> Hours {
    std::fs::read(file).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

/// Written beside and moved into place: a total typed once is not to be lost.
pub fn save(file: &Path, hours: &Hours) -> io::Result<()> {
    if let Some(folder) = file.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let beside = file.with_extension("json.new");
    std::fs::write(&beside, serde_json::to_vec_pretty(hours).map_err(io::Error::other)?)?;
    std::fs::rename(beside, file)
}

/// The TFT app's record of its last game, in this account.
fn tft_app_stats() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")?;
    Some(Path::new(&local).join(r"TFT\Saved\Logs\TFTEoGStats.json"))
}

/// One change of the record at a time: a count that started before a total
/// was typed must not save over it.
static RECORD: Mutex<()> = Mutex::new(());

/// Keeps the total the person typed.
pub fn enter(game: Riot, minutes: u64) -> io::Result<Hours> {
    let _one = RECORD.lock().unwrap_or_else(|p| p.into_inner());
    let file = file();
    let mut hours = load(&file);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    hours.type_in(game, minutes, now);
    save(&file, &hours)?;
    Ok(hours)
}

/// Counts what is new in League's `Logs` folders and saves the record.
pub fn count(logs: &[PathBuf], tft_app: bool) -> Hours {
    let _one = RECORD.lock().unwrap_or_else(|p| p.into_inner());
    let file = file();
    let mut hours = load(&file);
    let mut changed = false;
    for folder in logs {
        changed |= hours.count_logs(&folder.join("GameLogs"));
    }
    if let Some(stats) = tft_app_stats().filter(|_| tft_app) {
        changed |= hours.count_tft_app(&stats);
    }
    if changed {
        // Not saved is counted again next time, from the same logs.
        let _ = save(&file, &hours);
    }
    hours
}
