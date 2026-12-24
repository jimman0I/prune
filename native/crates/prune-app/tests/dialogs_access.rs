//! Every dialog that takes something off the PC, as a screen reader finds it:
//! its title and all its words, its buttons working, its fields writable.
use accesskit::{Action, Live, Node, NodeId, Role};
use prune_app::access::{Command, decode, tree};
use prune_app::app::{App, KeyInput, Message, Startup};
use prune_app::deep_clean::junk_dialog::Junk;
use prune_app::deep_clean::shred_dialog::Shred;
use prune_app::modal::Modal;
use prune_app::render::Options;
use prune_app::render_dialogs::{SHOTS, Shot, dialog_app, has_dialog, shot_name};
use prune_app::screen::Screen;
use prune_app::shortcuts::LINES;
use prune_app::uninstall::other_accounts::OtherAccounts;
use prune_core::leftovers::model::ScanMode;

#[path = "support/tree.rs"]
mod support;
use support::assert_valid;

fn open(shot: Shot) -> App {
    dialog_app(shot, &Options::default())
}

fn nodes(app: &App) -> Vec<(NodeId, Node)> {
    let update = tree(&app.access_snapshot());
    assert_valid(&update);
    update.nodes
}

fn words(node: &Node) -> String {
    let text = if node.role() == Role::Label { node.value() } else { node.label() };
    format!("{} {}", text.unwrap_or_default(), node.description().unwrap_or_default())
}

fn all_words(app: &App) -> String {
    nodes(app).iter().map(|(_, n)| words(n)).collect::<Vec<_>>().join("\n")
}

fn find(app: &App, role: Role, name: &str) -> Option<(NodeId, Node)> {
    nodes(app).into_iter().find(|(_, n)| n.role() == role && n.label() == Some(name))
}

fn press(app: &mut App, role: Role, name: &str) {
    let (id, node) = find(app, role, name).unwrap_or_else(|| panic!("no {name} in:\n{}", all_words(app)));
    assert!(node.supports_action(Action::Click), "{name} is off");
    let _ = app.update(Message::Access(decode(id).unwrap()));
}

/// A word that never got its translation reads as its key: `a.b.c`.
fn is_a_key(word: &str) -> bool {
    let parts: Vec<&str> = word.split('.').collect();
    let named =
        |p: &&str| p.starts_with(|c: char| c.is_ascii_lowercase()) && p.chars().all(|c| c.is_ascii_alphanumeric());
    parts.len() > 2 && parts.iter().all(named)
}

#[test]
fn every_dialog_is_named_says_something_and_can_be_left_unless_it_is_working() {
    for shot in SHOTS.into_iter().filter(|s| has_dialog(*s)) {
        let app = open(shot);
        let name = shot_name(shot);
        let modal = app.modal().expect("a dialog");
        let all = nodes(&app);
        let dialog = &all.iter().find(|(_, n)| n.role() == Role::Dialog).expect("a dialog in the tree").1;
        assert_eq!(dialog.label(), Some(modal.label(app.catalog()).as_str()), "{name}");
        assert!(all.iter().any(|(_, n)| n.live() == Some(Live::Polite)), "{name}: nothing is read out by itself");
        assert!(!all_words(&app).split_whitespace().any(is_a_key), "{name}: {}", all_words(&app));
        // One of its buttons sends what Escape does.
        let close = all.iter().filter(|(_, n)| n.role() == Role::Button && n.supports_action(Action::Click));
        let leaves = close.into_iter().any(|(id, _)| {
            let mut other = open(shot);
            let _ = other.update(Message::Access(Command::Press(*id)));
            other.modal().is_none()
        });
        assert_eq!(leaves, !modal.busy(), "{name}");
        // Everything there can be pressed or says that it cannot.
        for (_, n) in &all {
            let control = matches!(n.role(), Role::Button | Role::CheckBox | Role::RadioButton | Role::SearchInput);
            let works = n.supports_action(Action::Click) || n.supports_action(Action::SetValue);
            assert!(!control || works != n.is_disabled(), "{name}: {}", words(n));
        }
    }
}

#[test]
fn an_uninstall_is_read_and_started() {
    let mut app = open(Shot::Confirm);
    let Some(Modal::Uninstall(d)) = app.modal() else { panic!() };
    let command = d.program.uninstall_string.clone().unwrap();
    let title = app.modal().unwrap().label(app.catalog());
    assert!(all_words(&app).contains(&command) && all_words(&app).contains(&title));
    // The word on the button, not the dialog's: found by what it does.
    let start = app.catalog().t("uninstallModal.startButton", &[]);
    press(&mut app, Role::Button, &start);
    assert!(app.modal().unwrap().busy());
}

