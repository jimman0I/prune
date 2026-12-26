//! The Quarantine screen as the app runs it (3.x `QuarantineManager.test.jsx`,
//! `BackupManager.test.jsx`, `HistoryView.test.jsx`): what opens, what is asked
//! first, what each answer does. Every task the app hands back is dropped; the
//! work itself is tried on a quarantine made for the test.
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use accesskit::{Node, NodeId, Role};
use iced::Size;
use prune_app::access::{Command, tree};
use prune_app::app::{App, Message};
use prune_app::quarantine::effects::{delete_batch, empty_all, restore_batch};
use prune_app::quarantine::fixture::{SHOTS, Shot, backups, batches, history, list_batches, list_history};
use prune_app::quarantine::page::wrap;
use prune_app::quarantine::state::Work;
use prune_app::quarantine::words::{Rules, empty_body, summary};
use prune_app::quarantine::{Effect, Msg, Quarantine, Tab};
use prune_app::render::{Options, draw_view, narrow_client_px, quarantine_app};
use prune_app::screen::Screen;
use prune_core::removal::backups::RestoreResult;
use prune_core::removal::quarantine::{Manifest, Store};
use prune_core::settings::Settings;
use serde_json::json;

mod support;
#[path = "support/tree.rs"]
mod trees;
use trees::assert_valid;

fn at(shot: Shot) -> App {
    quarantine_app(shot, &Options::default())
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Quarantine(msg));
}

fn number(effects: &[Effect]) -> u64 {
    match effects.iter().find(|e| matches!(e, Effect::ReadBatches(_) | Effect::ReadBackups(_) | Effect::ReadHistory(_)))
    {
        Some(Effect::ReadBatches(n) | Effect::ReadBackups(n) | Effect::ReadHistory(n)) => *n,
        _ => panic!("nothing is read: {effects:?}"),
    }
}

/// The screen with the made-up batches in it.
fn held() -> (Quarantine, Vec<String>) {
    let mut q = Quarantine::default();
    let n = number(&q.opened());
    q.update(Msg::Batches(n, Ok(Arc::new(batches()))));
    (q, batches().into_iter().map(|b| b.batch_dir).collect())
}

fn arm(q: &mut Quarantine, effects: &[Effect]) {
    let [Effect::ArmLater(turn)] = effects else { panic!("no wait: {effects:?}") };
    q.update(Msg::Arm(*turn));
}

// --------------------------------------------------------------- the batches

#[test]
fn nothing_is_deleted_before_the_question_could_be_read() {
    let (mut q, dirs) = held();
    let first = q.update(Msg::AskDelete(dirs[0].clone()));
    assert!(q.asks_delete(&dirs[0]) && !q.armed());
    // The second half of a double click: not an answer, and the wait begins again.
    let second = q.update(Msg::Confirm);
    assert!(matches!(second[..], [Effect::ArmLater(_)]) && q.busy.is_empty());
    arm(&mut q, &first);
    assert!(!q.armed(), "the first wait no longer counts");
    arm(&mut q, &second);
    assert_eq!(q.update(Msg::Confirm), [Effect::Delete(dirs[0].clone())]);
    assert_eq!(q.busy.get(&dirs[0]), Some(&Work::Deleting));
    assert!(q.update(Msg::Confirm).is_empty(), "once is enough");
}

#[test]
fn a_question_is_about_one_batch_and_is_gone_when_the_screen_is() {
    let (mut q, dirs) = held();
    let first = q.update(Msg::AskDelete(dirs[0].clone()));
    let _ = q.update(Msg::AskDelete(dirs[1].clone()));
    arm(&mut q, &first);
    assert!(q.asks_delete(&dirs[1]) && !q.asks_delete(&dirs[0]) && !q.armed());
    q.update(Msg::Cancel);
    assert!(q.asking.is_none() && q.update(Msg::Confirm).is_empty());
    q.update(Msg::AskEmpty);
    q.left();
    assert!(!q.asks_empty());
}

#[test]
fn what_was_restored_leaves_the_list_and_the_other_screens_hear_of_it() {
    let (mut q, dirs) = held();
    assert_eq!(q.update(Msg::Restore(dirs[0].clone())), [Effect::Restore(dirs[0].clone())]);
    assert!(q.update(Msg::Restore(dirs[0].clone())).is_empty() && q.update(Msg::AskDelete(dirs[0].clone())).is_empty());
    assert_eq!(q.update(Msg::Restore(dirs[1].clone())).len(), 1, "another one can go at the same time");
    let after = q.update(Msg::Restored(dirs[0].clone(), Ok(())));
    assert!(matches!(&after[..], [Effect::CameBack(d), Effect::ReadBatches(_)] if *d == dirs[0]));
    assert_eq!(q.restored.as_deref(), Some("Old Printer Monitor"));
    assert_eq!(q.batches.rows().len(), 3);
    let failed = q.update(Msg::Restored(dirs[1].clone(), Err("in use".into())));
    assert!(matches!(failed[..], [Effect::ReadBatches(_)]));
    assert_eq!((q.error.as_deref(), q.batches.rows().len()), (Some("in use"), 3));
}

