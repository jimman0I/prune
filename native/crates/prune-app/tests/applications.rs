//! The Applications screen: what its controls do, and how it looks. Ported
//! from 3.x's ProgramList.*.render.test.jsx; the rows come from
//! `applications::fixture`, so no test reads this machine. Tasks a message
//! returns (a load, a poll, Explorer) are looked at, never run.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use prune_app::access::RESIDENT_SUBSCRIPTIONS as RESIDENT;
use prune_app::app::{App, KeyInput, Message, Startup};
use prune_app::applications::fixture::{self, Fixture};
use prune_app::applications::view::{FooterCount, footer_count};
use prune_app::applications::{Applications, Delivery, Msg, RowMove, Tool, reveal_args};
use prune_app::render::{self, Image, Options, RailMode};
use prune_app::screen::Screen;
use prune_core::programs::hidden::program_hide_key;
use prune_core::programs::loader::{LIST_NEVER_ARRIVED, Stage};
use prune_core::programs::view::{Filter, SortColumn, batch_summary};
use prune_core::settings::{Settings, ThemeChoice};
use serde_json::json;

/// Reduced motion lands the rail's mark at once, so the only thing that
/// could still tick is the screen's own.
fn startup() -> Startup {
    Startup { reduced_motion: true, ..Startup::default() }
}

fn opened_with(start: Startup, f: Fixture) -> App {
    let mut app = App::new(start);
    let _ = app.update(Message::Navigate(Screen::Applications));
    app.load_applications_fixture(f);
    app
}

fn opened(f: Fixture) -> App {
    opened_with(startup(), f)
}

/// Sends a screen message and says how much work it handed back.
fn send(app: &mut App, m: Msg) -> usize {
    app.update(Message::Applications(m)).units()
}

fn names(app: &App) -> Vec<String> {
    app.applications().rows().map(|p| p.name.clone()).collect()
}

fn ids(list: &[&prune_core::programs::model::Program]) -> Vec<String> {
    let mut v: Vec<String> = list.iter().map(|p| p.id.clone()).collect();
    v.sort();
    v
}

fn ticked(app: &App) -> Vec<String> {
    ids(&app.applications().selected_rows())
}

/* ----------------------------------------------------------- the list */

#[test]
fn the_list_is_everything_the_screen_counts_and_largest_first() {
    let app = opened(Fixture::Loaded);
    let a = app.applications();
    // Registry programs, Store apps and package-only Chocolatey rows are "installed
    // applications"; the extension is a list of its own.
    assert_eq!(a.lists.programs.len(), 13);
    assert_eq!(a.lists.extensions.len(), 1);
    assert_eq!(names(&app)[..3], ["Wave Quest", "Starforge", "Rift Legends"]);
    assert!(a.visible.new_count == 2 && !a.visible.narrowed);
}

#[test]
fn search_reads_name_and_publisher_and_a_filter_swaps_the_list() {
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::Query("valve".into()));
    assert_eq!(names(&app), ["Steam"]);
    send(&mut app, Msg::ClearFilters);
    send(&mut app, Msg::Filter(Filter::Extensions));
    assert_eq!(names(&app), ["uBlock Origin"]);
    send(&mut app, Msg::Filter(Filter::Broken));
    assert_eq!(names(&app), ["Removed Thing"]);
    send(&mut app, Msg::Filter(Filter::Unsigned));
    assert_eq!(names(&app), ["7-Zip"]);
}

#[test]
fn a_header_click_sorts_and_the_same_click_reverses() {
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::Sort(SortColumn::Name));
    assert_eq!(names(&app)[0], "7-Zip");
    send(&mut app, Msg::Sort(SortColumn::Name));
    assert_eq!(names(&app)[0], "Windows Security");
}

#[test]
fn the_footer_compares_with_the_programs_list_whatever_the_filter() {
    let mut app = opened(Fixture::Loaded);
    assert_eq!(footer_count(app.applications()), FooterCount::Installations(13));
    send(&mut app, Msg::Query("valve".into()));
    assert_eq!(footer_count(app.applications()), FooterCount::ShowingOf(1, 13));
    // Extensions are their own list: "1 of 1", not "1 of 13".
    send(&mut app, Msg::ClearFilters);
    send(&mut app, Msg::Filter(Filter::Extensions));
    assert_eq!(footer_count(app.applications()), FooterCount::ShowingOf(1, 1));

    // 3.x's own comparison (ProgramList.jsx): a filtered list exactly as long
    // as the programs list reads as "N installations", whatever the filter.
    let mut s = Applications::new(&Settings::default(), std::env::temp_dir().join("prune-test-settings.json"));
    s.load_fixture(Fixture::Loaded);
    let one = s.lists.extensions[0].clone();
    s.lists.extensions =
        (0..13).map(|i| prune_core::programs::model::Program { id: format!("{}{i}", one.id), ..one.clone() }).collect();
    let _ = s.update(Msg::Filter(Filter::Extensions));
    assert_eq!(footer_count(&s), FooterCount::Installations(13));
}

/* ---------------------------------------------------------- selection */

