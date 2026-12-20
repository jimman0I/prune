//! The Forced uninstall form (3.x `ForcedUninstallDialog.jsx`): what it asks,
//! when it will go on, and the stand-in program it hands to the uninstall
//! dialog.

use prune_app::uninstall::forced::{Effect, Forced, Msg, stand_in};

const G: u64 = 7;

fn form() -> Forced {
    Forced::new("", "", G)
}

#[test]
fn needs_a_name_or_a_folder_and_nothing_else() {
    let mut f = form();
    assert!(!f.ready());
    assert!(f.update(Msg::Continue).is_empty(), "nothing to go on");
    f.update(Msg::Name("   ".into()));
    assert!(!f.ready(), "blanks are not a name");
    f.update(Msg::Name("Old Game".into()));
    assert!(f.ready());
    let mut g = form();
    g.update(Msg::Folder(r"D:\Games\Old Game\".into()));
    assert!(g.ready(), "a folder alone is enough");
}

#[test]
fn a_name_wins_and_a_folder_alone_names_the_program_after_itself() {
    let p = stand_in("  Old Game  ", r"D:\Games\Something Else\").unwrap();
    assert_eq!(p.name, "Old Game");
    assert_eq!(p.install_location.as_deref(), Some(r"D:\Games\Something Else"), "trailing separators are trimmed");
    let p = stand_in("", r"D:\Games\Old Game\\").unwrap();
    assert_eq!(p.name, "Old Game");
    let p = stand_in("", "D:/Games/Old Game/").unwrap();
    assert_eq!(p.name, "Old Game");
    let p = stand_in("Old Game", "").unwrap();
    assert_eq!(p.install_location, None, "no folder given, none assumed");
    assert!(stand_in("", "  ").is_none());
}

#[test]
fn the_stand_in_is_a_broken_entry_with_no_registry_key_or_uninstaller() {
    let p = stand_in("Old Game", r"D:\Games\Old Game").unwrap();
    assert!(p.health.as_ref().is_some_and(|h| h.orphaned), "so the forced path is taken");
    assert!(p.uninstall_string.is_none() && p.registry_key.is_none() && p.id.is_empty());
    assert_eq!(p.publisher, "");
}

#[test]
fn continue_hands_over_the_stand_in_and_leaves_the_form_alone() {
    let mut f = Forced::new("Old Game", r"D:\Games\Old Game", G);
    let fx = f.update(Msg::Continue);
    let [Effect::Continue(p)] = fx.as_slice() else { panic!("{fx:?}") };
    assert_eq!(p.name, "Old Game");
    assert_eq!(f.name, "Old Game", "the form is replaced by the app, not cleared here");
}

#[test]
fn browse_opens_one_folder_dialog_and_keeps_the_form_busy_until_it_answers() {
    let mut f = form();
    assert_eq!(f.update(Msg::Browse), [Effect::Browse { generation: G }]);
    assert!(f.busy());
    assert!(f.update(Msg::Browse).is_empty(), "a second click opens nothing");
    assert!(f.update(Msg::Close).is_empty(), "nor closes it under the dialog");
    assert!(f.update(Msg::Continue).is_empty(), "nor goes on while it is open");
    f.update(Msg::Picked(G, Ok(Some(r"E:\Stuff".into()))));
    assert!(!f.busy());
    assert_eq!(f.folder, r"E:\Stuff");
    assert_eq!(f.update(Msg::Close), [Effect::Close]);
}

#[test]
fn cancelling_the_folder_dialog_changes_nothing_and_a_failure_says_so() {
    let mut f = Forced::new("", r"C:\Keep", G);
    f.update(Msg::Browse);
    f.update(Msg::Picked(G, Ok(None)));
    assert_eq!(f.folder, r"C:\Keep");
    assert!(f.error.is_none());
    f.update(Msg::Browse);
    f.update(Msg::Picked(G, Err("no dialog".into())));
    assert_eq!(f.error.as_deref(), Some("no dialog"));
    assert!(!f.busy());
    f.update(Msg::Browse);
    assert!(f.error.is_none(), "the next try clears it");
}

#[test]
fn an_answer_for_another_form_is_dropped() {
    let mut f = form();
    f.update(Msg::Browse);
    assert!(f.update(Msg::Picked(G + 1, Ok(Some(r"E:\Other".into())))).is_empty());
    assert!(f.busy(), "still waiting for its own answer");
    assert_eq!(f.folder, "");
    // And one that arrives when nothing was asked for.
    let mut g = form();
    g.update(Msg::Picked(G, Ok(Some(r"E:\Other".into()))));
    assert_eq!(g.folder, "");
}
