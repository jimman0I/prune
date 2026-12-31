//! The accent in the running app: what it paints with, and picking one.

use accesskit::Role;
use iced::Color;
use prune_app::access::tree;
use prune_app::app::{App, Message};
use prune_app::render::{Options, settings_app};
use prune_app::settings::Msg;
use prune_app::settings::blocks::{Block, Control};
use prune_app::settings::fixture::Shot;
use prune_app::settings::state::{Slot, Tab};
use prune_app::theme::{palette, tinted};
use prune_core::accent::Accent;
use serde_json::json;

fn rgb(c: Color) -> [u8; 3] {
    [c.r, c.g, c.b].map(|v| (v * 255.0).round() as u8)
}

fn app() -> App {
    settings_app(Shot::Appearance, &Options::default())
}

#[test]
fn teal_paints_exactly_what_it_painted() {
    for dark in [true, false] {
        assert_eq!(tinted(dark, Accent::Teal), palette(dark));
    }
}

#[test]
fn another_accent_colours_what_was_teal_and_nothing_else() {
    for dark in [true, false] {
        let (old, new) = (palette(dark), tinted(dark, Accent::Purple));
        let tones = Accent::Purple.tones(dark);
        assert_eq!(rgb(new.accent_primary), tones.accent);
        assert_eq!(rgb(new.accent_primary_deep), tones.deep);
        assert_eq!(rgb(new.accent_ink), tones.ink);
        assert_eq!(rgb(new.accent_primary_soft), tones.accent);
        assert_eq!(new.accent_primary_soft.a, old.accent_primary_soft.a);
        // The glow behind the pages, at the strength it has today.
        for (was, is) in [(old.aurora_1, new.aurora_1), (old.aurora_2, new.aurora_2), (old.aurora_3, new.aurora_3)] {
            assert_eq!((rgb(is), is.a), (tones.accent, was.a));
        }
        assert_eq!(
            (new.bg_base, new.text_primary, new.danger, new.warning, new.success),
            (old.bg_base, old.text_primary, old.danger, old.warning, old.success)
        );
    }
}

#[test]
fn one_colour_is_one_palette_however_often_it_is_asked_for() {
    let first = tinted(true, Accent::Custom([9, 200, 90]));
    assert!(std::ptr::eq(first, tinted(true, Accent::Custom([9, 200, 90]))));
}

#[test]
fn picking_an_accent_repaints_the_app_at_once() {
    let mut app = app();
    assert_eq!(app.palette(), palette(true));
    let _ = app.update(Message::Settings(Msg::Set("accent", json!("pink"))));
    assert_eq!(app.palette(), tinted(true, Accent::Pink));
    let _ = app.update(Message::Settings(Msg::Set("accent", json!("teal"))));
    assert_eq!(app.palette(), palette(true));
}

// ---------------------------------------------------------------- the picker

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Settings(msg));
}

fn blocks(app: &App) -> Vec<Block> {
    let panels = prune_app::settings::tabs::panels(app.settings_page(), &app.settings_ctx());
    panels.into_iter().flat_map(|p| p.0).map(|(_, b)| b).collect()
}

fn swatches(app: &App) -> Vec<(String, bool, Msg)> {
    let found = blocks(app).into_iter().find_map(|b| match b {
        Block::Swatches { all, .. } => Some(all),
        _ => None,
    });
    found.expect("no accent swatches").into_iter().map(|s| (s.word, s.on, s.msg)).collect()
}

fn press(app: &mut App, swatch: usize) {
    let msg = swatches(app)[swatch].2.clone();
    send(app, msg);
}

fn channels(app: &App) -> Option<[u8; 3]> {
    blocks(app).into_iter().find_map(|b| match b {
        Block::Channels { rgb, .. } => Some(rgb),
        _ => None,
    })
}

fn says(app: &App, words: &str) -> bool {
    blocks(app).iter().any(|b| matches!(b, Block::Text { words: w, .. } if w.contains(words)))
}

fn accent(app: &App) -> Accent {
    Accent::of(app.settings())
}

fn typed(app: &mut App, text: &str) {
    send(app, Msg::Type(Slot::Accent, text.into()));
    send(app, Msg::Submit(Slot::Accent));
}