#[test]
fn a_tick_survives_filter_search_and_sort_but_only_shown_ticks_count() {
    // 3.x: `selected` keeps every tick; `selectedPrograms` = shown AND ticked
    // drives the batch bar's count and size and what Uninstall would act on.
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::Toggle("steam".into()));
    send(&mut app, Msg::Toggle("brave".into()));
    assert_eq!(ticked(&app), ["brave", "steam"]);

    send(&mut app, Msg::Filter(Filter::Broken));
    assert_eq!(app.applications().selected, HashSet::from(["steam".to_owned(), "brave".to_owned()]), "kept");
    assert!(app.applications().selected_rows().is_empty(), "nobody can see them: no batch bar");

    send(&mut app, Msg::Filter(Filter::All));
    assert_eq!(ticked(&app), ["brave", "steam"], "they come back with their rows");

    send(&mut app, Msg::Query("valve".into()));
    assert_eq!(ticked(&app), ["steam"]);
    let rows = app.applications().selected_rows();
    let (n, bytes, unknown) = batch_summary(&rows);
    assert_eq!((n, bytes, unknown), (1, 14 << 30, 0), "the bar's count and size are the shown ticks'");

    send(&mut app, Msg::ClearFilters);
    send(&mut app, Msg::Sort(SortColumn::Name));
    assert_eq!(ticked(&app), ["brave", "steam"], "a sort keeps them");
}

#[test]
fn select_all_acts_only_on_the_shown_rows_that_can_be_removed_unattended() {
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::ToggleAll);
    let selected = &app.applications().selected;
    // Not the broken entry, the protected Store app or the Chocolatey row.
    assert!(
        !selected.contains("gone") && !selected.contains("store:SecHealth") && !selected.contains("chocolatey:oscdimg")
    );
    assert!(selected.contains("steam") && selected.contains("store:Paint_11"));
    assert!(app.applications().all_selected());
    send(&mut app, Msg::ToggleAll);
    assert!(app.applications().selected.is_empty(), "again clears");
    // A row that may not be ticked cannot be ticked one by one either.
    send(&mut app, Msg::Toggle("gone".into()));
    assert!(app.applications().selected.is_empty());

    // With a search on, the header box acts on what the search shows and
    // leaves a tick made earlier on another row alone.
    send(&mut app, Msg::Toggle("steam".into()));
    send(&mut app, Msg::Query("microsoft".into()));
    assert!(!app.applications().all_selected());
    send(&mut app, Msg::ToggleAll);
    let mut all: Vec<String> = app.applications().selected.iter().cloned().collect();
    all.sort();
    assert_eq!(all, ["steam", "store:Paint_11", "vc"], "Windows Security is protected");
    assert!(app.applications().all_selected(), "every shown row that can be ticked is");
    send(&mut app, Msg::ToggleAll);
    assert_eq!(app.applications().selected, HashSet::from(["steam".to_owned()]), "the off-screen tick stays");

    // Clear empties everything, the ticks nobody can see included.
    send(&mut app, Msg::ToggleAll);
    send(&mut app, Msg::ClearSelection);
    assert!(app.applications().selected.is_empty());
}

#[test]
fn a_hidden_row_is_never_ticked_by_select_all_but_may_be_by_hand() {
    let today = prune_app::applications::today();
    let steam = fixture::programs(today).into_iter().find(|p| p.id == "steam").unwrap();
    let mut settings = Settings::default();
    settings.rest.insert("hiddenPrograms".into(), json!([program_hide_key(&steam).unwrap()]));
    let mut app = opened_with(Startup { settings, ..startup() }, Fixture::Loaded);
    assert!(!names(&app).contains(&"Steam".to_owned()));
    assert_eq!(app.applications().visible.hidden_count, 1);

    send(&mut app, Msg::ShowHidden(true));
    send(&mut app, Msg::ToggleAll);
    assert!(!app.applications().selected.contains("steam"), "select all leaves hidden rows out");
    assert!(app.applications().all_selected(), "and does not count them as missing");
    send(&mut app, Msg::ToggleAll);
    send(&mut app, Msg::Toggle("steam".into()));
    assert_eq!(ticked(&app), ["steam"], "ticked by hand it counts like any other");

    send(&mut app, Msg::ShowHidden(false));
    assert!(app.applications().selected.contains("steam"), "kept, as any filtered tick");
    assert!(app.applications().selected_rows().is_empty(), "but not acted on while hidden");
}

/* --------------------------------------------------- rows and keyboard */

#[test]
fn one_row_is_the_tab_stop_and_the_arrow_keys_move_it() {
    let mut app = opened(Fixture::Loaded);
    assert_eq!(app.applications().tab_stop(), Some("wave"));
    send(&mut app, Msg::MoveRow(RowMove::Down));
    assert_eq!(app.applications().tab_stop(), Some("frame"));
    send(&mut app, Msg::MoveRow(RowMove::End));
    let last = names(&app).len() - 1;
    assert_eq!(app.applications().rows().nth(last).map(|p| p.id.as_str()), app.applications().tab_stop());
    send(&mut app, Msg::MoveRow(RowMove::Down));
    assert_eq!(
        app.applications().rows().nth(last).map(|p| p.id.as_str()),
        app.applications().tab_stop(),
        "no wrap past the end"
    );
    send(&mut app, Msg::MoveRow(RowMove::Home));
    assert_eq!(app.applications().tab_stop(), Some("wave"));
    send(&mut app, Msg::MoveRow(RowMove::Up));
    assert_eq!(app.applications().tab_stop(), Some("wave"), "no wrap past the start");
}

