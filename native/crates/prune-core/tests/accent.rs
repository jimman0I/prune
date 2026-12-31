//! The accent colour: what is stored, what is typed, and that every one of
//! them can be read in both themes.

use prune_core::accent::{Accent, contrast, over, read_colour, surfaces};
use prune_core::settings::Settings;
use serde_json::Value;

/// Words in the accent, on the page, on a card and on its own soft fill; and
/// the words on a filled button, at rest and under the pointer.
fn readable(accent: Accent, dark: bool) -> Result<(), String> {
    let t = accent.tones(dark);
    let s = surfaces(dark);
    let soft = over(t.accent, s.soft_alpha, s.panel);
    let pairs = [
        ("page", t.accent, s.page),
        ("card", t.accent, s.panel),
        ("soft fill", t.accent, soft),
        ("button", t.ink, t.accent),
        ("button under the pointer", t.ink, t.deep),
    ];
    for (where_, words, under) in pairs {
        let c = contrast(words, under);
        if c < 4.5 {
            return Err(format!("{accent:?} dark={dark}: {c:.2} on {where_}"));
        }
    }
    Ok(())
}

#[test]
fn teal_is_the_default_and_is_the_teal_prune_has_today() {
    assert_eq!(Accent::default(), Accent::Teal);
    let dark = Accent::Teal.tones(true);
    assert_eq!((dark.accent, dark.deep, dark.ink), ([0x18, 0xa9, 0xc2], [0x14, 0x8b, 0x9f], [0x09, 0x09, 0x0b]));
    let light = Accent::Teal.tones(false);
    assert_eq!((light.accent, light.deep, light.ink), ([0x11, 0x72, 0x8d], [0x0e, 0x5d, 0x73], [0xff, 0xff, 0xff]));
}

#[test]
fn the_five_can_be_read_in_both_themes() {
    for accent in Accent::PRESETS {
        for dark in [true, false] {
            readable(accent, dark).unwrap();
        }
    }
}

#[test]
fn any_colour_at_all_can_be_read_in_both_themes() {
    let steps = [0u8, 51, 102, 153, 204, 255];
    for r in steps {
        for g in steps {
            for b in steps {
                for dark in [true, false] {
                    readable(Accent::Custom([r, g, b]), dark).unwrap();
                }
            }
        }
    }
}

#[test]
fn a_colour_that_already_reads_is_left_as_it_was_picked() {
    assert_eq!(Accent::Custom([0x5b, 0x9c, 0xf5]).tones(true).accent, [0x5b, 0x9c, 0xf5]);
    assert_eq!(Accent::Custom([0x1d, 0x5f, 0xc4]).tones(false).accent, [0x1d, 0x5f, 0xc4]);
}

#[test]
fn hex_and_rgb_are_both_read() {
    for typed in ["#ff8800", "FF8800", " #f80 ", "255, 136, 0", "255 136 0", "rgb(255,136,0)"] {
        assert_eq!(read_colour(typed), Some([255, 136, 0]), "{typed:?}");
    }
    for typed in ["", "#ff88", "256, 0, 0", "1, 2", "orange", "#gg8800", "1,2,3,4"] {
        assert_eq!(read_colour(typed), None, "{typed:?}");
    }
}

#[test]
fn it_is_stored_by_name_or_as_hex_and_anything_else_is_teal() {
    for accent in Accent::PRESETS.into_iter().chain([Accent::Custom([1, 2, 3])]) {
        let mut s = Settings::default();
        s.set_rest("accent", Value::String(accent.stored()));
        assert_eq!(Accent::of(&s), accent);
    }
    assert_eq!(Accent::Custom([1, 2, 255]).stored(), "#0102ff");
    let mut s = Settings::default();
    assert_eq!(Accent::of(&s), Accent::Teal);
    for bad in [Value::String("mauve".into()), Value::Bool(true), Value::String("#12".into())] {
        s.set_rest("accent", bad);
        assert_eq!(Accent::of(&s), Accent::Teal);
    }
}

#[test]
fn a_colour_like_red_or_amber_is_said_to_look_like_a_warning() {
    for like in [[230, 40, 40], [245, 158, 11], [255, 0, 40]] {
        assert!(Accent::Custom(like).looks_like_a_warning(), "{like:?}");
    }
    for unlike in [[0x18, 0xa9, 0xc2], [160, 60, 200], [128, 128, 128], [60, 180, 75], [120, 100, 90]] {
        assert!(!Accent::Custom(unlike).looks_like_a_warning(), "{unlike:?}");
    }
    assert!(Accent::PRESETS.iter().all(|a| !a.looks_like_a_warning()));
}