#[test]
fn a_broken_one_is_titled_as_the_dialog_is_and_its_search_can_be_written() {
    let mut app = open(Shot::ConfirmBroken);
    let title = app.modal().unwrap().label(app.catalog());
    let normal = open(Shot::Confirm);
    let Some(Modal::Uninstall(d)) = app.modal() else { panic!() };
    let name = prune_core::i18n::FluentValue::from(d.program.name.clone());
    assert_ne!(title, normal.catalog().t("uninstallModal.titleNormal", &[("name", name)]));
    let field = nodes(&app).into_iter().find(|(_, n)| n.role() == Role::SearchInput).expect("the search").0;
    let _ = app.update(Message::Access(Command::Write(field, "Old thing".into())));
    let safe = app.catalog().t("uninstallerV3.scanMode.safe", &[]);
    press(&mut app, Role::RadioButton, &safe);
    let Some(Modal::Uninstall(d)) = app.modal() else { panic!() };
    assert_eq!(d.search_term, "Old thing");
    assert_eq!(d.scan_mode(), ScanMode::Safe);
}

#[test]
fn the_review_can_be_folded_ticked_and_confirmed() {
    let mut app = open(Shot::Review);
    let selected = |app: &App| match app.modal() {
        Some(Modal::Uninstall(d)) => d.selected.len(),
        _ => panic!(),
    };
    let before = selected(&app);
    assert!(before > 0);
    let on = nodes(&app)
        .into_iter()
        .find(|(_, n)| n.role() == Role::CheckBox && n.toggled() == Some(accesskit::Toggled::True));
    let _ = app.update(Message::Access(Command::Press(on.expect("a ticked leftover").0)));
    assert_eq!(selected(&app), before - 1);

    let rows = |app: &App| nodes(app).iter().filter(|(_, n)| n.role() == Role::CheckBox).count();
    let shown = rows(&app);
    let head = nodes(&app).into_iter().find(|(_, n)| n.is_expanded() == Some(true)).expect("an open group");
    let _ = app.update(Message::Access(Command::Press(head.0)));
    assert!(rows(&app) < shown, "folded");

    let go = app.catalog().t("leftoverReview.destinations.quarantine.button", &[]);
    press(&mut app, Role::Button, &go);
    assert!(app.modal().unwrap().busy(), "removing");
}

#[test]
fn forced_and_monitor_fields_are_written() {
    let mut app = open(Shot::ForcedEmpty);
    let fields: Vec<_> =
        nodes(&app).into_iter().filter(|(_, n)| n.role() == Role::SearchInput).map(|(id, _)| id).collect();
    assert_eq!(fields.len(), 2);
    let labels =
        ["uninstallerV3.forced.nameLabel", "uninstallerV3.forced.folderLabel"].map(|k| app.catalog().t(k, &[]));
    for (label, text) in labels.iter().zip(["Launcher", r"D:\Launcher"]) {
        let id = find(&app, Role::SearchInput, label).unwrap().0;
        let _ = app.update(Message::Access(Command::Write(id, text.into())));
    }
    let Some(Modal::Forced(f)) = app.modal() else { panic!() };
    assert_eq!((f.name.as_str(), f.folder.as_str()), ("Launcher", r"D:\Launcher"));

    let mut app = open(Shot::MonitorIdle);
    let field = nodes(&app).into_iter().find(|(_, n)| n.role() == Role::SearchInput).unwrap().0;
    let _ = app.update(Message::Access(Command::Write(field, r"C:\dl\setup.exe".into())));
    let Some(Modal::Monitor(m)) = app.modal() else { panic!() };
    assert_eq!(m.installer_path, r"C:\dl\setup.exe");
}