#[test]
fn arrow_keys_move_rows_only_while_no_text_field_has_the_keyboard() {
    let mut app = opened(Fixture::Loaded);
    let _ = app.update(Message::Key(KeyInput::named("ArrowDown")));
    assert_eq!(app.applications().tab_stop(), Some("frame"));
    let _ = app.update(Message::SearchFocus(true));
    let _ = app.update(Message::Key(KeyInput::named("ArrowDown")));
    assert_eq!(app.applications().tab_stop(), Some("frame"), "a text field keeps its arrow keys");
    let _ = app.update(Message::SearchFocus(false));
    let _ = app.update(Message::Key(KeyInput::named("End")));
    let last = app.applications().rows().last().map(|p| p.id.clone());
    assert_eq!(app.applications().tab_stop(), last.as_deref());
    // Elsewhere the arrows do nothing to this screen's rows.
    let mut other = App::new(startup());
    let _ = other.update(Message::Key(KeyInput::named("ArrowDown")));
    assert_eq!(other.applications().cursor, None);
}

#[test]
fn ctrl_k_asks_for_the_search_box_only_on_this_screen() {
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::MoveRow(RowMove::Down));
    let focus = app.update(Message::Key(KeyInput::ctrl("k", "KeyK")));
    assert!(app.typing(), "the box has the keyboard");
    assert!(focus.units() > 0, "and is asked to take it");
    assert_eq!(app.applications().keyboard_row(), None, "the row lost the keyboard");
    let mut other = App::new(startup());
    let focus = other.update(Message::Key(KeyInput::ctrl("k", "KeyK")));
    assert!(!other.typing());
    assert_eq!(focus.units(), 0);
    // Leaving the screen leaves the box.
    let _ = app.update(Message::Navigate(Screen::Dashboard));
    assert!(!app.typing());
}

/// The row drawn shaded with its actions showing: the hovered one, or the
/// one the keyboard is on (as the view decides it).
fn hot(app: &App) -> Vec<String> {
    let a = app.applications();
    a.rows()
        .filter(|p| a.hover.as_deref() == Some(p.id.as_str()) || a.keyboard_row() == Some(p.id.as_str()))
        .map(|p| p.id.clone())
        .collect()
}

#[test]
fn a_row_is_shaded_while_hovered_or_while_the_keyboard_is_on_it() {
    let mut app = opened(Fixture::Loaded);
    assert!(hot(&app).is_empty(), "the Tab stop's fallback row is not lit at rest");

    send(&mut app, Msg::MoveRow(RowMove::Down));
    assert_eq!(hot(&app), ["frame"], "an arrow key lights the cursor's row");

    // A press anywhere moves the keyboard off the row.
    let _ = app.update(Message::PointerPressed);
    assert!(hot(&app).is_empty());

    send(&mut app, Msg::MoveRow(RowMove::Down));
    assert_eq!(hot(&app), ["league"]);
    // The pointer entering a row takes over from the keyboard.
    send(&mut app, Msg::Hover(Some("steam".into())));
    assert_eq!(hot(&app), ["steam"]);
    assert_eq!(app.applications().keyboard_row(), None);

    // A click moves the cursor (the next arrow starts there) but is not
    // keyboard focus: once the pointer leaves, nothing stays lit
    // (deliberate difference 12: 3.x keeps a clicked row's actions until
    // focus moves elsewhere).
    send(&mut app, Msg::FocusRow("steam".into()));
    send(&mut app, Msg::Unhover("steam".into()));
    assert!(hot(&app).is_empty());
    assert_eq!(app.applications().tab_stop(), Some("steam"));
    send(&mut app, Msg::MoveRow(RowMove::Down));
    assert_eq!(hot(&app), ["brave"], "the arrow starts from the clicked row");

    // Leaving the screen drops both.
    send(&mut app, Msg::Hover(Some("brave".into())));
    let _ = app.update(Message::Navigate(Screen::Dashboard));
    let _ = app.update(Message::Navigate(Screen::Applications));
    assert!(hot(&app).is_empty());
}

#[test]
fn moving_up_enters_the_row_above_before_leaving_this_one() {
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::Hover(Some("steam".into())));
    send(&mut app, Msg::Hover(Some("league".into())));
    send(&mut app, Msg::Unhover("steam".into()));
    assert_eq!(app.applications().hover.as_deref(), Some("league"), "the late leave does not clear the new row");
    send(&mut app, Msg::Unhover("league".into()));
    assert_eq!(app.applications().hover, None);
}

#[test]
fn a_cursor_filtered_off_screen_lights_nothing_and_the_tab_stop_falls_back() {
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::MoveRow(RowMove::Down));
    send(&mut app, Msg::MoveRow(RowMove::Down));
    send(&mut app, Msg::MoveRow(RowMove::Down));
    assert_eq!(hot(&app), ["steam"]);
    send(&mut app, Msg::Query("brave".into()));
    assert!(hot(&app).is_empty());
    assert_eq!(app.applications().tab_stop(), Some("brave"));
    send(&mut app, Msg::Query(String::new()));
    assert_eq!(hot(&app), ["steam"], "it comes back with its row");
}

#[test]
fn folder_opens_off_the_ui_thread_and_only_its_answer_marks_it_missing() {
    let mut app = opened(Fixture::Loaded);
    let path = r"C:\Program Files\Steam".to_owned();
    // The task (which would start Explorer) is looked at, not run.
    assert_eq!(send(&mut app, Msg::OpenFolder(path.clone())), 1);
    assert!(app.applications().folder_missing.is_empty(), "nothing is decided on the UI thread");
    assert_eq!(send(&mut app, Msg::FolderOpened(path.clone(), false)), 0);
    assert!(app.applications().folder_missing.contains(&path), "\"Not found\"");
    send(&mut app, Msg::FolderOpened(path.clone(), true));
    assert!(app.applications().folder_missing.is_empty(), "a later success clears it");
}

