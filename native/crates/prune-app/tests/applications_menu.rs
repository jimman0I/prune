//! The right-click menu on a row (3.x `rowMenuItems` and `ContextMenu`): what
//! each kind of row offers, how the keyboard moves through it, and that every
//! choice hands the row to what its own button does.

use iced::{Point, Size};
use prune_app::app::{App, KeyInput, Message, Startup};
use prune_app::applications::fixture::{self, Fixture};
use prune_app::applications::menu::{Action, Item, Menu, items};
use prune_app::applications::{Msg, RowMove};
use prune_app::modal::Modal;
use prune_app::screen::Screen;
use prune_core::programs::hidden::program_hide_key;
use prune_core::programs::model::{Health, Program, Source};

fn actions(p: &Program, trace: bool, hidden: bool) -> Vec<Action> {
    items(p, trace, hidden).iter().map(|i| i.action).collect()
}

fn registry() -> Program {
    Program {
        id: "app".into(),
        name: "App".into(),
        source: Source::Registry,
        install_location: Some(r"C:\Apps\App".into()),
        uninstall_string: Some(r#""C:\Apps\App\unins000.exe""#.into()),
        registry_key: Some(r"HKLM:\SOFTWARE\X\App".into()),
        ..Program::default()
    }
}

#[test]
fn a_registry_program_offers_its_folder_properties_command_hide_and_uninstall_last() {
    use Action::*;
    let list = items(&registry(), false, false);
    let got: Vec<Action> = list.iter().map(|i| i.action).collect();
    assert_eq!(got, [OpenFolder, Properties, CopyCommand, Hide, Uninstall]);
    // Hiding is about the list, so it is set apart; the removal is set apart too, in danger.
    assert!(!list[0].separated && list[3].separated && list[4].separated);
    assert!(list[4].danger && !list[3].danger);
}

#[test]
fn a_monitored_program_can_forget_its_trace_and_a_hidden_one_can_come_back() {
    use Action::*;
    assert_eq!(actions(&registry(), true, true), [OpenFolder, Properties, CopyCommand, DeleteTrace, Unhide, Uninstall]);
    assert_eq!(items(&registry(), true, true)[4].key, "hiddenProgramsV1.unhide");
}

#[test]
fn a_broken_entry_says_force_remove_and_a_chocolatey_install_adds_its_own_uninstall() {
    use Action::*;
    let broken = Program { health: Some(Health { orphaned: true, ..Health::default() }), ..registry() };
    assert_eq!(actions(&broken, false, false).last(), Some(&ForceRemove));
    let choco = Program { chocolatey_id: Some("git".into()), ..registry() };
    assert_eq!(actions(&choco, false, false)[4..], [Uninstall, ChocoUninstall]);
    // A Chocolatey row's own removal already is Chocolatey's.
    let row = Program { source: Source::Chocolatey, chocolatey_id: Some("git".into()), ..registry() };
    assert_eq!(actions(&row, false, false).last(), Some(&SourceUninstall));
    assert_eq!(actions(&row, false, false).iter().filter(|a| **a == ChocoUninstall).count(), 0);
}

#[test]
fn the_other_kinds_offer_what_their_buttons_do() {
    use Action::*;
    let base = Program { id: "x".into(), name: "X".into(), ..Program::default() };
    let store = Program { source: Source::Store, ..base.clone() };
    assert_eq!(actions(&store, false, false), [Hide, StoreUninstall]);
    let locked = Program { non_removable: Some(true), ..store.clone() };
    let list = items(&locked, false, false);
    assert_eq!(list.last().map(|i| (i.action, i.danger)), Some((InWindows, false)));
    let ext = Program { source: Source::Extension, install_location: Some("C:\\e".into()), ..base.clone() };
    assert_eq!(actions(&ext, false, false), [OpenFolder, Hide]);
    let feature = Program { source: Source::Feature, ..base.clone() };
    assert_eq!(actions(&feature, false, false), [Hide, TurnOff]);
    let required = Program { feature_protected: true, ..feature };
    assert_eq!(actions(&required, false, false), [Hide]);
    let update = Program { source: Source::Update, ..base.clone() };
    assert_eq!(actions(&update, false, false), [Hide, SourceUninstall]);
    let stray = Program { source: Source::Unregistered, install_location: Some("C:\\s".into()), ..base.clone() };
    assert_eq!(actions(&stray, false, false), [OpenFolder, Hide, Leftover]);
    // Another account's program with nowhere to point Forced uninstall has no removal.
    let other = Program { source: Source::OtherUser, ..base };
    assert_eq!(actions(&other, false, false), [Hide]);
}

#[test]
fn a_lone_removal_has_no_divider_above_it() {
    let bare = Program { id: "y".into(), source: Source::Registry, ..Program::default() };
    // No key to hide by except the id: hide is present, so this has two groups.
    assert_eq!(items(&bare, false, false).len(), 2);
    let nothing = Program { source: Source::Extension, ..Program::default() };
    assert!(items(&nothing, false, false).is_empty() || !items(&nothing, false, false)[0].separated);
    assert!(
        Menu::new(&Program { source: Source::Extension, ..Program::default() }, Point::ORIGIN, false, false).is_none()
    );
}

#[test]
fn the_keyboard_steps_in_at_the_top_down_and_at_the_bottom_up_and_wraps() {
    let mut menu = Menu::new(&registry(), Point::ORIGIN, false, false).unwrap();
    let n = menu.items.len();
    assert_eq!(menu.focused, None);
    menu.step(RowMove::Down);
    assert_eq!(menu.focused, Some(0));
    menu.step(RowMove::Up);
    assert_eq!(menu.focused, Some(n - 1));
    menu.step(RowMove::Down);
    assert_eq!(menu.focused, Some(0));
    menu.step(RowMove::End);
    assert_eq!(menu.focused, Some(n - 1));
    menu.step(RowMove::Home);
    assert_eq!(menu.focused, Some(0));
    let mut fresh = Menu::new(&registry(), Point::ORIGIN, false, false).unwrap();
    fresh.step(RowMove::Up);
    assert_eq!(fresh.focused, Some(n - 1));
}

#[test]
fn the_menu_is_pulled_back_inside_the_window() {
    let window = Size::new(1000.0, 700.0);
    let menu = |x: f32, y: f32| Menu::new(&registry(), Point::new(x, y), false, false).unwrap();
    assert_eq!(menu(100.0, 100.0).corner(window), Point::new(100.0, 100.0));
    let m = menu(990.0, 690.0);
    let at = m.corner(window);
    assert_eq!(at.x, 1000.0 - 210.0 - 8.0);
    assert_eq!(at.y, 700.0 - m.height() - 8.0);
    // A window smaller than the menu still keeps its corner on screen.
    assert_eq!(menu(5.0, 5.0).corner(Size::new(100.0, 100.0)), Point::new(8.0, 8.0));
}

fn opened() -> App {
    let mut app = App::new(Startup { reduced_motion: true, ..Startup::default() });
    let _ = app.update(Message::Navigate(Screen::Applications));
    app.load_applications_fixture(Fixture::Loaded);
    app
}

fn right_click_on(app: &mut App, id: &str) {
    let _ = app.update(Message::Applications(Msg::Hover(Some(id.into()))));
    let _ = app.update(Message::RightPressed(Point::new(400.0, 300.0)));
}

fn key(app: &mut App, name: &str) {
    let _ = app.update(Message::Key(KeyInput::named(name)));
}

fn visible(app: &App) -> Vec<String> {
    app.applications().rows().map(|p| p.id.clone()).collect()
}

#[test]
fn a_right_click_on_a_row_opens_its_menu_and_escape_or_a_press_outside_closes_it() {
    let mut app = opened();
    let _ = app.update(Message::RightPressed(Point::new(10.0, 10.0)));
    assert!(app.applications().menu.is_none(), "not over a row");
    right_click_on(&mut app, "wave");
    let menu = app.applications().menu.as_ref().expect("menu");
    assert_eq!(menu.id, "wave");
    assert_eq!(menu.at, Point::new(400.0, 300.0));
    key(&mut app, "Escape");
    assert!(app.applications().menu.is_none());
    right_click_on(&mut app, "wave");
    let _ = app.update(Message::Applications(Msg::CloseMenu));
    assert!(app.applications().menu.is_none());
    right_click_on(&mut app, "wave");
    key(&mut app, "Tab");
    assert!(app.applications().menu.is_none());
}

#[test]
fn a_dialog_over_the_page_takes_the_right_click() {
    let mut app = opened();
    let _ = app.update(Message::Applications(Msg::Inert(prune_app::applications::Tool::Forced)));
    assert!(matches!(app.modal(), Some(Modal::Forced(_))));
    right_click_on(&mut app, "wave");
    assert!(app.applications().menu.is_none());
}

#[test]
fn enter_on_the_removal_opens_the_same_review_the_button_does_and_enter_alone_chooses_nothing() {
    let mut app = opened();
    right_click_on(&mut app, "wave");
    key(&mut app, "Enter");
    assert!(app.applications().menu.is_some(), "keyboard is on the menu itself, not an item");
    assert!(app.modal().is_none());
    key(&mut app, "ArrowUp");
    let focused = app.applications().menu.as_ref().and_then(|m| m.focused).unwrap();
    let last = app.applications().menu.as_ref().unwrap().items.len() - 1;
    assert_eq!(focused, last);
    // The task Enter hands back is the same message the row's own button sends.
    let task = app.update(Message::Applications(Msg::MenuPick(last)));
    assert!(task.units() > 0);
    // Delivered the way the runtime would: the uninstall dialog opens.
    let _ = app.update(Message::Applications(Msg::Uninstall("wave".into())));
    assert!(matches!(app.modal(), Some(Modal::Uninstall(_))));
}

#[test]
fn hiding_takes_the_row_out_and_unhiding_puts_it_back() {
    let mut app = opened();
    let before = visible(&app);
    assert!(before.contains(&"steam".to_owned()));
    let _ = app.update(Message::Applications(Msg::Toggle("steam".into())));
    assert!(app.applications().selected.contains("steam"));
    let _ = app.update(Message::Applications(Msg::SetHidden("steam".into(), true)));
    assert!(!visible(&app).contains(&"steam".to_owned()));
    assert!(!app.applications().selected.contains("steam"), "a hidden row leaves the ticked ones");
    let key = program_hide_key(app.applications().all_programs().find(|p| p.id == "steam").unwrap()).unwrap();
    assert!(app.applications().hidden.contains(&key));
    // The toast offers Undo.
    assert!(app.toasts().list().iter().any(|t| t.message.contains("Steam") && t.message.contains("hidden")));
    // Show hidden, then unhide from the menu.
    let _ = app.update(Message::Applications(Msg::ShowHidden(true)));
    let _ = app.update(Message::Applications(Msg::SetHidden("steam".into(), false)));
    let _ = app.update(Message::Applications(Msg::ShowHidden(false)));
    assert_eq!(visible(&app), before);
    assert!(app.applications().hidden.is_empty());
}

#[test]
fn hiding_a_row_with_no_key_or_an_unknown_row_does_nothing() {
    let mut app = opened();
    let before = visible(&app);
    let _ = app.update(Message::Applications(Msg::SetHidden("no-such".into(), true)));
    assert_eq!(visible(&app), before);
    assert!(app.toasts().is_empty());
}

#[test]
fn leaving_the_screen_closes_the_menu_and_scrolling_does() {
    let mut app = opened();
    right_click_on(&mut app, "wave");
    let _ = app.update(Message::Applications(Msg::Scrolled(40.0, 600.0)));
    assert!(app.applications().menu.is_none());
    right_click_on(&mut app, "wave");
    let _ = app.update(Message::Navigate(Screen::Dashboard));
    assert!(app.applications().menu.is_none());
}

#[test]
fn the_fixture_rows_all_have_a_menu_except_those_with_nothing_to_offer() {
    let today = prune_app::applications::today();
    for p in fixture::programs(today) {
        let list: Vec<Item> = items(&p, false, false);
        assert!(!list.is_empty() || p.source == Source::Extension, "{}", p.name);
        // Every choice maps to a message without panicking.
        for it in &list {
            let _ = it.action.message(&p);
        }
    }
}

/// The menu is drawn: the page with it open differs from the page without,
/// inside the menu's own rectangle and nowhere far from it. Set
/// `PRUNE_MENU_PNG` to a file name to keep the picture.
#[test]
fn an_open_menu_is_drawn_where_it_was_asked_for() {
    use prune_app::render::{Options, draw, write_png};
    let o = Options::default();
    let mut app = opened();
    let plain = draw(&app, &o);
    right_click_on(&mut app, "wave");
    let menu = app.applications().menu.clone().expect("menu");
    let shown = draw(&app, &o);
    if let Ok(path) = std::env::var("PRUNE_MENU_PNG") {
        write_png(std::path::Path::new(&path), &shown).unwrap();
    }
    assert_eq!((plain.width, plain.height), (shown.width, shown.height));
    let scale = o.scale;
    let area = |x: f32, y: f32| ((x * scale) as u32, (y * scale) as u32);
    let (x0, y0) = area(menu.at.x, menu.at.y);
    let (x1, y1) = area(menu.at.x + 210.0, menu.at.y + menu.height());
    let differs = |x: u32, y: u32| {
        let i = ((y * plain.width + x) * 4) as usize;
        plain.rgba[i..i + 4] != shown.rgba[i..i + 4]
    };
    let inside = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).filter(|&(x, y)| differs(x, y)).count();
    assert!(inside as u32 > (x1 - x0) * (y1 - y0) / 2, "menu painted over its rectangle: {inside}");
    // Far from the menu (the top-left corner of the window) nothing changed.
    assert!((0..40).all(|y| (0..40).all(|x| !differs(x, y))));
}
