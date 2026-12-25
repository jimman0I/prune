//! Deep Clean's three tool dialogs (3.x's `JunkFilesDialog`, `ShredDialog`,
//! `WipeFreeSpaceDialog` and `DeepClean.{shred,wipe,junkFiles}` render tests),
//! as state machines, plus what their real views say and answer. No task is run:
//! nothing is scanned, measured, removed or destroyed.
use std::sync::Arc;

use iced::{Element, Size};
use prune_app::app::{App, Message, Startup};
use prune_app::deep_clean::state::{Listed, Mode, Tick};
use prune_app::deep_clean::{self, junk_dialog, shred_dialog, wipe_dialog};
use prune_app::modal::{Modal, ModalMsg};
use prune_app::render::{Image, draw_view, register_fonts, write_png};
use prune_app::screen::Screen;
use prune_app::theme::palette;
use prune_app::toast::ToastAction;
use prune_app::uninstall::view::Ctx;
use prune_core::clean::actions::wipe::{Pattern, WipeEstimate};
use prune_core::clean::engine::RuleResult;
use prune_core::clean::guards::Held;
use prune_core::clean::jobs::JunkEvent;
use prune_core::clean::junk::{JunkFile, JunkProgress, JunkRemoval, JunkScan, Prepared, RefusedRoot, Skipped};
use prune_core::clean::local_drives::{FixedDrive, LocalDrive};
use prune_core::clean::rules::parse_rules;
use prune_core::clean::shred_tool::{Listed as Some200, ShredPreview, ShredReport};
use prune_core::clean::ui_memory::Memory;
use prune_core::i18n::{Catalog, LANGUAGES};
use prune_core::removal::shred::ShredProgress;
use prune_core::settings::{Settings, SizeUnits};
use serde_json::{Value, json};

mod support;
use support::{pressable, pressable_every};

const MB: u64 = 1_048_576;
const GB: u64 = 1024 * MB;
const WINDOW: Size = Size::new(1000.0, 800.0);

fn settings(list: &[(&str, Value)]) -> Settings {
    let mut s = Settings::default();
    for (key, value) in list {
        s.rest.insert((*key).into(), value.clone());
    }
    s
}

fn ctx(catalog: &Catalog, dark: bool) -> Ctx<'_> {
    register_fonts();
    let p = palette(dark);
    Ctx { catalog, palette: p, units: SizeUnits::default(), screens: 8, glass: prune_app::rail::glass(p, dark) }
}

fn draw<M>(element: Element<'_, M>, dark: bool) -> Image {
    draw_view(element, palette(dark), dark, Size::new(1000, 800), 1.0, &[], None)
}

/* ------------------------------------------------------------- junk files */

use junk_dialog::{Effect as JunkDo, Junk, Msg as J, Phase};

fn junk_with(s: &Settings) -> Junk {
    Junk::new(s, 7).0
}
fn junk() -> Junk {
    junk_with(&Settings::default())
}
fn drive(letter: &str, label: &str, system: bool, removable: bool) -> LocalDrive {
    let disk = FixedDrive { drive: letter.into(), label: label.into(), total_bytes: 500 * GB, free_bytes: 125 * GB };
    LocalDrive { disk, removable, system }
}
fn file(path: &str, pattern: &str, size: u64) -> JunkFile {
    JunkFile { path: path.into(), size_bytes: size, mtime_ms: 1_700_000_000_000, pattern: pattern.into() }
}
fn found() -> Vec<JunkFile> {
    vec![
        file(r"D:\Work\a.tmp", "*.tmp", 10),
        file(r"D:\Work\Deep\old.dmp", "*.dmp", 5 * MB),
        file(r"D:\Work\b.tmp", "*.tmp", MB),
    ]
}
fn on(j: &mut Junk, e: JunkEvent) -> Vec<JunkDo> {
    j.update(J::Event(7, e))
}
/// Scanned `D:\`, and this is what came.
fn scanned(mut j: Junk, files: Vec<JunkFile>, summary: JunkScan) -> Junk {
    j.update(J::ToggleDrive("D:".into()));
    assert!(matches!(j.update(J::Scan)[..], [JunkDo::Scan { .. }]));
    on(&mut j, JunkEvent::Start(Prepared::default()));
    let offered = files.len() as u64;
    on(&mut j, JunkEvent::Files(files));
    on(&mut j, JunkEvent::ScanDone(JunkScan { offered, ..summary }));
    j
}
fn said(j: &Junk) -> Vec<String> {
    let en = Catalog::load("en");
    junk_dialog::outcome(j, &ctx(&en, true)).into_iter().map(|(_, words)| words).collect()
}
fn junk_presses(j: &Junk) -> String {
    let en = Catalog::load("en");
    pressable(junk_dialog::view(j, ctx(&en, true)), WINDOW)
}

#[test]
fn a_long_list_is_read_up_to_a_limit_and_quickly() {
    // Made after every message, like the whole tree.
    let files = (0..20_000).map(|n| file(&format!(r"D:\Work\{n}.tmp"), "*.tmp", n)).collect();
    let mut j = scanned(junk(), files, JunkScan::default());
    j.update(J::Expand("*.tmp".into()));
    let mut app = app();
    app.show_modal(Modal::Junk(Box::new(j)));
    let start = std::time::Instant::now();
    let tree = prune_app::access::tree(&app.access_snapshot());
    let took = start.elapsed();
    let files = tree.nodes.iter().filter(|(_, n)| n.role() == accesskit::Role::CheckBox).count();
    assert_eq!(files, 1 + prune_app::access::MAX_ROWS, "and the box that ticks them all");
    // A debug build is several times slower than release; the bound is generous.
    assert!(took.as_millis() < 400, "{took:?}");
    println!("{took:?} for {files} files");
}

#[test]
fn it_cannot_scan_until_a_drive_or_folder_is_picked() {
    let mut j = junk();
    assert!(!j.can_scan());
    assert!(j.update(J::Scan).is_empty());
    assert!(!junk_presses(&j).split(' ').any(|m| m == "Scan"));
    j.update(J::ToggleDrive("C:".into()));
    assert!(j.can_scan());
    assert!(junk_presses(&j).split(' ').any(|m| m == "Scan"));
    j.update(J::ToggleDrive("C:".into()));
    assert!(!j.can_scan());
}