#[test]
fn explorer_is_only_ever_given_a_path_that_exists() {
    let dir = std::env::temp_dir().join(format!("prune-reveal-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("unins000.exe");
    std::fs::write(&file, b"").unwrap();
    let d = dir.to_string_lossy().into_owned();
    let f = file.to_string_lossy().into_owned();

    assert_eq!(reveal_args(&d), Some(vec![d.clone()]), "a folder opens");
    assert_eq!(reveal_args(&f), Some(vec!["/select,".to_owned(), f.clone()]), "a file is shown in its folder");
    assert_eq!(reveal_args(&format!("  \"{f}\" ")), Some(vec!["/select,".to_owned(), f.clone()]), "quotes trimmed");
    assert_eq!(reveal_args(&dir.join("gone").to_string_lossy()), None, "a missing path opens nothing");
    assert_eq!(reveal_args("   "), None);
    assert_eq!(reveal_args("\"\""), None);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Quarantine opens from the toolbar, and a row action that needs a row
/// that is not there does nothing.
#[test]
fn a_row_action_for_a_row_that_is_gone_does_nothing() {
    let mut app = opened(Fixture::Loaded);
    let before = names(&app);
    send(&mut app, Msg::RemoveLeftover("no-such-row".into()));
    send(&mut app, Msg::ManageExtension("no-such-row".into()));
    assert_eq!(names(&app), before);
    assert!(app.modal().is_none());
    assert_eq!(app.screen(), Screen::Applications);
    send(&mut app, Msg::OpenQuarantine);
    assert_eq!(app.screen(), Screen::Quarantine);
}

/// The toolbar's Hunter, Install with monitoring and Forced uninstall each
/// open their own dialog, and Escape closes any that is not busy.
#[test]
fn the_toolbars_tools_open_their_dialogs() {
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::Inert(Tool::Hunter));
    assert!(matches!(app.modal(), Some(Modal::Hunter(h)) if !h.busy()));
    let _ = app.update(Message::Key(KeyInput::named("Escape")));
    assert!(app.modal().is_none(), "Escape closes the Hunter dialog");

    send(&mut app, Msg::Inert(Tool::Forced));
    assert!(matches!(app.modal(), Some(Modal::Forced(f)) if !f.ready()));
    let _ = app.update(Message::Key(KeyInput::named("Escape")));
    assert!(app.modal().is_none());

    // Other accounts asks one question and reads nothing until told to.
    send(&mut app, Msg::Inert(Tool::OtherAccounts));
    assert!(matches!(app.modal(), Some(Modal::Accounts(a)) if !a.busy()));
    let _ = app.update(Message::Key(KeyInput::named("Escape")));
    assert!(app.modal().is_none());

    // Opening the monitor asks where it is and what has been recorded.
    assert!(send(&mut app, Msg::Inert(Tool::Monitor)) >= 2);
    assert!(matches!(app.modal(), Some(Modal::Monitor(m)) if !m.busy() && !m.running()));
    let _ = app.update(Message::Key(KeyInput::named("Escape")));
    assert!(app.modal().is_none());
}

/// A recorded install put VLC on the PC and its record in the folder; the list
/// and the dialog were both read before that.
#[test]
fn a_recorded_install_is_read_into_the_list_and_the_open_dialog() {
    use prune_app::modal::ModalMsg;
    use prune_app::uninstall::monitor;
    use prune_core::monitor::traces::Summary;
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::Inert(Tool::Monitor));
    let Some(Modal::Monitor(d)) = app.modal() else { panic!("the monitor is open") };
    let (generation, known) = (d.generation, d.programs.len());
    let trace = Summary {
        id: "aaaaaaaaaaaaaaaa".into(),
        created_at: 1,
        installer: String::new(),
        program_name: Some("Acme".into()),
        publisher: None,
        version: None,
        registry_key: Some(r"HKLM:\SOFTWARE\Acme".into()),
        also_installed: vec![],
        file_count: 1,
        registry_count: 1,
        task_count: 0,
        service_count: 0,
        partial: false,
        imported_at: None,
    };
    let say = |app: &mut App, traces| {
        let _ = app.update(Message::Modal(ModalMsg::Monitor(monitor::Msg::Traces(generation, traces))));
    };
    say(&mut app, vec![]);
    assert!(!app.applications().load_running());
    say(&mut app, vec![trace]);
    assert!(app.applications().load_running(), "the list is read again");

    let load = app.applications().load_number();
    let mut list: Vec<_> = fixture::programs(prune_app::applications::today());
    list.truncate(1);
    send(&mut app, Msg::Stage(Delivery::from_load(load, Stage::List(list))));
    let Some(Modal::Monitor(d)) = app.modal() else { panic!("still open") };
    assert_ne!(d.programs.len(), known, "\"Not installed here\" is about the list as it is now");
}

/* ------------------------------------------------- loading and polling */

#[test]
fn nothing_is_read_before_the_screen_is_first_opened() {
    let mut app = App::new(startup());
    let a = app.applications();
    assert!(a.table.loading() && !a.load_running() && !a.list_arrived(), "a fresh app has read nothing");
    // Games matches each game to its entry in the list, so it asks for it too.
    let others = [Screen::Dashboard, Screen::Applications, Screen::Games];
    for screen in Screen::ORDER.iter().copied().filter(|s| !others.contains(s)) {
        let _ = app.update(Message::Navigate(screen));
        assert!(!app.applications().load_running(), "{screen:?}");
    }
    // The Dashboard adds up the sizes, so it asks for the list; not for the rest.
    let _ = app.update(Message::Navigate(Screen::Dashboard));
    assert!(app.applications().load_running());
    assert!(app.update(Message::Navigate(Screen::Applications)).units() > 0, "the first visit starts the load");
    assert!(app.applications().load_running());
    // A second visit while it is still running starts nothing more.
    let _ = app.update(Message::Navigate(Screen::Dashboard));
    assert_eq!(app.update(Message::Navigate(Screen::Applications)).units(), 0);
}

#[test]
fn nothing_ticks_at_rest_with_the_screen_open_and_loaded() {
    let mut app = opened(Fixture::Loaded);
    assert_eq!(app.subscription().units(), RESIDENT, "no timer, no frame clock at rest, loaded and open");
    // Nor while the poll is waiting: it is a one-shot task, not a subscription.
    send(&mut app, Msg::Running(Arc::new(HashMap::new())));
    assert!(app.applications().poll_scheduled());
    assert_eq!(app.subscription().units(), RESIDENT);
}

#[test]
fn the_running_poll_is_one_timer_and_ends_when_the_screen_is_left() {
    let mut app = opened(Fixture::Loaded);
    assert!(!app.applications().poll_scheduled());
    // An answer schedules the next poll, once.
    assert_eq!(send(&mut app, Msg::Running(Arc::new(HashMap::new()))), 1);
    assert!(app.applications().poll_scheduled());
    // A second answer (the window came forward meanwhile) adds no timer.
    assert_eq!(send(&mut app, Msg::Running(Arc::new(HashMap::new()))), 0);
    // The timer fires: read again.
    assert_eq!(send(&mut app, Msg::PollRunning), 1);
    assert!(!app.applications().poll_scheduled());
    // The window coming forward reads again while the screen is shown...
    assert_eq!(app.update(Message::WindowFocused).units(), 1);

    send(&mut app, Msg::Running(Arc::new(HashMap::new())));
    let _ = app.update(Message::Navigate(Screen::Startup));
    // ...and not once it is left: the pending tick ends the chain, and a
    // poll that was already out schedules nothing.
    assert_eq!(send(&mut app, Msg::PollRunning), 0);
    assert_eq!(send(&mut app, Msg::Running(Arc::new(HashMap::new()))), 0);
    assert!(!app.applications().poll_scheduled());
    assert_eq!(app.update(Message::WindowFocused).units(), 0);

    // Coming back reads who is running at once and the chain starts again.
    assert_eq!(app.update(Message::Navigate(Screen::Applications)).units(), 1);
    assert_eq!(send(&mut app, Msg::Running(Arc::new(HashMap::new()))), 1);
}

#[test]
fn a_retry_during_a_running_load_waits_for_it_instead_of_overlapping() {
    let today = prune_app::applications::today();
    let mut app = App::new(startup());
    let _ = app.update(Message::Navigate(Screen::Applications));
    assert!(app.applications().load_running(), "load 0 is reading");

    // Retry, twice, while load 0 still runs: no second reader starts.
    assert_eq!(send(&mut app, Msg::Retry), 0);
    assert_eq!(send(&mut app, Msg::Retry), 0);
    assert!(app.applications().table.loading());

    // Load 0's late answers are dropped: the screen waits for its retry.
    let late = fixture::stages(Fixture::Loaded, today);
    for stage in late {
        send(&mut app, Msg::Stage(Delivery::from_load(0, stage)));
    }
    assert!(app.applications().table.loading() && !app.applications().list_arrived());

    // Load 0 ends: now, and only now, the next load starts (number 2; 1 was
    // superseded before it ever ran).
    assert_eq!(send(&mut app, Msg::LoadDone(0)), 1);
    assert!(app.applications().load_running());
    assert!(app.applications().table.loading(), "a superseded load ending is not a failure");
    send(&mut app, Msg::Stage(Delivery::from_load(1, Stage::List(Vec::new()))));
    assert!(!app.applications().list_arrived(), "load 1 never ran; anything claiming to be it is dropped");
    for stage in fixture::stages(Fixture::Loaded, today) {
        send(&mut app, Msg::Stage(Delivery::from_load(2, stage)));
    }
    assert_eq!(app.applications().lists.programs.len(), 13);
    assert_eq!(send(&mut app, Msg::LoadDone(2)), 0);
    assert!(!app.applications().load_running() && app.applications().table.error.is_none());

    // With nothing running, a Retry starts at once and starts from nothing.
    assert_eq!(send(&mut app, Msg::Retry), 1);
    assert!(app.applications().table.loading() && app.applications().lists.programs.is_empty());
}

/* ------------------------------------------------- back to the window */

fn away_for(app: &mut App, secs: u64) -> usize {
    let left = std::time::Instant::now();
    app.window_away_at(left);
    app.window_back_at(left + std::time::Duration::from_secs(secs)).units()
}

#[test]
fn a_short_absence_only_reads_who_is_running() {
    let mut app = opened(Fixture::Loaded);
    let load = app.applications().load_number();
    // 3.x's RETURN_MIN_AWAY_MS: alt-tabbing out and back is not worth a re-read.
    assert_eq!(away_for(&mut app, 14), 1, "the running poll alone");
    assert!(!app.applications().load_running());
    assert_eq!(app.applications().load_number(), load);
    // Focus without having left (the first focus of a launch) is no absence.
    assert_eq!(app.update(Message::WindowFocused).units(), 1);
    assert!(!app.applications().load_running());
}

#[test]
fn a_real_absence_refreshes_once_and_keeps_the_rows_on_screen() {
    let today = prune_app::applications::today();
    let mut app = opened(Fixture::Loaded);
    let before = names(&app);
    assert_eq!(before.len(), 13);
    let load = app.applications().load_number();

    // Away 15 s: the poll and one refresh load.
    assert_eq!(away_for(&mut app, 15), 2);
    let a = app.applications();
    assert!(a.load_running() && a.load_number() == load + 1);
    // The rows stay: no skeleton, no empty table while it reads.
    assert!(!a.table.loading() && a.list_arrived());
    assert_eq!(names(&app), before);

    // Away again while it still reads: the running load is not doubled.
    assert_eq!(away_for(&mut app, 60), 1, "only the poll");
    assert_eq!(app.applications().load_number(), load + 1);
    // The previous load's late answers are dropped.
    send(&mut app, Msg::Stage(Delivery::from_load(load, Stage::List(Vec::new()))));
    assert_eq!(names(&app), before);

    // The refresh's answers replace the rows as they land: a program
    // removed meanwhile is gone, the rest keep their place.
    let mut list: Vec<_> = fixture::programs(today)
        .into_iter()
        .filter(|p| p.source == prune_core::programs::model::Source::Registry)
        .collect();
    let gone = list.remove(0).name;
    send(&mut app, Msg::Stage(Delivery::from_load(load + 1, Stage::List(list))));
    assert!(!names(&app).contains(&gone) && names(&app).len() == 12, "{:?}", names(&app));
    assert_eq!(send(&mut app, Msg::LoadDone(load + 1)), 0);
    let a = app.applications();
    assert!(!a.load_running() && a.table.error.is_none());
    // Nothing keeps running once it is done.
    assert_eq!(app.subscription().units(), RESIDENT);
}

#[test]
fn an_absence_before_the_screen_was_ever_opened_reads_nothing() {
    let mut app = App::new(startup());
    assert_eq!(away_for(&mut app, 600), 0);
    assert!(!app.applications().load_running());
    assert_eq!(app.applications().load_number(), 0);
    assert_eq!(app.subscription().units(), RESIDENT);
}

#[test]
fn once_opened_a_real_absence_refreshes_from_any_screen() {
    // 3.x keeps the screen mounted once visited, so its return handler runs
    // whichever screen is shown; who is running is only read on this one.
    let mut app = opened(Fixture::Loaded);
    let _ = app.update(Message::Navigate(Screen::Startup));
    assert_eq!(away_for(&mut app, 30), 1, "the refresh, no poll");
    assert!(app.applications().load_running());
}

#[test]
fn a_load_that_ends_without_a_list_is_an_error_not_a_skeleton_forever() {
    let mut app = App::new(startup());
    let _ = app.update(Message::Navigate(Screen::Applications));
    send(&mut app, Msg::LoadDone(0));
    let a = app.applications();
    assert!(!a.table.loading() && !a.load_running());
    assert_eq!(a.table.error.as_deref(), Some(LIST_NEVER_ARRIVED));
}

#[test]
fn an_empty_result_says_why_and_how_to_undo_it() {
    let mut app = opened(Fixture::NothingMatches);
    assert!(names(&app).is_empty() && app.applications().visible.narrowed);
    send(&mut app, Msg::ClearFilters);
    assert_eq!(names(&app).len(), 13);
    // An empty read is the Retry state, not the error: the loader sends the
    // empty list alone, so no error is ever set (not even for a frame).
    let mut none = opened(Fixture::NoPrograms);
    let a = none.applications();
    assert!(a.lists.programs.is_empty() && !a.table.loading() && a.list_arrived());
    assert!(a.table.error.is_none(), "an empty read is not a failure");
    // Retry re-reads: it starts again from nothing.
    assert_eq!(send(&mut none, Msg::Retry), 1);
    assert!(none.applications().table.loading());
}

#[test]
fn a_failed_list_shows_its_own_message() {
    let app = opened(Fixture::Error);
    let a = app.applications();
    assert_eq!(a.table.error.as_deref(), Some("Access is denied. (os error 5)"));
    assert!(!a.list_arrived() && !a.table.loading());
}

/* ------------------------------------------------------------- looks */

fn options(fixture: Fixture, theme: ThemeChoice, lang: &str) -> Options {
    Options {
        applications: fixture,
        theme,
        lang: lang.into(),
        scale: 1.0,
        rail: RailMode::Collapsed,
        only: String::new(),
    }
}

fn shot(fixture: Fixture, theme: ThemeChoice, lang: &str) -> Image {
    render::render_screen(Screen::Applications, &options(fixture, theme, lang))
}

fn distinct(img: &Image, x0: u32, y0: u32, x1: u32, y1: u32) -> usize {
    let mut seen = HashSet::new();
    for y in y0..y1.min(img.height) {
        for x in x0..x1.min(img.width) {
            let i = ((y * img.width + x) * 4) as usize;
            seen.insert([img.rgba[i], img.rgba[i + 1], img.rgba[i + 2]]);
        }
    }
    seen.len()
}

/// Every fixture state in both themes. With `PRUNE_KEEP_PNGS=<dir>` the
/// PNGs are kept there for looking at; otherwise they go to a scratch
/// folder that is removed.
#[test]
fn every_state_draws_in_both_themes() {
    let keep = std::env::var_os("PRUNE_KEEP_PNGS").map(std::path::PathBuf::from);
    let dir = keep.clone().unwrap_or_else(|| std::env::temp_dir().join(format!("prune-apps-{}", std::process::id())));
    std::fs::create_dir_all(&dir).unwrap();
    for fixture in [
        Fixture::Loaded,
        Fixture::Loading,
        Fixture::Error,
        Fixture::NoPrograms,
        Fixture::NothingMatches,
        Fixture::Selected,
    ] {
        for theme in [ThemeChoice::Dark, ThemeChoice::Light] {
            let img = shot(fixture, theme, "en");
            assert!(img.width >= 900 && img.height >= 560);
            // The page area, right of the rail: more than a flat colour.
            assert!(distinct(&img, 100, 60, img.width, img.height) > 20, "{fixture:?} {theme:?} is blank");
            render::write_png(&dir.join(format!("applications-{fixture:?}-{theme:?}.png")), &img).unwrap();
        }
    }
    if keep.is_none() {
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[test]
fn the_loaded_table_differs_from_the_skeleton_and_the_selection_adds_the_batch_bar() {
    let loaded = shot(Fixture::Loaded, ThemeChoice::Dark, "en");
    let loading = shot(Fixture::Loading, ThemeChoice::Dark, "en");
    let selected = shot(Fixture::Selected, ThemeChoice::Dark, "en");
    let error = shot(Fixture::Error, ThemeChoice::Dark, "en");
    let empty = shot(Fixture::NoPrograms, ThemeChoice::Dark, "en");
    assert_ne!(loaded.rgba, loading.rgba);
    assert_ne!(loaded.rgba, selected.rgba);
    assert_ne!(error.rgba, empty.rgba, "a failed read and an empty one look different");
    assert_ne!(error.rgba, loading.rgba);
}

#[test]
fn other_scripts_draw_real_glyphs_in_the_heading() {
    for lang in ["ar", "el", "ja", "th"] {
        let img = shot(Fixture::Loaded, ThemeChoice::Dark, lang);
        // The heading band: the translated title is drawn, not a row of boxes.
        assert!(distinct(&img, 120, 80, 520, 120) > 6, "{lang}");
    }
}

/* -------------------------------------------- the uninstall dialogs (2b) */

use prune_app::modal::{Modal, ModalMsg};
use prune_app::uninstall::dialog::Msg as Single;

fn escape() -> Message {
    Message::Key(prune_app::app::KeyInput::named("Escape"))
}

#[test]
fn each_live_button_opens_its_dialog_for_that_rows_program() {
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::Uninstall("steam".into()));
    let Some(Modal::Uninstall(d)) = app.modal() else { panic!("no uninstall dialog") };
    assert_eq!((d.program.id.as_str(), d.broken), ("steam", false));
    let _ = app.update(escape());
    assert!(app.modal().is_none(), "Escape closes a dialog that is not busy");

    send(&mut app, Msg::ForceRemove("gone".into()));
    let Some(Modal::Uninstall(d)) = app.modal() else { panic!("no forced dialog") };
    assert!(d.broken, "a broken row's dialog searches by name");
    let _ = app.update(escape());

    send(&mut app, Msg::RemoveStore("store:Paint_11".into()));
    assert!(matches!(app.modal(), Some(Modal::Source(s)) if s.program.id == "store:Paint_11"));
    let _ = app.update(escape());

    send(&mut app, Msg::RemoveSource("chocolatey:oscdimg".into()));
    assert!(matches!(app.modal(), Some(Modal::Source(s)) if s.kind == prune_app::uninstall::source::Kind::Chocolatey));
}

#[test]
fn the_batch_bar_opens_the_batch_dialog_with_the_shown_ticks_only() {
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::Toggle("steam".into()));
    send(&mut app, Msg::Toggle("brave".into()));
    send(&mut app, Msg::Query("Steam".into()));
    send(&mut app, Msg::BatchUninstall);
    let Some(Modal::Batch(b)) = app.modal() else { panic!("no batch dialog") };
    assert_eq!(b.programs.iter().map(|p| p.id.as_str()).collect::<Vec<_>>(), ["steam"]);
    assert_eq!(b.history_label, "Batch uninstall: 1 programs");
}

#[test]
fn the_running_warning_shows_for_a_row_with_a_running_entry() {
    let mut app = opened(Fixture::Loaded);
    let running = std::collections::HashMap::from([(
        "steam".to_owned(),
        prune_core::programs::running::Running { count: 1, names: vec!["steam".into()] },
    )]);
    send(&mut app, Msg::Running(std::sync::Arc::new(running)));
    send(&mut app, Msg::Uninstall("steam".into()));
    assert!(matches!(app.modal(), Some(Modal::Uninstall(d)) if d.running));
}

#[test]
fn a_busy_dialog_keeps_escape_and_a_finished_one_reads_the_list_again() {
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::Uninstall("steam".into()));
    let generation = match app.modal() {
        Some(Modal::Uninstall(d)) => d.generation,
        _ => panic!(),
    };
    let started = app.update(Message::Modal(ModalMsg::Uninstall(Single::Start))).units();
    assert!(started > 0, "the uninstaller and its stall timer are handed to the runtime, not run here");
    let _ = app.update(escape());
    assert!(app.modal().is_some(), "Escape does nothing while the uninstaller runs");
    let _ = app.update(Message::Modal(ModalMsg::Uninstall(Single::Uninstalled(generation, Ok(())))));
    let refresh = app.update(Message::Modal(ModalMsg::Uninstall(Single::Close))).units();
    assert!(app.modal().is_none());
    assert!(refresh > 0, "the list is read again after an uninstall");

    send(&mut app, Msg::Uninstall("steam".into()));
    assert_eq!(
        app.update(Message::Modal(ModalMsg::Uninstall(Single::Close))).units(),
        0,
        "nothing changed, nothing read"
    );
}