#[test]
fn emptying_waits_for_every_batch_and_every_batch_for_it() {
    let (mut q, dirs) = held();
    q.update(Msg::Restore(dirs[2].clone()));
    assert!(q.update(Msg::AskEmpty).is_empty(), "one is being put back");
    q.update(Msg::Restored(dirs[2].clone(), Ok(())));
    let asked = q.update(Msg::AskEmpty);
    arm(&mut q, &asked);
    assert_eq!(q.update(Msg::Confirm), [Effect::Empty]);
    assert!(q.update(Msg::Restore(dirs[0].clone())).is_empty());
    q.update(Msg::Emptied(Err("in use".into())));
    assert_eq!((q.batches.rows().len(), q.error.as_deref()), (3, Some("in use")));
    let asked = q.update(Msg::AskEmpty);
    arm(&mut q, &asked);
    q.update(Msg::Confirm);
    q.update(Msg::Emptied(Ok(())));
    assert!(q.batches.rows().is_empty() && !q.asks_empty() && q.error.is_none());
    assert!(q.update(Msg::AskEmpty).is_empty(), "nothing is left to empty");
}

#[test]
fn an_older_answer_does_not_undo_a_newer_one() {
    let (mut q, _) = held();
    let (old, new) = (number(&q.update(Msg::Refresh)), number(&q.update(Msg::Refresh)));
    q.update(Msg::Batches(new, Ok(Arc::new(Vec::new()))));
    q.update(Msg::Batches(old, Ok(Arc::new(batches()))));
    assert!(q.batches.rows().is_empty() && !q.batches.loading());
}

#[test]
fn an_empty_quarantine_promises_only_what_the_settings_keep() {
    let rules = |s: &Settings| Rules::from_settings(s);
    let app = at(Shot::Empty);
    let says = |r: Rules| empty_body(r, &ctx(&app));
    let mut s = Settings::default();
    assert!(says(rules(&s)).starts_with("Anything an uninstall or a Deep Clean removes"));
    s.set_rest("leftoverDestination", json!("permanent"));
    assert!(!rules(&s).uninstalls_land && says(rules(&s)).contains("straight to the Recycle Bin"));
    s.set_rest("deepCleanRemoval", json!("delete"));
    assert!(says(rules(&s)).starts_with("Nothing lands here"));
    s.set_rest("quarantineMaxSizeGb", json!(2));
    assert_eq!(rules(&s).max_bytes, Some(2 << 30));
}

fn ctx(app: &App) -> prune_app::disk_map::Ctx<'_> {
    prune_app::disk_map::Ctx {
        catalog: app.catalog(),
        palette: app.palette(),
        units: Default::default(),
        elevated: false,
        folded: false,
    }
}

#[test]
fn a_batch_nobody_measured_makes_the_total_at_least() {
    let app = at(Shot::Held);
    let rules = Rules { max_bytes: Some(1 << 30), cleans_land: true, uninstalls_land: true };
    let (held, unknown) = summary(app.quarantine(), rules, &ctx(&app));
    assert!(held.starts_with("4 batches \u{b7} at least") && held.ends_with("of 1 GB"), "{held}");
    assert_eq!(unknown.as_deref(), Some(" \u{b7} 1 unmeasured"));
}

// --------------------------------------------------------- the work, for real

struct Kept {
    dir: PathBuf,
    store: Store,
}