#[test]
fn appearance_offers_the_five_and_any_colour_by_name_with_teal_on() {
    let app = app();
    let got: Vec<(String, bool)> = swatches(&app).into_iter().map(|(word, on, _)| (word, on)).collect();
    let want = ["Teal", "Blue", "Purple", "Pink", "Grey", "Custom"];
    assert_eq!(got.iter().map(|(w, _)| w.as_str()).collect::<Vec<_>>(), want);
    assert_eq!(got.iter().map(|(_, on)| *on).collect::<Vec<_>>(), [true, false, false, false, false, false]);
    assert_eq!(channels(&app), None, "the sliders wait for Custom");
}

#[test]
fn custom_starts_from_the_colour_on_screen_and_opens_its_box_and_sliders() {
    let mut app = app();
    press(&mut app, 1);
    assert_eq!(accent(&app), Accent::Blue);
    press(&mut app, 5);
    assert_eq!(accent(&app), Accent::Custom([0x5b, 0x9c, 0xf5]));
    assert!(swatches(&app)[5].1);
    assert_eq!(channels(&app), Some([0x5b, 0x9c, 0xf5]));
}

#[test]
fn a_typed_colour_is_taken_and_what_is_not_one_is_said() {
    let mut app = app();
    press(&mut app, 5);
    typed(&mut app, "255, 136, 0");
    assert_eq!(accent(&app), Accent::Custom([255, 136, 0]));
    assert_eq!(channels(&app), Some([255, 136, 0]));
    typed(&mut app, "orange");
    assert_eq!(accent(&app), Accent::Custom([255, 136, 0]));
    assert!(says(&app, "That isn't a color"));
    typed(&mut app, "#3355ff");
    assert!(!says(&app, "That isn't a color"));
}

#[test]
fn a_slider_shows_the_colour_as_it_moves_and_takes_it_when_let_go() {
    let mut app = app();
    press(&mut app, 5);
    let was = accent(&app);
    send(&mut app, Msg::Channel(0, 200));
    send(&mut app, Msg::Channel(1, 30));
    assert_eq!(accent(&app), was, "the app is not repainted while it moves");
    assert_eq!(channels(&app).map(|c| [c[0], c[1]]), Some([200, 30]));
    send(&mut app, Msg::ChannelsDone);
    assert!(matches!(accent(&app), Accent::Custom([200, 30, _])));
}

#[test]
fn a_colour_like_a_warning_is_allowed_and_said() {
    let mut app = app();
    press(&mut app, 5);
    assert!(!says(&app, "warnings"));
    typed(&mut app, "#e62828");
    assert_eq!(accent(&app), Accent::Custom([0xe6, 0x28, 0x28]));
    assert!(says(&app, "warnings"));
}

#[test]
fn a_screen_reader_hears_the_colours_as_choices() {
    let app = app();
    let update = tree(&app.access_snapshot());
    let heard = |name: &str| {
        update.nodes.iter().any(|(_, n)| n.role() == Role::RadioButton && n.label().is_some_and(|l| l == name))
    };
    for name in ["Teal", "Blue", "Purple", "Pink", "Grey", "Custom"] {
        assert!(heard(name), "{name}");
    }
}

#[test]
fn appearance_is_its_own_tab_and_holds_the_theme_and_the_accent() {
    assert_eq!(Tab::ALL[..2], [Tab::General, Tab::Appearance]);
    let themes = |app: &App| {
        blocks(app).iter().any(|b| {
            matches!(b, Block::Row(r) if matches!(&r.control, Some(Control::Chips(all))
                if all.iter().any(|c| matches!(c.msg, Msg::Theme(_)))))
        })
    };
    let mut app = app();
    assert!(themes(&app));
    send(&mut app, Msg::Show(Tab::General));
    assert!(!themes(&app));
    assert!(!blocks(&app).iter().any(|b| matches!(b, Block::Swatches { .. })));
}

#[test]
fn a_whole_hex_colour_is_taken_as_it_is_typed() {
    let mut app = app();
    press(&mut app, 5);
    let before = accent(&app);
    send(&mut app, Msg::Type(Slot::Accent, "#ff88".into()));
    assert_eq!(accent(&app), before, "not a colour yet");
    send(&mut app, Msg::Type(Slot::Accent, "#ff8800".into()));
    assert_eq!(accent(&app), Accent::Custom([0xff, 0x88, 0x00]));
    send(&mut app, Msg::Type(Slot::Accent, "22aa44".into()));
    assert_eq!(accent(&app), Accent::Custom([0x22, 0xaa, 0x44]));
    // Three numbers wait for Enter: "25, 1, 5" is also the start of "25, 1, 50".
    send(&mut app, Msg::Type(Slot::Accent, "25, 1, 5".into()));
    assert_eq!(accent(&app), Accent::Custom([0x22, 0xaa, 0x44]));
}
