//! The app's icon: the four to pick from, in the accent colour.

use prune_app::appicon::{Design, Look, ico, pixels};
use prune_app::tray::{decode_png_rgba, ico_png};
use prune_core::settings::Settings;
use serde_json::json;

const PURPLE: [u8; 3] = [168, 139, 250];
const PINK: [u8; 3] = [240, 120, 182];

fn look(design: Design, accent: Option<[u8; 3]>) -> Look {
    Look { design, accent, light: false }
}

fn at(rgba: &[u8], size: u32, x: u32, y: u32) -> [u8; 4] {
    let i = ((y * size + x) * 4) as usize;
    rgba[i..i + 4].try_into().unwrap()
}

/// Every pixel that shows at all has this colour.
fn all_ink(rgba: &[u8]) -> Option<[u8; 3]> {
    let mut seen = rgba.as_chunks::<4>().0.iter().filter(|p| p[3] > 0).map(|p| [p[0], p[1], p[2]]);
    let first = seen.next()?;
    seen.all(|c| c == first).then_some(first)
}

#[test]
fn the_choice_is_kept_by_name_and_anything_else_is_todays() {
    let with = |word: &str| {
        let mut s = Settings::default();
        s.set_rest("appIcon", json!(word));
        Design::of(&s)
    };
    assert_eq!(Design::of(&Settings::default()), Design::Today);
    for design in Design::ALL {
        assert_eq!(with(design.word()), design);
    }
    assert_eq!(with("a-newer-one"), Design::Today);
    // The new leaf is 5.0's: not one of these.
    assert_eq!(with("leaf"), Design::Today);
    // Today's first; of the white ones the lines lead.
    assert_eq!(Design::ALL, [Design::Today, Design::WhiteLines, Design::WhiteSolid, Design::DarkSolid]);
}

#[test]
fn in_teal_todays_icon_is_the_very_file_prune_ships() {
    let shipped: &[u8] = include_bytes!("../../../../electron/build/icon.ico");
    assert_eq!(ico(look(Design::Today, None)), shipped);
}

#[test]
fn an_accent_colours_the_leaf_and_leaves_the_circle_and_the_shape() {
    let teal = pixels(look(Design::Today, None), 256);
    let purple = pixels(look(Design::Today, Some(PURPLE)), 256);
    // The navy of the circle, left of the leaf.
    assert_eq!(at(&teal, 256, 40, 128), at(&purple, 256, 40, 128));
    // The leaf, in both its halves.
    for (x, y) in [(115, 110), (170, 135)] {
        let [r, g, b, a] = at(&purple, 256, x, y);
        assert!(a == 255 && b > g && r > g, "{x},{y}: {:?}", [r, g, b]);
    }
    let alpha = |p: &[u8]| p.as_chunks::<4>().0.iter().map(|c| c[3]).collect::<Vec<_>>();
    assert_eq!(alpha(&teal), alpha(&purple));
}

#[test]
fn the_one_colour_ones_ignore_the_accent_and_follow_what_is_behind_them() {
    for design in [Design::WhiteLines, Design::WhiteSolid] {
        let on_dark = pixels(look(design, Some(PURPLE)), 64);
        assert_eq!(all_ink(&on_dark), Some([255, 255, 255]), "{design:?}");
        let on_light = pixels(Look { light: true, ..look(design, None) }, 64);
        assert_eq!(all_ink(&on_light), Some([23, 23, 26]), "{design:?}");
    }
    for light in [false, true] {
        let dark = pixels(Look { light, ..look(Design::DarkSolid, Some(PINK)) }, 64);
        assert_eq!(all_ink(&dark), Some([23, 23, 26]));
    }
    // Lines only shows less than the solid one.
    let shows = |d| pixels(look(d, None), 64).as_chunks::<4>().0.iter().map(|p| usize::from(p[3])).sum::<usize>();
    assert!(shows(Design::WhiteLines) * 4 < shows(Design::WhiteSolid) * 3);
}

#[test]
fn every_look_is_an_icon_file_windows_and_the_tray_can_read() {
    for design in Design::ALL {
        let file = ico(look(design, Some(PURPLE)));
        for size in [16, 32, 48, 256] {
            let png = ico_png(&file, size).unwrap_or_else(|| panic!("{design:?} at {size}"));
            let (rgba, width, height) = decode_png_rgba(png).expect("a picture");
            assert_eq!((width, height), (size, size));
            assert!(rgba.as_chunks::<4>().0.iter().any(|p| p[3] == 255), "{design:?} at {size}");
        }
    }
}