impl Kept {
    fn new(name: &str) -> Kept {
        let dir = std::env::temp_dir().join(format!("prune-quarantine-screen-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Kept { store: Store { root: dir.join("quarantine"), stats: dir.join("stats.json") }, dir }
    }

    fn put(&self, name: &str) -> (PathBuf, Manifest) {
        let file = self.dir.join(name);
        fs::write(&file, name).unwrap();
        let batch = self.store.quarantine_one(file.to_str().unwrap()).unwrap();
        assert!(!file.exists());
        (file, batch)
    }
}

impl Drop for Kept {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn a_batch_goes_back_or_goes_for_good() {
    let kept = Kept::new("one");
    let (back, a) = kept.put("back.txt");
    let (gone, b) = kept.put("gone.txt");
    restore_batch(&kept.store, &a.batch_dir).unwrap();
    assert_eq!(fs::read_to_string(&back).unwrap(), "back.txt");
    delete_batch(&kept.store, &b.batch_dir).unwrap();
    assert!(!gone.exists() && !Path::new(&b.batch_dir).exists());
    let again = delete_batch(&kept.store, &b.batch_dir).unwrap_err();
    assert!(again.contains("No quarantine batch"), "{again}");
    assert!(restore_batch(&kept.store, "..").is_err(), "never a folder above");
}

#[cfg(windows)]
#[test]
fn a_batch_held_open_stays_and_says_why_and_the_rest_go() {
    use std::os::windows::fs::OpenOptionsExt;
    let kept = Kept::new("all");
    let (_, held) = kept.put("held.txt");
    let (_, free) = kept.put("free.txt");
    let open = fs::OpenOptions::new().read(true).share_mode(0).open(&held.files[0].quarantined_path).unwrap();
    assert!(empty_all(&kept.store).is_err());
    assert!(Path::new(&held.batch_dir).join("manifest.json").exists() && !Path::new(&free.batch_dir).exists());
    drop(open);
    empty_all(&kept.store).unwrap();
    assert!(kept.store.list_batches().is_empty());
}

// ------------------------------------------------------- backups and history

#[test]
fn a_backup_is_put_back_after_a_yes_and_says_what_did_not_come() {
    let mut app = at(Shot::Backups);
    let id = backups()[0].id.clone();
    send(&mut app, Msg::ConfirmBackup);
    assert!(app.quarantine().backup_busy.is_none(), "nothing was asked");
    send(&mut app, Msg::AskBackup(id.clone(), Work::Restoring));
    send(&mut app, Msg::ConfirmBackup);
    let q = app.quarantine();
    assert_eq!((&q.backup_busy, &q.backup_asking), (&Some((id.clone(), Work::Restoring)), &None));
    send(&mut app, Msg::AskBackup(backups()[1].id.clone(), Work::Deleting));
    assert!(app.quarantine().backup_asking.is_none(), "one at a time");
    let how = RestoreResult { kind: "registry".into(), restored: 0, failed: Vec::new(), elevated: false };
    let mut q = app.quarantine().clone();
    let none = q.update(Msg::BackupRestored(id.clone(), Ok(Arc::new(how.clone()))));
    assert!(!none.contains(&Effect::BackupCameBack), "nothing came back");
    let mut q = app.quarantine().clone();
    let some = q.update(Msg::BackupRestored(id, Ok(Arc::new(RestoreResult { restored: 2, ..how }))));
    assert!(some.contains(&Effect::BackupCameBack));
    assert_eq!(q.outcome.unwrap().name, "Old Printer Monitor");
}

#[test]
fn a_deleted_backup_leaves_the_list() {
    let mut app = at(Shot::BackupDelete);
    let id = backups()[1].id.clone();
    send(&mut app, Msg::ConfirmBackup);
    send(&mut app, Msg::BackupDeleted(id, Ok(())));
    assert_eq!(app.quarantine().backups.rows().len(), 2);
}

#[test]
fn the_history_shows_one_entry_and_is_cleared_after_a_yes() {
    let mut app = at(Shot::HistoryChosen);
    assert_eq!(app.quarantine().selected_entry().unwrap()["programName"], "Old Printer Monitor");
    send(&mut app, Msg::Clear);
    assert!(!app.quarantine().clearing, "not asked yet");
    send(&mut app, Msg::AskClear);
    send(&mut app, Msg::Clear);
    assert!(app.quarantine().clearing);
    send(&mut app, Msg::Cleared);
    list_history(&mut app, Vec::new());
    assert!(app.quarantine().selected.is_none() && !app.quarantine().asking_clear);
    assert!(named(&app, Role::Label, "No uninstalls recorded yet").is_some());
}

#[test]
fn the_dashboard_opens_the_history_and_applications_the_quarantine() {
    let mut app = at(Shot::Held);
    let _ = app.update(Message::Navigate(Screen::Dashboard));
    let _ = app.update(Message::Dashboard(prune_app::dashboard::Msg::OpenHistory));
    assert_eq!(app.quarantine().tab, Tab::History);
    assert!(named(&app, Role::Heading, "Quarantine").is_some());
    let _ = app.update(Message::Applications(prune_app::applications::Msg::OpenQuarantine));
    assert_eq!(app.quarantine().tab, Tab::Quarantine);
}

// ------------------------------------------------------------ a screen reader

fn nodes(app: &App) -> Vec<(NodeId, Node)> {
    let update = tree(&app.access_snapshot());
    assert_valid(&update);
    update.nodes
}

fn named(app: &App, role: Role, name: &str) -> Option<NodeId> {
    let is = |n: &Node| n.role() == role && [n.label(), n.value()].into_iter().flatten().any(|l| l.contains(name));
    nodes(app).iter().find(|(_, n)| is(n)).map(|(id, _)| *id)
}

#[test]
fn a_screen_reader_restores_and_changes_tabs() {
    let mut app = at(Shot::Held);
    let restore = named(&app, Role::Button, "Restore").expect("Restore");
    let _ = app.update(Message::Access(Command::Press(restore)));
    assert_eq!(app.quarantine().busy.len(), 1);
    let tab = named(&app, Role::RadioButton, "Backups").expect("the tab");
    let _ = app.update(Message::Access(Command::Press(tab)));
    assert_eq!(app.quarantine().tab, Tab::Backups);
}

#[test]
fn every_state_is_a_sound_tree_with_no_message_code_in_it() {
    for lang in ["en", "ar", "ja"] {
        for shot in SHOTS {
            let app = quarantine_app(shot, &Options { lang: lang.into(), ..Options::default() });
            let all = nodes(&app);
            assert!(all.len() > 5, "{lang} {}", shot.name());
            for (_, n) in all {
                for words in [n.label(), n.value()].into_iter().flatten() {
                    let code = words.contains('{') || words.starts_with("quarantine.") || words.contains("V3.");
                    assert!(!code, "{lang} {}: {words}", shot.name());
                }
            }
        }
    }
}

// ---------------------------------------------------------------- the picture

#[test]
fn a_path_breaks_after_its_slashes_and_keeps_every_letter() {
    let one = prune_app::measure::width("0", 11.5, true);
    let path = r"C:\Program Files\Example\a_name_that_is_longer_than_a_line";
    let lines = wrap(path, 20.5 * one);
    assert_eq!(lines.concat(), path);
    assert_eq!(lines[..2], [r"C:\Program Files\", r"Example\"]);
    assert!(lines.iter().all(|l| l.len() <= 20), "{lines:?}");
    assert_eq!(wrap("", 100.0), [""]);
    let greek = r"C:\Χρήστες\Επιφάνεια εργασίας\日本語のとても長いフォルダー名";
    assert_eq!(wrap(greek, 80.0).concat(), greek);
    assert_eq!(wrap(greek, 1.0).concat(), greek, "even with no room at all");
}

#[test]
fn a_long_batch_shows_the_same_files_wherever_the_page_is() {
    // Only what is in sight is built: its place must be where it would have been.
    let app = |scrolled: f32| {
        let mut app = at(Shot::Expanded);
        send(&mut app, Msg::Scrolled(scrolled));
        app
    };
    let size = Size::new(1_200, 760);
    let draw = |app: &App| draw_view(app.view(), app.palette(), true, size, 1.0, &[], None).rgba;
    // The page itself stands at the top in both; what it thinks is far below differs.
    assert!(draw(&app(0.0)) == draw(&app(600.0)));
    assert!(draw(&app(0.0)) != draw(&app(12_000.0)), "far away nothing up here is built");
}

#[test]
fn nothing_is_drawn_past_the_page() {
    let size = narrow_client_px(1.0);
    let shots = [Shot::AskDelete, Shot::AskEmpty, Shot::BackupOutcome, Shot::HistoryChosen, Shot::HistoryClear];
    std::thread::scope(|s| {
        for lang in ["en", "el", "ar", "ja", "de"] {
            s.spawn(move || {
                for shot in shots {
                    let app = quarantine_app(shot, &Options { lang: lang.into(), ..Options::default() });
                    let img = draw_view(app.view(), app.palette(), true, size, 1.0, &[], None);
                    let pixel = |x: u32, y: u32| {
                        let i = ((y * size.width + x) * 4) as usize;
                        img.rgba[i..i + 3].iter().map(|c| i32::from(*c)).sum::<i32>()
                    };
                    for y in 60..size.height {
                        for x in size.width - 44..size.width - 14 {
                            let jump = (pixel(x, y) - pixel(x + 1, y)).abs();
                            assert!(jump < 60, "{lang} {}: something at {x},{y}", shot.name());
                        }
                    }
                }
            });
        }
    });
}

#[test]
fn a_failed_read_says_so_and_offers_nothing() {
    let mut app = at(Shot::Failed);
    let says = |n: &Node| [n.label(), n.value()].into_iter().flatten().any(|l| l.contains("Access is denied"));
    assert!(nodes(&app).iter().any(|(_, n)| says(n)));
    assert!(named(&app, Role::Button, "Empty Quarantine").is_none());
    send(&mut app, Msg::Refresh);
    list_batches(&mut app, Ok(batches()));
    assert!(named(&app, Role::Button, "Empty Quarantine").is_some());
    assert_eq!(history().len(), 60);
}
