//! The chosen icon in the running app, on Appearance and on the shortcuts.

use accesskit::Role;
use prune_app::app::{App, Message};
use prune_app::appicon::{Design, Look, point_shortcuts};
use prune_app::render::{Options, settings_app};
use prune_app::settings::Msg;
use prune_app::settings::blocks::{Block, IconChoice};
use prune_app::settings::fixture::Shot;
use prune_core::accent::Accent;
use prune_core::settings::ThemeChoice;
use prune_core::startup::shortcut::{self, Shortcut};
use serde_json::json;

fn app(theme: ThemeChoice) -> App {
    settings_app(Shot::Appearance, &Options { theme, ..Options::default() })
}

fn set(a: &mut App, key: &'static str, value: &str) {
    let _ = a.update(Message::Settings(Msg::Set(key, json!(value))));
}

fn choices(a: &App) -> Vec<IconChoice> {
    let panels = prune_app::settings::tabs::panels(a.settings_page(), &a.settings_ctx());
    let found = panels.into_iter().flat_map(|p| p.0).find_map(|(_, block)| match block {
        Block::Icons { all, .. } => Some(all),
        _ => None,
    });
    found.expect("the icons")
}

#[test]
fn the_icon_wanted_follows_the_choice_and_the_accent() {
    let mut a = app(ThemeChoice::Dark);
    assert_eq!(a.taskbar_icon(), Look { design: Design::Today, accent: None, light: false });
    set(&mut a, "accent", "purple");
    assert_eq!(a.taskbar_icon().accent, Some(Accent::Purple.tones(true).accent));
    set(&mut a, "appIcon", "solid");
    assert_eq!(a.taskbar_icon().design, Design::WhiteSolid);
    assert_eq!(a.logo_look().design, Design::WhiteSolid);
}

#[test]
fn the_logo_inside_prune_reads_on_the_apps_theme() {
    let mut a = app(ThemeChoice::Light);
    set(&mut a, "appIcon", "lines");
    assert!(a.logo_look().light);
}

#[test]
fn appearance_shows_the_four_side_by_side_and_marks_the_one_in_use() {
    let mut a = app(ThemeChoice::Dark);
    let all = choices(&a);
    assert_eq!(all.iter().map(|c| c.look.design).collect::<Vec<_>>(), Design::ALL);
    assert_eq!(all.iter().filter(|c| c.on).map(|c| c.look.design).collect::<Vec<_>>(), [Design::Today]);
    let pick = all[2].msg.clone();
    let _ = a.update(Message::Settings(pick));
    assert!(choices(&a)[2].on);
    let nodes = prune_app::access::tree(&a.access_snapshot()).nodes;
    for choice in choices(&a) {
        let radio = |(_, n): &(_, accesskit::Node)| n.role() == Role::RadioButton && n.label() == Some(&choice.word);
        assert!(nodes.iter().any(radio), "{}", choice.word);
    }
}

#[cfg(windows)]
#[test]
fn only_shortcuts_to_this_copy_take_the_icon_and_the_first_one_gives_it_back() {
    let dir = std::env::temp_dir().join(format!("prune-icon-shortcuts-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("Prune.exe");
    let other = dir.join("Other.exe");
    std::fs::write(&exe, b"x").unwrap();
    std::fs::write(&other, b"x").unwrap();
    let make = |name: &str, target: &std::path::Path| {
        let path = dir.join(name);
        let _ = std::fs::remove_file(&path);
        let s = Shortcut { target: target.display().to_string(), ..Shortcut::default() };
        shortcut::write(&path, &s).unwrap();
        path
    };
    let paths = vec![make("Prune.lnk", &exe), make("Other.lnk", &other), dir.join("missing.lnk")];
    let icons = dir.join("icons");
    let icon_of = |i: usize| shortcut::read(&paths[i].display().to_string()).unwrap().icon.0;

    point_shortcuts(&paths, &exe, &icons, Look { design: Design::Today, accent: Some([9, 8, 7]), light: false });
    let file = icon_of(0);
    assert!(file.ends_with(".ico") && std::path::Path::new(&file).is_file(), "{file}");
    assert_eq!(icon_of(1), "");

    // Another look is another file, so Windows does not show the old picture,
    // and the one before is cleared away.
    point_shortcuts(&paths, &exe, &icons, Look { design: Design::Today, accent: Some([1, 2, 3]), light: false });
    assert_ne!(icon_of(0), file);
    assert!(!std::path::Path::new(&file).exists());

    point_shortcuts(&paths, &exe, &icons, Look { design: Design::Today, accent: None, light: false });
    assert_eq!(icon_of(0).to_lowercase(), exe.display().to_string().to_lowercase());
    std::fs::remove_dir_all(&dir).unwrap();
}

// Windows keeps a folder's long name in a shortcut, and a program can be
// started by a short one, or by any other way of writing the same place.
#[cfg(windows)]
#[test]
fn a_shortcut_to_this_copy_written_another_way_is_still_this_copy() {
    let dir = std::env::temp_dir().join(format!("prune-icon-spelling-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("Prune.exe");
    std::fs::write(&exe, b"x").unwrap();
    let path = dir.join("Prune.lnk");
    let s = Shortcut { target: exe.display().to_string(), ..Shortcut::default() };
    shortcut::write(&path, &s).unwrap();

    let started_as = dir.join(".").join("Prune.exe");
    let paths = [path.clone()];
    let look = Look { design: Design::Today, accent: Some([9, 8, 7]), light: false };
    point_shortcuts(&paths, &started_as, &dir.join("icons"), look);
    let icon = shortcut::read(&path.display().to_string()).unwrap().icon.0;
    assert!(icon.ends_with(".ico"), "{icon:?}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_picker_shows_each_as_it_will_sit_on_the_taskbar() {
    // A dark taskbar under a light app.
    let a = app(ThemeChoice::Light);
    assert!(choices(&a).iter().all(|c| !c.look.light));
}

#[test]
fn the_dark_one_is_not_lost_in_prunes_own_dark_title_bar() {
    let mut a = app(ThemeChoice::Dark);
    set(&mut a, "appIcon", "dark");
    assert_eq!(a.taskbar_icon().design, Design::DarkSolid);
    assert_eq!(a.logo_look().design, Design::WhiteSolid);
    let mut a = app(ThemeChoice::Light);
    set(&mut a, "appIcon", "dark");
    assert_eq!(a.logo_look().design, Design::DarkSolid);
}