#[test]
fn only_the_patterns_turned_on_are_looked_for() {
    let list = json!([{"pattern":"*.tmp","enabled":true},{"pattern":"*.log","enabled":false},{"pattern":"*.mine","enabled":true}]);
    let mut j = junk_with(&settings(&[("junkPatterns", list)]));
    let on: Vec<&str> = j.enabled_patterns().map(|p| p.pattern.as_str()).collect();
    assert_eq!(on, ["*.tmp", "*.mine"]);
    j.update(J::ToggleDrive("C:".into()));
    assert!(j.can_scan());
    let mut none = junk_with(&settings(&[("junkPatterns", json!([{"pattern":"*.tmp","enabled":false}]))]));
    none.update(J::ToggleDrive("C:".into()));
    assert!(!none.can_scan(), "nothing to look for");
}

#[test]
fn the_picked_drives_are_scanned_as_roots_then_the_folders() {
    let mut j = junk();
    j.update(J::ToggleDrive("D:".into()));
    j.update(J::ToggleDrive("C:".into()));
    j.update(J::Typed(" \"E:/Old/\" ".into()));
    j.update(J::AddTyped);
    assert_eq!(j.typed, "");
    assert_eq!(j.update(J::Browse), [JunkDo::Pick { generation: 7 }]);
    assert!(j.busy() && j.update(J::Close).is_empty(), "Windows' chooser is open over it");
    j.update(J::Picked(7, Ok(Some(r"e:\OLD".into()))));
    j.update(J::Browse);
    j.update(J::Picked(7, Ok(Some(r"F:\New".into()))));
    assert_eq!(j.folders, [r"E:\Old", r"F:\New"], "the same folder twice is one");
    let started = j.update(J::Scan);
    let [JunkDo::Scan { generation: 7, roots, .. }] = &started[..] else { panic!("{started:?}") };
    assert_eq!(roots, &[r"C:\", r"D:\", r"E:\Old", r"F:\New"]);
}

#[test]
fn a_chooser_that_would_not_open_says_why() {
    let mut j = junk();
    j.update(J::Browse);
    j.update(J::Picked(7, Err("no shell".into())));
    assert_eq!(j.pick_error.as_deref(), Some("no shell"));
    j.update(J::Browse);
    assert_eq!(j.pick_error, None);
    j.update(J::Picked(7, Ok(None)));
    assert!(j.folders.is_empty() && !j.busy());
}

#[test]
fn edit_patterns_goes_to_settings_and_stops_a_running_scan() {
    let mut j = junk();
    assert_eq!(j.update(J::EditPatterns), [JunkDo::OpenSettings]);
    j.update(J::ToggleDrive("C:".into()));
    j.update(J::Scan);
    assert_eq!(j.update(J::EditPatterns), [JunkDo::Stop, JunkDo::OpenSettings]);
}

#[test]
fn what_was_found_is_grouped_in_the_lists_order_biggest_first() {
    let j = scanned(junk(), found(), JunkScan::default());
    let groups: Vec<(&str, Vec<&str>, u64)> = j
        .groups
        .iter()
        .map(|g| (g.pattern.as_str(), g.files.iter().map(|f| f.path.as_str()).collect(), g.bytes))
        .collect();
    assert_eq!(
        groups,
        [
            ("*.tmp", vec![r"D:\Work\b.tmp", r"D:\Work\a.tmp"], MB + 10),
            ("*.dmp", vec![r"D:\Work\Deep\old.dmp"], 5 * MB)
        ]
    );
    assert_eq!(said(&j)[0], "3 files \u{b7} 6 MB");
}

#[test]
fn only_what_is_safe_by_definition_starts_ticked() {
    let mut j = scanned(junk(), found(), JunkScan::default());
    assert_eq!(j.chosen(), (2, MB + 10));
    assert_eq!(j.groups[0].tick(), Tick::All);
    assert_eq!(j.groups[1].tick(), Tick::None);
    j.update(J::ToggleFile(r"D:\Work\a.tmp".into()));
    assert_eq!((j.chosen(), j.groups[0].tick()), ((1, MB), Tick::Some));
}

#[test]
fn a_whole_group_is_ticked_and_cleared_from_its_heading() {
    let mut j = scanned(junk(), found(), JunkScan::default());
    j.update(J::ToggleGroup("*.dmp".into()));
    assert_eq!(j.chosen().0, 3);
    j.update(J::ToggleGroup("*.tmp".into()));
    assert_eq!(j.chosen(), (1, 5 * MB));
    j.update(J::ToggleFile(r"D:\Work\a.tmp".into()));
    // Partly ticked: the heading ticks the rest.
    j.update(J::ToggleGroup("*.tmp".into()));
    assert_eq!(j.groups[0].tick(), Tick::All);
}

#[test]
fn it_says_what_it_left_alone_and_why() {
    let skipped = Skipped {
        recent: 1200,
        protected: 2,
        executable: 1,
        protected_folders: 3,
        excluded_folders: 1,
        ..Skipped::default()
    };
    let hours = settings(&[("skipRecentHours", json!(24))]);
    let summary = JunkScan { skipped, unreadable: vec![r"D:\Locked".into()], ..JunkScan::default() };
    let said = said(&scanned(junk_with(&hours), found(), summary));
    assert_eq!(
        said[1],
        "1,203 more matching files were left alone: 1,200 changed in the last 24 hours \u{b7} 2 in protected places \u{b7} 1 program or system file"
    );
    assert!(said[2].starts_with("4 protected or excluded folders were not searched"), "{}", said[2]);
    assert_eq!(said[3], r"Windows would not let Prune look inside D:\Locked.");
    assert_eq!(said.len(), 4);
}

#[test]
fn a_scan_that_reached_a_limit_says_so() {
    let with = |why| said(&scanned(junk(), found(), JunkScan { truncated: Some(why), ..JunkScan::default() }));
    assert!(with("matches")[1].starts_with("Only the first 20,000 matches"));
    assert!(with("entries")[1].starts_with("The scan reached its limit"));
    assert!(with("time")[1].starts_with("The scan reached its limit"));
    assert_eq!(with("depth").len(), 1);
}

#[test]
fn a_files_folder_opens_in_explorer_and_a_refusal_is_a_toast() {
    let mut j = scanned(junk(), found(), JunkScan::default());
    assert!(junk_presses(&j).contains("Reveal"));
    let path = r"D:\Work\a.tmp".to_owned();
    assert_eq!(j.update(J::Reveal(path.clone())), [JunkDo::Reveal(path)]);
    assert_eq!(j.update(J::RevealFailed("gone".into())), [JunkDo::SayRevealFailed("gone".into())]);
}

#[test]
fn it_says_when_nothing_was_found() {
    let j = scanned(junk(), vec![], JunkScan::default());
    assert_eq!(said(&j), ["No junk files found there."]);
    assert!(!j.can_remove());
}

#[test]
fn a_refusal_is_in_words_and_names_each_place() {
    let mut j = junk();
    j.update(J::ToggleDrive("C:".into()));
    j.update(J::Scan);
    let refused = vec![RefusedRoot { path: r"C:\Windows".into(), reason: "protected" }];
    on(&mut j, JunkEvent::Nothing { reason: "noUsableRoots", refused: refused.clone() });
    let en = Catalog::load("en");
    let words = junk_dialog::error_words(j.error.as_ref().unwrap(), &ctx(&en, true));
    assert_eq!(words, "None of those places can be searched.");
    assert_eq!((j.phase, &j.refused), (Phase::Done, &refused));
    assert!(said(&j).is_empty(), "an error is not a result");
    // Every reason the core gives has its own sentence.
    for reason in ["missing", "relative", "climb", "protected"] {
        assert!(en.has_id(&prune_core::i18n::fluent_id(&format!("junkFiles.refusedRoot.{reason}"))));
    }
}

#[test]
fn stop_keeps_what_was_found() {
    let mut j = junk();
    j.update(J::ToggleDrive("D:".into()));
    j.update(J::Scan);
    on(&mut j, JunkEvent::Files(found()));
    on(&mut j, JunkEvent::Progress(JunkProgress { dirs: 1, entries: 5000, matches: 3 }));
    assert!(!j.can_remove(), "not while it is still looking");
    assert_eq!(j.update(J::Stop), [JunkDo::Stop]);
    assert!(j.update(J::Stop).is_empty(), "once is enough");
    on(&mut j, JunkEvent::ScanDone(JunkScan { offered: 3, truncated: Some("aborted"), ..JunkScan::default() }));
    assert_eq!(said(&j), ["3 files \u{b7} 6 MB \u{b7} Stopped: these were found before that."]);
    assert!(j.can_remove());
    let empty = scanned(junk(), vec![], JunkScan { truncated: Some("aborted"), ..JunkScan::default() });
    assert_eq!(said(&empty), ["Stopped before anything was found."]);
}

#[test]
fn escape_closes_a_running_scan_and_stops_it_but_never_a_removal() {
    let mut j = junk();
    j.update(J::ToggleDrive("D:".into()));
    j.update(J::Scan);
    assert!(!j.busy());
    assert_eq!(j.clone().update(J::Close), [JunkDo::Stop, JunkDo::Close]);
    on(&mut j, JunkEvent::Files(found()));
    on(&mut j, JunkEvent::ScanDone(JunkScan::default()));
    j.update(J::Ask);
    j.update(J::Remove);
    assert!(j.busy() && j.update(J::Close).is_empty() && j.update(J::EditPatterns).is_empty());
}

fn removal(gone: u64, skipped: Vec<Held>, batch: Option<&str>) -> JunkEvent {
    let result =
        RuleResult { moved_bytes: MB, skipped, quarantine_batch: batch.map(Into::into), ..RuleResult::default() };
    JunkEvent::Removed(
        Box::new(JunkRemoval { moved_bytes: MB, removed_count: gone, result, ..JunkRemoval::default() }),
        None,
    )
}

#[test]
fn it_asks_first_then_removes_exactly_what_is_ticked() {
    let mut j = scanned(junk(), found(), JunkScan::default());
    assert!(j.update(J::Remove).is_empty(), "not without the question");
    assert!(j.update(J::Ask).is_empty() && j.confirming);
    let en = Catalog::load("en");
    let c = ctx(&en, true);
    assert_eq!(
        junk_dialog::question(&j, &c),
        "Move 2 files (1 MB) to Quarantine? You can put them back from Quarantine."
    );
    let presses = junk_presses(&j);
    assert!(presses.contains("CancelAsk") && presses.contains("Remove") && !presses.contains("Close"), "{presses}");
    j.update(J::CancelAsk);
    assert!(!j.confirming);
    j.update(J::Ask);
    let started = j.update(J::Remove);
    let [JunkDo::Remove { generation: 7, paths, .. }] = &started[..] else { panic!("{started:?}") };
    assert_eq!(paths, &[r"D:\Work\b.tmp", r"D:\Work\a.tmp"]);
    assert!(j.removing && j.update(J::Remove).is_empty());
    j.update(J::ToggleFile(r"D:\Work\a.tmp".into()));
    assert_eq!(j.chosen().0, 2, "the list is locked while its files go");
}

#[test]
fn a_question_goes_away_with_the_last_tick() {
    let mut j = scanned(junk(), found(), JunkScan::default());
    j.update(J::Ask);
    j.update(J::ToggleGroup("*.tmp".into()));
    assert!(!j.confirming && !j.can_remove());
}

#[test]
fn what_was_left_where_it_was_stays_in_the_list_and_undo_brings_the_rest_back() {
    let mut j = scanned(junk(), found(), JunkScan::default());
    j.update(J::Ask);
    j.update(J::Remove);
    let kept = Held { path: r"d:\work\A.tmp".into(), reason: "in use".into() };
    let out = on(&mut j, removal(1, vec![kept], Some(r"C:\q\1")));
    assert!(matches!(out[..], [JunkDo::SayRemoved(_)]));
    let paths = |j: &Junk| -> Vec<String> { j.groups.iter().flat_map(|g| &g.files).map(|f| f.path.clone()).collect() };
    assert_eq!(paths(&j), [r"D:\Work\a.tmp", r"D:\Work\Deep\old.dmp"]);
    assert_eq!(j.chosen().0, 1);
    j.update(J::Restored(vec![r"C:\q\other".into()]));
    assert_eq!(paths(&j).len(), 2, "another batch is not this one's");
    j.update(J::Restored(vec![r"C:\q\1".into()]));
    assert_eq!(paths(&j)[0], r"D:\Work\b.tmp");
    assert_eq!(j.chosen().0, 1, "back in the list, unticked");
    j.update(J::Restored(vec![r"C:\q\1".into()]));
    assert_eq!(paths(&j).len(), 3, "once");
}

#[test]
fn a_list_emptied_by_a_removal_does_not_say_nothing_was_found() {
    let mut j = scanned(junk(), found()[..1].to_vec(), JunkScan::default());
    j.update(J::Ask);
    j.update(J::Remove);
    on(&mut j, removal(1, vec![], None));
    assert!(j.groups.is_empty() && said(&j).is_empty());
}

#[test]
fn a_permanent_delete_says_so_plainly() {
    let mut j = scanned(junk_with(&settings(&[("deepCleanRemoval", json!("delete"))])), found(), JunkScan::default());
    assert_eq!(j.mode, Mode::Delete);
    j.update(J::Ask);
    let en = Catalog::load("en");
    assert_eq!(junk_dialog::question(&j, &ctx(&en, true)), "Delete 2 files (1 MB) for good? This cannot be undone.");
}

#[test]
fn a_removal_that_failed_changes_nothing_and_says_why() {
    let mut j = scanned(junk(), found(), JunkScan::default());
    j.update(J::Ask);
    j.update(J::Remove);
    assert_eq!(on(&mut j, JunkEvent::Error("no disk".into())), [JunkDo::SayFailed("no disk".into())]);
    assert_eq!((j.found().0, j.removing, j.error), (3, false, None));
}

#[test]
fn folder_paths_are_cut_in_the_middle() {
    use junk_dialog::split_path;
    assert_eq!(split_path(r"C:\Users\jim\Pictures\a.tmp"), ("a.tmp", r"C:\Users\jim", r"\Pictures"));
    assert_eq!(split_path(r"C:\a.tmp"), ("a.tmp", "C:", ""));
    assert_eq!(split_path("a.tmp"), ("a.tmp", "", ""));
}

/// Twenty thousand files is the scan's limit: the list draws what is near the
/// screen, and whatever the scroll says, the rows on screen are there.
#[test]
fn a_huge_list_is_drawn_a_screen_at_a_time() {
    let many = (0..20_000).map(|i| file(&format!(r"D:\t\{i:05}.tmp"), "*.tmp", 100_000 - i)).collect();
    let mut j = scanned(junk(), many, JunkScan::default());
    let en = Catalog::load("en");
    assert!(junk_presses(&j).contains(r#"Expand("*.tmp")"#) || j.groups[0].files.len() > junk_dialog::ROWS_PER_GROUP);
    j.update(J::Expand("*.tmp".into()));
    for scroll in [0.0, 480_000.0, 1_000_000.0] {
        j.update(J::Scrolled(scroll));
        let started = std::time::Instant::now();
        let image = draw(junk_dialog::view(&j, ctx(&en, true)), true);
        assert!(started.elapsed().as_secs() < 10, "drew far more than a screen");
        assert_eq!(image.width, 1000);
    }
}

/// Whatever the scroll and however much text stands above, every row that is on
/// screen is drawn, and never many more than a few screens of them.
#[test]
fn no_row_on_screen_is_left_out() {
    use junk_dialog::{ROW, window};
    let (rows, lead) = (20_000usize, 700.0f32);
    for view in [500.0f32, 700.0, 1200.0] {
        for text in [0.0, 90.0, lead] {
            for scroll in (0..1000).map(|i| i as f32 * 961.0) {
                let (first, last) = window(rows, 0.0, scroll, lead, view);
                // Up to 80 px of padding and heading stand between the text and the rows.
                for offset in [0.0, 80.0] {
                    let row_at = |y: f32| (((y - text - offset) / ROW).floor().max(0.0) as usize).min(rows - 1);
                    let (top, bottom) = (row_at(scroll), row_at(scroll + view));
                    assert!(first <= top && (bottom < last || last == rows), "{scroll} {text}: {first}..{last}");
                }
                assert!(last - first < 120, "{scroll}: {first}..{last}");
            }
        }
    }
}

/* ----------------------------------------------------------------- shred */

use shred_dialog::{Effect as ShredDo, Msg as S, Shred, Stage};

fn shred() -> Shred {
    Shred::new(&Settings::default(), 3)
}
fn listed(paths: &[&str]) -> Shred {
    let mut s = shred();
    s.update(S::Requested(paths.iter().map(|p| (*p).to_owned()).collect()));
    s
}
fn typed(s: &mut Shred, text: &str) {
    use iced::widget::text_editor::{Action, Edit};
    s.update(S::Typed(Action::Edit(Edit::Paste(Arc::new(text.to_owned())))));
    s.update(S::AddTyped);
}
fn preview(files: u64) -> ShredPreview {
    ShredPreview { files, bytes: files * MB, ..ShredPreview::default() }
}
fn confirmed(mut s: Shred, p: ShredPreview) -> Shred {
    assert!(matches!(s.update(S::Continue)[..], [ShredDo::Preview { .. }]));
    s.update(S::Previewed(3, Ok(p)));
    s
}
fn shred_presses(s: &Shred) -> String {
    let en = Catalog::load("en");
    pressable(shred_dialog::view(s, ctx(&en, true)), WINDOW)
}

#[test]
fn typed_paths_are_added_one_per_line_each_once() {
    let mut s = shred();
    typed(&mut s, "D:\\a.txt\n\n \"D:\\b c.txt\" \nd:\\A.TXT");
    assert_eq!(s.paths, [r"D:\a.txt", r"D:\b c.txt"]);
    s.update(S::Remove(r"D:\a.txt".into()));
    assert_eq!(s.paths, [r"D:\b c.txt"]);
}

#[test]
fn files_and_folders_are_chosen_or_dropped() {
    let mut s = shred();
    assert_eq!(s.update(S::ChooseFolders), [ShredDo::Pick { generation: 3, folders: true }]);
    assert!(s.busy() && s.update(S::ChooseFiles).is_empty(), "one chooser at a time");
    s.update(S::Picked(3, Ok(vec![r"D:\x".into(), r"D:\y".into()])));
    assert_eq!(s.update(S::ChooseFiles), [ShredDo::Pick { generation: 3, folders: false }]);
    s.update(S::Picked(3, Err("no shell".into())));
    assert_eq!(s.error.as_deref(), Some("no shell"));
    s.update(S::Drag(true));
    assert!(s.dragging);
    s.update(S::Dropped(r"D:\z".into()));
    assert_eq!((s.paths.len(), s.dragging), (3, false));
}

#[test]
fn nothing_joins_the_list_while_it_is_being_counted() {
    let mut s = listed(&[r"D:\a"]);
    s.update(S::Continue);
    s.update(S::Drag(true));
    s.update(S::Dropped(r"D:\never-counted".into()));
    s.update(S::Remove(r"D:\a".into()));
    assert_eq!((s.paths.as_slice(), s.dragging), (&[r"D:\a".to_owned()][..], false));
}

#[test]
fn what_will_be_destroyed_is_shown_before_anything_is() {
    let s = confirmed(listed(&[r"D:\a", r"D:\b"]), preview(1234));
    assert!(matches!(&s.stage, Stage::Confirm(p) if p.files == 1234));
    let presses = shred_presses(&s);
    assert!(presses.contains("Back") && presses.contains("Shred"), "{presses}");
    let mut back = s;
    back.update(S::Back);
    assert_eq!((&back.stage, back.paths.len()), (&Stage::Choose, 2));
}

#[test]
fn nothing_left_to_shred_cannot_be_shredded() {
    let refused = Some200 { items: vec![Held { path: r"C:\Windows".into(), reason: "protected".into() }], count: 1 };
    let mut s = confirmed(listed(&[r"C:\Windows"]), ShredPreview { refused, ..preview(0) });
    assert!(s.update(S::Shred).is_empty());
    assert_eq!(shred_presses(&s), "Back");
    let mut empty = shred();
    assert!(empty.update(S::Continue).is_empty());
}

/// Through the real count, on the real rules: Windows' own folder is refused
/// before it is opened, so its files are never listed as ones that would go.
#[test]
fn shred_never_previews_a_protected_path() {
    let windows = std::env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let guards = prune_core::clean::guards::CleanGuards::from_settings(&Settings::default(), None);
    let counted = prune_core::clean::shred_tool::preview(&[windows], &guards).unwrap();
    assert_eq!((counted.files, counted.bytes, counted.refused.count), (0, 0, 1));
}

#[test]
fn a_count_that_failed_goes_back_to_the_list() {
    let mut s = listed(&[r"D:\a"]);
    s.update(S::Continue);
    s.update(S::Previewed(3, Err("gone".into())));
    assert_eq!((&s.stage, s.error.as_deref()), (&Stage::Choose, Some("gone")));
    s.update(S::Continue);
    assert_eq!(s.error, None);
}

#[test]
fn the_paths_and_passes_are_what_was_confirmed() {
    let mut s = listed(&[r"D:\a"]);
    assert_eq!(s.passes, 1);
    s.update(S::Passes(3));
    let mut s = confirmed(s, preview(2));
    s.update(S::Passes(1));
    let started = s.update(S::Shred);
    assert_eq!(started, [ShredDo::Start { generation: 3, paths: vec![r"D:\a".into()], passes: 3 }]);
    assert_eq!(Shred::new(&settings(&[("overwritePasses", json!(3))]), 1).passes, 3);
}

#[test]
fn it_shows_how_far_it_is_and_stop_waits_for_the_truth() {
    let mut s = confirmed(listed(&[r"D:\a"]), preview(2));
    s.update(S::Shred);
    assert!(s.busy() && s.update(S::Close).is_empty());
    s.update(S::Progress(3, ShredProgress { files: 1, bytes: MB, path: r"D:\a\1".into() }));
    assert_eq!(s.progress.files, 1);
    assert_eq!(shred_presses(&s), "Stop");
    assert_eq!(s.update(S::Stop), [ShredDo::Stop]);
    assert_eq!(shred_presses(&s), "");
    let failed = Some200 { items: vec![Held { path: r"D:\a\2".into(), reason: "in use".into() }], count: 1 };
    let report = ShredReport { files: 1, bytes: MB, stopped: true, failed, ..ShredReport::default() };
    s.update(S::Finished(3, Ok(Box::new(report.clone()))));
    assert_eq!(s.stage, Stage::Done(Ok(Box::new(report))));
    assert_eq!(shred_presses(&s), "Close");
    assert_eq!(s.update(S::Close), [ShredDo::Close]);
}

#[test]
fn an_error_while_shredding_is_told() {
    let mut s = confirmed(listed(&[r"D:\a"]), preview(1));
    s.update(S::Shred);
    s.update(S::Finished(3, Err("disk".into())));
    assert_eq!(s.stage, Stage::Done(Err("disk".into())));
    assert!(!s.busy());
}

#[test]
fn a_path_from_explorer_only_fills_the_list() {
    let s = listed(&["\"D:\\a\""]);
    assert_eq!((s.paths.as_slice(), s.from_explorer, &s.stage), (&[r"D:\a".to_owned()][..], true, &Stage::Choose));
    let none = listed(&[" ", "\"\""]);
    assert!(none.paths.is_empty() && !none.from_explorer);
    assert!(!shred().from_explorer);
}

#[test]
fn a_path_from_explorer_joins_the_list_once() {
    let mut s = listed(&[r"D:\a"]);
    s.update(S::Requested(vec![r"d:\A".into(), r"D:\b".into()]));
    assert_eq!(s.paths, [r"D:\a", r"D:\b"]);
}

#[test]
fn a_path_from_explorer_takes_a_reader_back_to_choose() {
    let mut s = confirmed(listed(&[r"D:\a"]), preview(1));
    s.update(S::Requested(vec![r"D:\b".into()]));
    assert_eq!((&s.stage, s.paths.len()), (&Stage::Choose, 2));
}

#[test]
fn a_path_from_explorer_waits_for_a_running_shred_then_starts_a_new_list() {
    let mut s = listed(&[r"D:\a"]);
    s.update(S::Continue);
    s.update(S::Requested(vec![r"D:\b".into()]));
    assert_eq!((&s.stage, s.paths.len()), (&Stage::Checking, 1), "the count is about the list it was given");
    s.update(S::Previewed(3, Ok(preview(1))));
    assert_eq!((&s.stage, s.paths.len()), (&Stage::Choose, 2));
    let mut s = confirmed(s, preview(2));
    s.update(S::Shred);
    s.update(S::Requested(vec![r"D:\c".into()]));
    assert_eq!((&s.stage, s.paths.len()), (&Stage::Running, 2));
    s.update(S::Finished(3, Ok(Box::default())));
    assert_eq!((&s.stage, s.paths.as_slice()), (&Stage::Choose, &[r"D:\c".to_owned()][..]));
}

/* ------------------------------------------------------------------ wipe */

use wipe_dialog::{Effect as WipeDo, Msg as W, Wipe};

fn disks() -> Vec<FixedDrive> {
    let disk = |d: &str, label: &str| FixedDrive {
        drive: d.into(),
        label: label.into(),
        total_bytes: 500 * GB,
        free_bytes: 100 * GB,
    };
    vec![disk("C:", "Windows"), disk("D:", "")]
}
fn estimate(drive: &str) -> WipeEstimate {
    WipeEstimate {
        drive: drive.into(),
        free_bytes: 100 * GB,
        total_bytes: 500 * GB,
        reserve_bytes: 5 * GB,
        passes: 1,
        pattern: Pattern::Zeros,
        bytes_to_write: 95 * GB,
        total_bytes_to_write: 95 * GB,
        bytes_per_second: 100 * MB,
        seconds: 5400,
    }
}
/// Opened with these settings on a PC with these disks, not yet measured.
fn wipe(s: &Settings, drives: Vec<FixedDrive>) -> (Wipe, Vec<WipeDo>) {
    let (mut w, first) = Wipe::new(s, 5);
    assert_eq!(first, [WipeDo::LoadDrives { generation: 5 }]);
    let asked = w.update(W::Drives(5, drives, "C:".into()));
    (w, asked)
}
fn measured(s: &Settings) -> Wipe {
    let mut w = wipe(s, disks()).0;
    w.update(W::Measured(5, 1, Ok(estimate("C:"))));
    w
}
fn facts(w: &Wipe) -> Vec<String> {
    let en = Catalog::load("en");
    wipe_dialog::facts(w, &ctx(&en, true))
}
fn wipe_presses(w: &Wipe) -> String {
    let en = Catalog::load("en");
    pressable(wipe_dialog::view(w, ctx(&en, true)), WINDOW)
}

#[test]
fn the_wipe_starts_on_the_profile_drive_or_the_one_remembered() {
    let (w, asked) = wipe(&Settings::default(), disks());
    assert_eq!(w.selected(), Some("C:"));
    assert_eq!(asked, [WipeDo::Measure { generation: 5, ask: 1, drive: Some("C:".into()), passes: 1 }]);
    let (w, _) = wipe(&settings(&[("wipeDrive", json!("D:")), ("wipePasses", json!(3))]), disks());
    assert_eq!((w.selected(), w.passes), (Some("D:"), 3));
    assert!(wipe_presses(&w).contains(r#"Drive("C:")"#));
}

#[test]
fn one_drive_is_no_choice_and_none_listed_still_works() {
    let (w, _) = wipe(&Settings::default(), disks()[..1].to_vec());
    assert!(!wipe_presses(&w).contains("Drive("));
    let mut w = Wipe::new(&Settings::default(), 5).0;
    let asked = w.update(W::Drives(5, vec![], String::new()));
    assert_eq!(asked, [WipeDo::Measure { generation: 5, ask: 1, drive: None, passes: 1 }]);
    w.update(W::Measured(5, 1, Ok(estimate("C:"))));
    assert_eq!(w.update(W::Confirm), [WipeDo::Add { drive: None, passes: 1 }]);
}

#[test]
fn picking_a_drive_measures_it_and_a_late_answer_about_the_other_is_dropped() {
    let mut w = wipe(&Settings::default(), disks()).0;
    let asked = w.update(W::Drive("D:".into()));
    assert_eq!(asked, [WipeDo::Measure { generation: 5, ask: 2, drive: Some("D:".into()), passes: 1 }]);
    w.update(W::Measured(5, 1, Ok(estimate("C:"))));
    assert_eq!(w.estimate, None);
    assert!(w.blocked() && w.update(W::Confirm).is_empty(), "that drive is not measured yet");
    w.update(W::Measured(5, 2, Ok(estimate("D:"))));
    assert_eq!(w.update(W::Confirm), [WipeDo::Add { drive: Some("D:".into()), passes: 1 }]);
}

#[test]
fn passes_scale_the_numbers_without_measuring_again() {
    let mut w = measured(&Settings::default());
    assert_eq!(facts(&w)[1], "About 95 GB will be written.");
    assert_eq!(
        facts(&w)[2],
        "Roughly 1 h 30 min, from a one-second write test at 100 MB/s. The drive slows as it fills, so it can take longer."
    );
    assert!(w.update(W::Passes(3)).is_empty());
    assert_eq!(facts(&w)[1], "About 285 GB will be written.");
    assert!(facts(&w)[2].starts_with("Roughly 4 h 30 min"));
    assert_eq!(facts(&w)[3], "5 GB always stays free so Windows keeps working.");
}

#[test]
fn a_full_drive_has_no_time_to_give() {
    let mut w = wipe(&Settings::default(), disks()).0;
    w.update(W::Measured(5, 1, Ok(WipeEstimate { bytes_to_write: 0, seconds: 0, ..estimate("C:") })));
    assert_eq!(facts(&w).len(), 3);
}

#[test]
fn the_profile_drive_is_kept_as_no_choice() {
    let mut w = measured(&settings(&[("wipeDrive", json!("C:"))]));
    assert_eq!(w.update(W::Confirm), [WipeDo::Add { drive: None, passes: 1 }]);
    assert_eq!(w.update(W::Cancel), [WipeDo::Cancel]);
}

#[test]
fn a_drive_that_could_not_be_measured_cannot_be_wiped() {
    let mut w = wipe(&Settings::default(), disks()).0;
    assert_eq!(facts(&w), ["Measuring the drive\u{2026}"]);
    w.update(W::Measured(5, 1, Err("read only".into())));
    assert_eq!(facts(&w), ["Couldn't measure the drive: read only"]);
    assert!(w.blocked() && !wipe_presses(&w).contains("Confirm"));
}

/* -------------------------------------------------------- through the app */

const RULES: &str = r#"[
 {"id":"temp","category":"Windows","name":"Temp files","paths":["C:\\d\\*"]},
 {"id":"wipe","category":"Windows","name":"Free space","actions":[{"type":"wipe.freespace"}],"confirmEveryTime":true}]"#;

fn app() -> App {
    let mut app = App::new(Startup::default());
    drop(app.update(Message::Navigate(Screen::DeepClean)));
    clean(
        &mut app,
        deep_clean::Msg::Listed(Arc::new(Listed { rules: Ok(parse_rules(RULES).unwrap()), memory: Memory::default() })),
    );
    app
}
fn clean(app: &mut App, msg: deep_clean::Msg) {
    drop(app.update(Message::DeepClean(msg)));
}
fn modal(app: &mut App, msg: ModalMsg) {
    drop(app.update(Message::Modal(msg)));
}
fn escape(app: &mut App) {
    drop(app.update(Message::Key(prune_app::app::KeyInput::named("Escape"))));
}

#[test]
fn the_wipe_is_asked_about_every_time_and_ticked_only_on_yes() {
    let mut app = app();
    clean(&mut app, deep_clean::Msg::ClearSelection);
    for _ in 0..2 {
        clean(&mut app, deep_clean::Msg::Toggle("wipe".into()));
        assert!(matches!(app.modal(), Some(Modal::Wipe(_))));
        assert!(!app.deep_clean().selected.contains("wipe"));
        escape(&mut app);
        assert!(app.modal().is_none() && app.deep_clean().warning().is_none());
        assert!(!app.deep_clean().selected.contains("wipe"));

        clean(&mut app, deep_clean::Msg::Toggle("wipe".into()));
        let Some(Modal::Wipe(w)) = app.modal() else { panic!("no question") };
        let g = w.generation;
        modal(&mut app, ModalMsg::Wipe(W::Drives(g, disks(), "C:".into())));
        modal(&mut app, ModalMsg::Wipe(W::Drive("D:".into())));
        modal(&mut app, ModalMsg::Wipe(W::Passes(3)));
        // The second time D: is the remembered one, so it was the first asked about.
        for ask in [1, 2] {
            modal(&mut app, ModalMsg::Wipe(W::Measured(g, ask, Ok(estimate("D:")))));
        }
        modal(&mut app, ModalMsg::Wipe(W::Confirm));
        assert!(app.modal().is_none() && app.deep_clean().selected.contains("wipe"));
        let rest = &app.settings().rest;
        assert_eq!((&rest["wipeDrive"], &rest["wipePasses"]), (&json!("D:"), &json!(3)));
        clean(&mut app, deep_clean::Msg::Toggle("wipe".into()));
        assert!(!app.deep_clean().selected.contains("wipe") && app.modal().is_none(), "clearing it asks nothing");
    }
}

#[test]
fn a_stale_answer_from_a_closed_dialog_is_dropped() {
    let mut app = app();
    clean(&mut app, deep_clean::Msg::OpenJunk);
    let Some(Modal::Junk(old)) = app.modal() else { panic!("no dialog") };
    let old = old.generation;
    escape(&mut app);
    assert!(app.modal().is_none());
    modal(&mut app, ModalMsg::Junk(J::Event(old, JunkEvent::Files(found()))));
    assert!(app.modal().is_none());
    clean(&mut app, deep_clean::Msg::OpenJunk);
    modal(&mut app, ModalMsg::Junk(J::Event(old, JunkEvent::Files(found()))));
    modal(&mut app, ModalMsg::Junk(J::Drives(old, vec![drive("C:", "", true, false)])));
    let Some(Modal::Junk(new)) = app.modal() else { panic!("no dialog") };
    assert!(new.generation != old && new.groups.is_empty() && new.drives.is_empty());

    escape(&mut app);
    clean(&mut app, deep_clean::Msg::OpenShred);
    let Some(Modal::Shred(s)) = app.modal() else { panic!("no dialog") };
    let old = s.generation;
    escape(&mut app);
    drop(app.open_shred(vec![r"D:\a".into()]));
    modal(&mut app, ModalMsg::Shred(S::Continue));
    modal(&mut app, ModalMsg::Shred(S::Previewed(old, Ok(preview(9)))));
    let Some(Modal::Shred(s)) = app.modal() else { panic!("no dialog") };
    assert_eq!(s.stage, Stage::Checking, "a count of another list is not this one's");
}

#[test]
fn a_file_dropped_on_the_window_goes_to_the_open_shred_dialog() {
    let mut app = app();
    clean(&mut app, deep_clean::Msg::OpenShred);
    drop(app.update(Message::DropHover(true)));
    let Some(Modal::Shred(s)) = app.modal() else { panic!("no dialog") };
    assert!(s.dragging);
    drop(app.update(Message::FileDropped(r"D:\a.txt".into())));
    let Some(Modal::Shred(s)) = app.modal() else { panic!("no dialog") };
    assert_eq!((s.paths.as_slice(), s.dragging), (&[r"D:\a.txt".to_owned()][..], false));
    // Explorer's request while it is open joins the same dialog.
    drop(app.open_shred(vec![r"D:\b.txt".into()]));
    let Some(Modal::Shred(s)) = app.modal() else { panic!("no dialog") };
    assert_eq!(s.paths.len(), 2);
}

#[test]
fn a_junk_removal_offers_undo_and_the_undo_refills_the_list() {
    let mut app = app();
    clean(&mut app, deep_clean::Msg::OpenJunk);
    let Some(Modal::Junk(j)) = app.modal() else { panic!("no dialog") };
    let g = j.generation;
    let send = |app: &mut App, m: J| modal(app, ModalMsg::Junk(m));
    send(&mut app, J::ToggleDrive("D:".into()));
    send(&mut app, J::Scan);
    send(&mut app, J::Event(g, JunkEvent::Files(found())));
    send(&mut app, J::Event(g, JunkEvent::ScanDone(JunkScan { offered: 3, ..JunkScan::default() })));
    send(&mut app, J::Ask);
    send(&mut app, J::Remove);
    let kept = Held { path: r"D:\Work\a.tmp".into(), reason: "in use".into() };
    send(&mut app, J::Event(g, removal(1, vec![kept], Some(r"C:\q\1"))));
    let mut said: Vec<_> = app.toasts().list().iter().map(|t| (t.message.clone(), t.action.clone())).collect();
    said.reverse();
    assert_eq!(said[0].0, "Removed 1 junk file. Moved 1 MB to Quarantine. The space comes back when you empty it.");
    assert_eq!(said[0].1.as_ref().unwrap().1, ToastAction::Undo(vec![r"C:\q\1".into()]));
    assert_eq!(said[1].0, "1 file was left where it is.");
    let back = prune_app::uninstall::flow::Restored { restored: vec![r"C:\q\1".into()], ..Default::default() };
    drop(app.update(Message::Undone(back, 1)));
    let Some(Modal::Junk(j)) = app.modal() else { panic!("no dialog") };
    assert_eq!((j.found().0, j.chosen().0), (3, 1));
}

#[test]
fn edit_patterns_opens_settings_and_closes_the_dialog() {
    let mut app = app();
    clean(&mut app, deep_clean::Msg::OpenJunk);
    modal(&mut app, ModalMsg::Junk(J::EditPatterns));
    assert!(app.modal().is_none());
    assert_eq!(app.screen(), Screen::Settings);
}

#[test]
fn neither_tool_is_a_rule_that_could_be_ticked_into_a_clean() {
    let shipped = prune_core::clean::rules::load_builtin().unwrap();
    assert!(shipped.iter().all(|r| !r.id.contains("shred") && r.id != prune_core::clean::junk::JUNK_RULE_ID));
}

/* --------------------------------------------------------------- pictures */

/// Every state of every dialog in every language, drawn: nothing panics, and
/// each dialog's safe way out can be pressed whatever the length of its words.
#[test]
fn every_state_draws_in_every_language_with_its_way_out_on_screen() {
    let states = pictures();
    for code in LANGUAGES {
        let catalog = Catalog::load(code);
        for (name, one, out) in &states {
            let presses = pressable_every(one.view(ctx(&catalog, true)), Size::new(720.0, 620.0), 14);
            assert!(out.is_empty() || presses.contains(out), "{code} {name}: no {out} in {presses}");
        }
    }
}

fn pictures() -> Vec<(&'static str, Modal, &'static str)> {
    let drives =
        vec![drive("C:", "Windows", true, false), drive("D:", "Games", false, false), drive("E:", "", false, true)];
    let mut idle = junk();
    idle.update(J::Drives(7, drives.clone()));
    let mut scanning = idle.clone();
    scanning.update(J::ToggleDrive("D:".into()));
    scanning.update(J::Typed(r"D:\Downloads".into()));
    scanning.update(J::AddTyped);
    scanning.update(J::Scan);
    on(&mut scanning, JunkEvent::Progress(JunkProgress { dirs: 90, entries: 12_345, matches: 0 }));
    let skipped = Skipped { recent: 4, executable: 2, protected_folders: 3, ..Skipped::default() };
    let mut done = scanned(idle.clone(), found(), JunkScan { skipped, ..JunkScan::default() });
    let results = done.clone();
    done.update(J::Ask);
    let refused = Some200 { items: vec![Held { path: r"C:\Windows".into(), reason: "Windows".into() }], count: 1 };
    let mut shredding = confirmed(listed(&[r"D:\Old\a.docx"]), preview(12));
    shredding.update(S::Shred);
    shredding.update(S::Progress(3, ShredProgress { files: 4, bytes: 9 * MB, path: r"D:\Old\a.docx".into() }));
    let mut shredded = shredding.clone();
    let report = ShredReport { files: 11, bytes: 40 * MB, failed: refused.clone(), ..ShredReport::default() };
    shredded.update(S::Finished(3, Ok(Box::new(report))));
    let j = |j: Junk| Modal::Junk(Box::new(j));
    let s = |s: Shred| Modal::Shred(Box::new(s));
    vec![
        ("junk-idle", j(idle), "Close"),
        ("junk-scanning", j(scanning), "Stop"),
        ("junk-results", j(results), "Close"),
        ("junk-confirm", j(done), "CancelAsk"),
        ("shred-choose", s(listed(&[r"D:\Old\a.docx", r"D:\Old\Photos"])), ""),
        ("shred-confirm", s(confirmed(listed(&[r"D:\Old"]), ShredPreview { refused, ..preview(1234) })), "Back"),
        ("shred-running", s(shredding), "Stop"),
        ("shred-done", s(shredded), "Close"),
        ("wipe", Modal::Wipe(Box::new(measured(&Settings::default()))), ""),
    ]
}

/// `PRUNE_RENDER_DIR=<folder>` writes a picture of each state to look at.
#[test]
fn pictures_of_the_dialogs() {
    let folder = std::env::var_os("PRUNE_RENDER_DIR");
    for code in ["en", "el", "ar"] {
        let catalog = Catalog::load(code);
        for dark in [true, false] {
            for (name, one, _) in &pictures() {
                let image = draw(
                    iced::widget::container(one.view(ctx(&catalog, dark)))
                        .padding(24)
                        .center(iced::Length::Fill)
                        .into(),
                    dark,
                );
                assert!(image.rgba.chunks(4).any(|px| px != &image.rgba[..4]), "{name} drew nothing");
                if let Some(folder) = &folder {
                    let file = format!("{name}-{code}-{}.png", if dark { "dark" } else { "light" });
                    write_png(&std::path::Path::new(folder).join(file), &image).unwrap();
                }
            }
        }
    }
}