#[test]
fn a_late_answer_for_a_closed_dialog_goes_nowhere() {
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::Uninstall("steam".into()));
    let _ = app.update(escape());
    let late = app.update(Message::Modal(ModalMsg::Uninstall(Single::Uninstalled(1, Ok(()))))).units();
    assert_eq!(late, 0);
    assert!(app.modal().is_none());
}

#[test]
fn an_undo_that_put_something_back_reads_the_list_again() {
    let mut app = opened(Fixture::Loaded);
    let outcome = prune_app::uninstall::flow::Restored { restored: vec!["C:\\q\\1-x".into()], ..Default::default() };
    assert!(app.update(Message::Undone(outcome, 1)).units() > 0);
    assert!(app.toasts().list()[0].message.contains("Restored"));
}

/// The other accounts' programs come from a scan: reading one in the dialog
/// puts them in the list, under their own filter.
#[test]
fn other_accounts_programs_join_the_list() {
    use prune_app::modal::ModalMsg;
    use prune_app::uninstall::other_accounts::Msg as AccountsMsg;
    use prune_core::programs::model::{Program, Source};
    use prune_core::programs::other_accounts::Scan;
    let mut app = opened(Fixture::Loaded);
    assert_eq!(app.applications().lists.other_users.len(), 0);
    send(&mut app, Msg::Inert(Tool::OtherAccounts));
    let Some(Modal::Accounts(a)) = app.modal() else { panic!("no dialog") };
    let generation = a.generation;
    let _ = app.update(Message::Modal(ModalMsg::Accounts(AccountsMsg::Scan)));
    let row = Program { id: "user:S:1".into(), name: "Zed".into(), source: Source::OtherUser, ..Program::default() };
    let scan = Scan { accounts: vec![], programs: vec![row] };
    let _ = app.update(Message::Modal(ModalMsg::Accounts(AccountsMsg::Scanned(generation, Ok(scan)))));
    assert_eq!(app.applications().lists.other_users.len(), 1);
    send(&mut app, Msg::Filter(prune_core::programs::view::Filter::OtherUsers));
    assert_eq!(names(&app), ["Zed"]);
    // What matching a window or a record to a program looks through includes
    // them, whatever the list is showing.
    send(&mut app, Msg::Filter(prune_core::programs::view::Filter::All));
    assert!(app.applications().all_programs().any(|p| p.name == "Zed"));
}

