//! Cleaning League's logs counts the games in them first. In a file of its own:
//! it points Prune's record elsewhere for the whole process.
#![cfg(windows)]

use std::fs::{File, FileTimes};
use std::os::windows::fs::FileTimesExt;
use std::time::{Duration, SystemTime};

use prune_core::clean::actions::Hooks;
use prune_core::clean::cancel::Cancel;
use prune_core::clean::engine;
use prune_core::clean::guards::CleanGuards;
use prune_core::clean::rules::normalize;
use prune_core::removal::quarantine::Store;
use prune_core::riot_hours::{self, Riot};
use serde_json::json;

#[test]
fn the_games_are_counted_before_their_logs_go() {
    let root = std::env::temp_dir().join(format!("prune-riot-clean-{}", std::process::id()));
    let logs = root.join("Logs");
    let game = logs.join("GameLogs").join("2026-11-21T17-04-33");
    std::fs::create_dir_all(&game).unwrap();
    let log = game.join("2026-11-21T17-04-33_r3dlog.txt");
    std::fs::write(&log, "Map11").unwrap();
    let start = SystemTime::now() - Duration::from_secs(7200);
    let times = FileTimes::new().set_created(start).set_modified(start + Duration::from_secs(1800));
    File::options().write(true).open(&log).unwrap().set_times(times).unwrap();
    let record = root.join("riot-hours.json");
    // SAFETY: the only test in this process, and no other thread is running yet.
    unsafe { std::env::set_var("UNREVO_RIOT_HOURS_PATH", &record) };

    let rule = normalize(json!({
        "id": "league_of_legends_logs", "category": "League of Legends", "name": "Game logs",
        "description": "", "is_safe": true, "recommended": false, "paths": [logs.to_str().unwrap()],
    }))
    .unwrap();
    let guards = CleanGuards::default();
    let store = Store { root: root.join("quarantine"), stats: root.join("stats.json") };
    let done = engine::execute_rule(&rule, &guards, &Hooks::new(&store), &Cancel::never(), &mut |_| {});

    assert!(!log.exists(), "{done:?}");
    assert_eq!(riot_hours::load(&record).minutes(Riot::League), Some(30));
    std::fs::remove_dir_all(&root).unwrap();
}
