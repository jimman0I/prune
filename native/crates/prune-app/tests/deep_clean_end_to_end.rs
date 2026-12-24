//! Deep Clean from the first look to an Undo, with nothing replaced: the app's
//! own tasks run, the real engine measures and moves real files, and they come
//! back from a real Quarantine. Everything is in one temp folder: the rule file
//! is the whole rule set and names nothing else, and the settings, Quarantine,
//! totals and remembered scan are pointed there too.
//!
//! One test in a file of its own: the folders are chosen by environment
//! variables, which belong to the whole process.
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use iced::Task;
use iced::futures::StreamExt;
use iced_runtime::{Action, task};
use prune_app::app::{App, Message, Startup};
use prune_app::deep_clean::state::Mode;
use prune_app::deep_clean::{DeepClean, Msg};
use prune_app::screen::Screen;
use prune_app::toast::ToastAction;
use prune_core::settings;
use serde_json::{Value, json};

struct Temp(PathBuf);

impl Temp {
    fn at(&self, path: &str) -> PathBuf {
        self.0.join(path)
    }
    fn write(&self, path: &str, bytes: usize) {
        let path = self.at(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, vec![b'x'; bytes]).unwrap();
    }
    fn files(&self, folder: &str) -> usize {
        fn count(dir: &Path) -> usize {
            let Ok(entries) = std::fs::read_dir(dir) else { return 0 };
            entries.flatten().map(|e| if e.path().is_dir() { count(&e.path()) } else { 1 }).sum()
        }
        count(&self.at(folder))
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// The app with its tasks running, each on a thread of its own.
struct Live {
    app: App,
    told: Receiver<Message>,
    tell: Sender<Message>,
}

impl Live {
    fn run(&self, work: Task<Message>) {
        let Some(stream) = task::into_stream(work) else { return };
        let tell = self.tell.clone();
        std::thread::spawn(move || {
            iced::futures::executor::block_on(stream.for_each(|action| {
                if let Action::Output(message) = action {
                    let _ = tell.send(message);
                }
                std::future::ready(())
            }));
        });
    }
    fn send(&mut self, message: Message) {
        let work = self.app.update(message);
        self.run(work);
    }
    fn press(&mut self, msg: Msg) {
        self.send(Message::DeepClean(msg));
    }
    fn until(&mut self, what: &str, done: impl Fn(&App) -> bool) {
        while !done(&self.app) {
            let message = self.told.recv_timeout(Duration::from_secs(60));
            let message = message.unwrap_or_else(|_| panic!("waited a minute until {what}"));
            self.send(message);
        }
    }
    fn screen(&self) -> &DeepClean {
        self.app.deep_clean()
    }
    fn size(&self, id: &str) -> Option<u64> {
        self.screen().rows().find(|r| r.rule.id == id).expect("the rule").size()
    }
}

fn open(settings_path: &Path) -> Live {
    let (tell, told) = channel();
    let startup = Startup {
        settings: settings::load(settings_path),
        settings_path: Some(settings_path.to_owned()),
        reduced_motion: true,
        ..Startup::default()
    };
    let mut live = Live { app: App::new(startup), told, tell };
    live.send(Message::Navigate(Screen::DeepClean));
    live
}

#[test]
fn a_clean_moves_real_files_and_undo_brings_them_back() {
    let temp = Temp(std::env::temp_dir().join(format!("PruneTest-{}-deep-clean", std::process::id())));
    let _ = std::fs::remove_dir_all(&temp.0);
    for (path, bytes) in [("cache/a.bin", 3000), ("cache/deep/b.bin", 2000), ("logs/c.log", 700), ("keep/d.txt", 50)] {
        temp.write(path, bytes);
    }
    let rule = |id: &str, folder: &str, more: Value| {
        let paths = [temp.at(folder).join("**").to_string_lossy().replace('\\', "/")];
        let mut rule = json!({ "id": id, "category": "Fixture", "name": id, "description": "Made up.",
                               "recommended": true, "actions": [{ "type": "delete", "paths": paths }] });
        rule.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        rule
    };
    let rules = json!([
        rule("fx_cache", "cache", json!({})),
        rule("fx_logs", "logs", json!({ "recommended": false, "risky": true })),
        rule("fx_gone", "gone", json!({})),
    ]);
    std::fs::write(temp.at("rules.json"), rules.to_string()).unwrap();
    std::fs::create_dir_all(temp.at("prune")).unwrap();
    let settings_path = temp.at("prune/settings.json");
    // The files are brand new: the guard for recent ones would keep them all.
    std::fs::write(&settings_path, json!({ "skipRecentHours": 0 }).to_string()).unwrap();
    for (name, path) in [
        ("UNREVO_SETTINGS_PATH", "prune/settings.json"),
        ("UNREVO_CLEANERS_PATH", "rules.json"),
        ("UNREVO_QUARANTINE_ROOT", "prune/quarantine"),
        ("UNREVO_STATS_PATH", "prune/stats.json"),
        ("UNREVO_REPORT_PATH", "prune/report.json"),
        ("UNREVO_HISTORY_FILE", "prune/history.jsonl"),
    ] {
        // SAFETY: the only test in this process, before it starts a thread.
        unsafe { std::env::set_var(name, temp.at(path)) };
    }

    // The first look measures by itself.
    let mut live = open(&settings_path);
    live.until("the first scan is over", |app| app.deep_clean().has_scanned);
    assert_eq!(live.screen().rows().count(), 3, "the rule file is the whole set");
    assert_eq!((live.size("fx_cache"), live.size("fx_logs")), (Some(5000), Some(700)));
    assert!(live.screen().selected.contains("fx_cache") && live.screen().selected.len() == 1);
    assert_eq!(live.screen().total().bytes, 5000);

    // To Quarantine, and back.
    live.press(Msg::Ask);
    live.press(Msg::Clean);
    live.until("the clean is over", |app| app.deep_clean().result.is_some());
    assert_eq!(live.screen().result.as_ref().unwrap().batches().len(), 1);
    assert_eq!((temp.files("cache"), temp.files("logs"), temp.files("keep")), (0, 1, 1));
    assert_eq!(live.size("fx_cache"), Some(0));
    let undo = live.app.toasts().list().iter().find_map(|t| match &t.action {
        Some((_, ToastAction::Undo(batches))) => Some((t.id.clone(), batches.clone())),
        _ => None,
    });
    let (toast, batches) = undo.expect("an Undo");
    assert!(batches[0].starts_with(&*temp.at("prune").to_string_lossy()), "in the temp Quarantine: {batches:?}");
    live.send(Message::Toast(prune_app::toast::Msg::Press(toast)));
    live.until("the files are back", |app| {
        app.deep_clean().rows().any(|r| r.rule.id == "fx_cache" && r.size() == Some(5000))
    });
    assert_eq!(std::fs::read(temp.at("cache/a.bin")).unwrap().len(), 3000);
    assert_eq!(temp.files("cache"), 2);

    // A rule that loses something asks first, and its answer is remembered.
    live.press(Msg::ClearSelection);
    live.press(Msg::Toggle("fx_logs".into()));
    assert!(live.screen().warning().is_some() && live.screen().selected.is_empty());
    live.press(Msg::WarningYes(true));
    assert!(live.screen().selected.contains("fx_logs"));

    // Deleted now, for this run only: gone, with nothing to undo.
    live.press(Msg::Ask);
    live.press(Msg::DeleteNow(true));
    live.press(Msg::Clean);
    live.until("the second clean is over", |app| {
        app.deep_clean().result.as_ref().is_some_and(|r| r.freed_bytes == 700)
    });
    assert_eq!((temp.files("logs"), temp.files("cache"), temp.files("keep")), (0, 2, 1));
    assert!(live.screen().result.as_ref().unwrap().batches().is_empty());
    assert_eq!(live.screen().mode(live.app.settings()), Mode::Quarantine, "the setting is as it was");

    // What was measured is remembered for the next launch, and so is the answer.
    let saved = || settings::load(&settings_path).rest;
    let waited = std::time::Instant::now();
    while saved().get("acknowledgedCleanWarnings") != Some(&json!(["fx_logs"])) {
        assert!(waited.elapsed() < Duration::from_secs(30), "the answer was never saved");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(saved()["skipRecentHours"], json!(0), "the rest of the file is as it was");
    // In the temp folder, never the real one.
    let measured = || {
        let text = std::fs::read_to_string(temp.at("prune/deep-clean-ui.json")).ok()?;
        serde_json::from_str::<Value>(&text).ok()?["scan"]["rules"]["fx_logs"]["sizeBytes"].as_u64()
    };
    while measured() != Some(0) {
        assert!(waited.elapsed() < Duration::from_secs(30), "the scan was never remembered");
        std::thread::sleep(Duration::from_millis(20));
    }
    let mut next = open(&settings_path);
    next.until("the rules are listed", |app| app.deep_clean().rows().count() == 3);
    assert!(next.screen().restored && !next.screen().scanning, "no new scan");
    assert_eq!((next.size("fx_cache"), next.size("fx_logs")), (Some(5000), Some(0)));
}