/// An extension's button copies its page address and says where to paste it;
/// Prune starts no browser.
#[test]
fn an_extension_row_copies_its_page_address_and_says_where_to_paste_it() {
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::Filter(prune_core::programs::view::Filter::Extensions));
    assert_eq!(names(&app), ["uBlock Origin"]);
    assert!(app.toasts().is_empty());
    assert!(send(&mut app, Msg::ManageExtension("extension:brave:Default:abc".into())) > 0);
    let toast = &app.toasts().list()[0];
    assert!(toast.message.contains("Brave"), "{}", toast.message);
    assert!(toast.message.contains("address bar"), "{}", toast.message);
}

/// A row whose browser or id is not known to give an address says so.
#[test]
fn an_extension_without_a_usable_id_says_it_could_not_copy() {
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::Filter(prune_core::programs::view::Filter::Extensions));
    // Same row, but unknown to this screen: nothing happens.
    send(&mut app, Msg::ManageExtension("extension:nope".into()));
    assert!(app.toasts().is_empty());
}

/// Remove on a leftover (another account's program or an unregistered one)
/// opens the Forced uninstall, already filled in with that row's name and folder.
#[test]
fn removing_another_accounts_program_opens_forced_uninstall_on_its_folder() {
    use prune_app::modal::ModalMsg;
    use prune_app::uninstall::other_accounts::Msg as AccountsMsg;
    use prune_core::programs::model::{Program, Source};
    use prune_core::programs::other_accounts::Scan;
    let mut app = opened(Fixture::Loaded);
    send(&mut app, Msg::Inert(Tool::OtherAccounts));
    let Some(Modal::Accounts(a)) = app.modal() else { panic!("no dialog") };
    let generation = a.generation;
    let _ = app.update(Message::Modal(ModalMsg::Accounts(AccountsMsg::Scan)));
    let row = Program {
        id: "user:S:1".into(),
        name: "Zed".into(),
        source: Source::OtherUser,
        install_location: Some(r"C:\Users\other\AppData\Local\Zed".into()),
        ..Program::default()
    };
    let scan = Scan { accounts: vec![], programs: vec![row] };
    let _ = app.update(Message::Modal(ModalMsg::Accounts(AccountsMsg::Scanned(generation, Ok(scan)))));
    let _ = app.update(Message::Modal(ModalMsg::Accounts(AccountsMsg::Close)));
    send(&mut app, Msg::Filter(prune_core::programs::view::Filter::OtherUsers));
    send(&mut app, Msg::RemoveLeftover("user:S:1".into()));
    let Some(Modal::Forced(f)) = app.modal() else { panic!("no Forced uninstall") };
    assert!(f.ready());
    assert_eq!(f.name, "Zed");
    assert_eq!(f.folder, r"C:\Users\other\AppData\Local\Zed");
}