#[test]
fn a_folder_to_search_and_files_to_shred_are_written_and_added() {
    let settings = prune_core::settings::Settings::default();
    let put = |modal: Modal, field: &str, add: &str, text: &str| {
        let mut app = App::new(Startup { reduced_motion: true, ..Startup::default() });
        app.show_modal(modal);
        let (field, add) = (app.catalog().t(field, &[]), app.catalog().t(add, &[]));
        assert!(find(&app, Role::Button, &add).unwrap().1.is_disabled(), "nothing to add yet");
        let id = find(&app, Role::SearchInput, &field).expect("the field").0;
        let _ = app.update(Message::Access(Command::Write(id, text.into())));
        press(&mut app, Role::Button, &add);
        assert!(find(&app, Role::Button, &add).unwrap().1.is_disabled(), "the field is empty again");
        app
    };
    let junk = Junk::new(&settings, 1).0;
    let app = put(Modal::Junk(Box::new(junk)), "junkFiles.folderAria", "junkFiles.addFolder", r"D:\Old");
    let Some(Modal::Junk(j)) = app.modal() else { panic!() };
    assert_eq!(j.folders, [r"D:\Old"]);

    let shred = Shred::new(&settings, 1);
    let two = "D:\\a.txt\nD:\\b.txt";
    let app = put(Modal::Shred(Box::new(shred)), "deepCleanV3.shred.typeLabel", "deepCleanV3.shred.add", two);
    let Some(Modal::Shred(s)) = app.modal() else { panic!() };
    assert_eq!(s.paths, [r"D:\a.txt", r"D:\b.txt"]);
}

#[test]
fn hunter_offers_to_stop_it_starting_and_asks_before_it_ends_it() {
    let mut app = open(Shot::HunterPicked);
    assert!(find(&app, Role::Button, "Stop Steam starting with Windows").is_some());
    let end = app.catalog().t("uninstallerV3.hunter.endProcess", &[]);
    press(&mut app, Role::Button, &end);
    assert!(all_words(&app).contains("Unsaved work in it will be lost."));
    let off = open(Shot::HunterNotInstalled);
    assert!(find(&off, Role::Button, "Stop Steam starting with Windows").is_none(), "that one is off already");
}

#[test]
fn other_accounts_names_them_and_starts_the_read() {
    let mut app = App::new(Startup { reduced_motion: true, ..Startup::default() });
    let profile = prune_core::programs::accounts::Profile {
        sid: "S-1-5-21-1-2-3-1002".into(),
        name: "Sam".into(),
        path: r"C:\Users\Sam".into(),
        loaded: false,
    };
    app.show_modal(Modal::Accounts(Box::new(OtherAccounts::new(vec![profile], 1))));
    assert!(all_words(&app).contains("Sam"));
    let scan = app.catalog().t("otherV7.scan", &[]);
    press(&mut app, Role::Button, &scan);
    assert!(app.modal().unwrap().busy());
}

// ------------------------------------------------------ keyboard shortcuts

fn ctrl(key: &str) -> KeyInput {
    KeyInput { ctrl: true, ..KeyInput::named(key) }
}

#[test]
fn the_shortcut_list_opens_on_any_screen_and_closes() {
    for screen in Screen::ORDER {
        let mut app = App::new(Startup { reduced_motion: true, ..Startup::default() });
        let _ = app.update(Message::Navigate(screen));
        let _ = app.update(Message::Key(ctrl("/")));
        assert!(matches!(app.modal(), Some(Modal::Shortcuts)), "{screen:?}");
        assert_eq!(app.screen(), screen);
        let _ = app.update(Message::Key(KeyInput::named("Escape")));
        assert!(app.modal().is_none());
    }
}

#[test]
fn the_shortcut_list_reads_every_line_and_does_not_replace_a_dialog() {
    let mut app = open(Shot::Confirm);
    let _ = app.update(Message::Key(ctrl("/")));
    assert!(matches!(app.modal(), Some(Modal::Uninstall(_))));

    let mut app = App::new(Startup { reduced_motion: true, ..Startup::default() });
    let _ = app.update(Message::Key(ctrl("/")));
    let said = all_words(&app);
    assert!(said.contains("Focus the search box: Ctrl+K or Ctrl+F"), "{said}");
    assert_eq!(LINES.len(), 8);
    press(&mut app, Role::Button, "Close");
    assert!(app.modal().is_none());
}

#[test]
fn what_the_list_says_the_keys_do() {
    // The first eight screens by number, Settings and text size.
    let mut app = App::new(Startup { reduced_motion: true, ..Startup::default() });
    let _ = app.update(Message::Key(ctrl("3")));
    assert_eq!(app.screen(), Screen::ORDER[2]);
    let _ = app.update(Message::Key(ctrl(",")));
    assert_eq!(app.screen(), Screen::Settings);
    assert_eq!(LINES[2].keys[1], format!("1\u{2013}{}", Screen::ORDER.len()));
}
