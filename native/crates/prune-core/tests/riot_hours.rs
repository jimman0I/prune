//! League and TFT play time, which Riot keeps no total of on the PC: counted
//! from the game logs before they are cleared, added to what the person typed
//! once. The logs are made up in a temporary folder.
#![cfg(windows)]

use std::fs::{File, FileTimes};
use std::os::windows::fs::FileTimesExt;
use std::path::{Path, PathBuf};
use std::time::{Duration, UNIX_EPOCH};

use prune_core::riot_hours::{self, Hours, Riot};

const DAY: u64 = 86_400;
const NOW: u64 = 1_800_000_000;

struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Temp {
        let dir = std::env::temp_dir().join(format!("prune-riot-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Temp(dir)
    }

    /// A game's log folder: begun at `start`, last written `seconds` later.
    fn game(&self, folder: &str, start: u64, seconds: u64, text: &str) {
        let dir = self.0.join(folder);
        std::fs::create_dir_all(&dir).unwrap();
        written(&dir.join(format!("{folder}_r3dlog.txt")), start, start + seconds, text);
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn written(file: &Path, created: u64, modified: u64, text: &str) {
    std::fs::write(file, text).unwrap();
    let at = |secs| UNIX_EPOCH + Duration::from_secs(secs);
    let times = FileTimes::new().set_created(at(created)).set_modified(at(modified));
    File::options().write(true).open(file).unwrap().set_times(times).unwrap();
}

const RIFT: &str = "000000.000| ALWAYS| loading DATA/Maps/Shipping/Map11.wad\n";
const BOARD: &str = "000000.000| ALWAYS| loading DATA/Maps/Shipping/MAP22.wad\n";

#[test]
fn a_game_lasts_from_its_logs_first_moment_to_its_last() {
    let logs = Temp::new("count");
    logs.game("2026-11-21T17-04-33", NOW - DAY, 1800, RIFT);
    logs.game("2026-11-22T10-00-00", NOW - 100_000, 2400, BOARD);
    // Emptied by an earlier clean, too short, and left open for a day.
    std::fs::create_dir_all(logs.0.join("2026-11-01T00-00-00")).unwrap();
    logs.game("2026-11-23T10-00-00", NOW - 5000, 20, RIFT);
    logs.game("2026-11-24T10-00-00", NOW - 3 * DAY, DAY, RIFT);
    let mut hours = Hours::default();
    assert!(hours.count_logs(&logs.0));
    assert_eq!(hours.minutes(Riot::League), Some(30));
    assert_eq!(hours.minutes(Riot::Tft), Some(40));
    assert_eq!(hours.counted(Riot::League), (1, 1800));
    assert_eq!(hours.last(Riot::Tft), Some(NOW - 100_000 + 2400));
    assert!(!hours.count_logs(&logs.0), "nothing new is no change");
}

#[test]
fn a_game_still_running_is_counted_again_and_a_cleared_one_is_kept() {
    let logs = Temp::new("again");
    logs.game("2026-11-21T17-04-33", NOW, 600, RIFT);
    let mut hours = Hours::default();
    hours.count_logs(&logs.0);
    logs.game("2026-11-21T17-04-33", NOW, 1500, RIFT);
    assert!(hours.count_logs(&logs.0));
    assert_eq!(hours.minutes(Riot::League), Some(25));
    std::fs::remove_file(logs.0.join(r"2026-11-21T17-04-33\2026-11-21T17-04-33_r3dlog.txt")).unwrap();
    assert!(!hours.count_logs(&logs.0));
    assert_eq!(hours.minutes(Riot::League), Some(25));
}

#[test]
fn a_typed_total_takes_in_every_game_before_it() {
    let logs = Temp::new("typed");
    logs.game("2026-11-20T10-00-00", NOW - DAY, 3600, RIFT);
    let mut hours = Hours::default();
    hours.count_logs(&logs.0);
    hours.type_in(Riot::League, 60_000, NOW);
    assert_eq!(hours.minutes(Riot::League), Some(60_000), "that game is already in the figure");
    logs.game("2026-11-22T10-00-00", NOW + 100, 1200, RIFT);
    hours.count_logs(&logs.0);
    assert_eq!(hours.minutes(Riot::League), Some(60_020));
    assert_eq!(hours.counted(Riot::League), (1, 1200), "what was added since");
    assert_eq!(hours.minutes(Riot::Tft), None);
}

#[test]
fn the_last_two_weeks_are_only_those_games() {
    let logs = Temp::new("recent");
    logs.game("2026-10-01T10-00-00", NOW - 30 * DAY, 3600, RIFT);
    logs.game("2026-11-20T10-00-00", NOW - DAY, 1800, RIFT);
    let mut hours = Hours::default();
    hours.count_logs(&logs.0);
    assert_eq!(hours.recent(Riot::League, NOW), Some(30));
    assert_eq!(hours.recent(Riot::Tft, NOW), None);
}

#[test]
fn the_tft_apps_own_record_gives_the_exact_length() {
    let dir = Temp::new("app");
    let stats = dir.0.join("TFTEoGStats.json");
    written(&stats, NOW, NOW, r#"{"gameId":42,"gameMode":"TFT","statsBlock":{"gameLengthSeconds":1980}}"#);
    let mut hours = Hours::default();
    assert!(hours.count_tft_app(&stats));
    assert!(!hours.count_tft_app(&stats), "the same game once");
    assert_eq!((hours.minutes(Riot::Tft), hours.last(Riot::Tft)), (Some(33), Some(NOW)));
    assert!(!hours.count_tft_app(&dir.0.join("none.json")));
}

#[test]
fn what_was_counted_survives_a_restart() {
    let dir = Temp::new("saved");
    let file = dir.0.join("deeper").join("riot-hours.json");
    let mut hours = riot_hours::load(&file);
    assert_eq!(hours, Hours::default());
    hours.type_in(Riot::Tft, 90, NOW);
    riot_hours::save(&file, &hours).unwrap();
    assert_eq!(riot_hours::load(&file), hours);
}

#[test]
fn each_game_is_told_by_the_command_that_removes_it() {
    let client = r#""C:\Riot Games\Riot Client\RiotClientServices.exe" --uninstall-product="#;
    let of = |product: &str| riot_hours::of_command(&format!("{client}{product} --uninstall-patchline=live"));
    assert_eq!(of("league_of_legends"), Some(Riot::League));
    assert_eq!(of("teamfighttactics"), Some(Riot::Tft));
    assert_eq!(of("valorant"), None);
    assert_eq!(of("Riot_Client"), None);
}
