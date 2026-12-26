//! The pictures on the More features cards: one set, each in the middle of its
//! tile and about as large as the others.
use iced::Size;
use prune_app::app::{App, Startup};
use prune_app::features::{self, OPTIONAL};
use prune_app::render::draw_view;

/// The tile drawn on its own.
const WIDE: u32 = 200;
const TALL: u32 = 104;

/// Where the lines are: the box round every pixel that is not the tile's colour.
/// The edge is left out, where the tile's round corners are.
fn drawn(screen: prune_app::screen::Screen) -> (u32, u32, u32, u32) {
    let a = App::new(Startup::default());
    let image =
        draw_view(features::art(screen, a.palette()), a.palette(), a.is_dark(), Size::new(WIDE, TALL), 1.0, &[], None);
    let at = |x: u32, y: u32| {
        let i = ((y * image.width + x) * 4) as usize;
        [image.rgba[i], image.rgba[i + 1], image.rgba[i + 2]]
    };
    let tile = at(20, TALL / 2);
    let ink = |x: u32, y: u32| at(x, y).iter().zip(tile).any(|(a, b)| a.abs_diff(b) > 12);
    let mut found = (WIDE, TALL, 0, 0);
    for y in 12..TALL - 12 {
        for x in 12..WIDE - 12 {
            if ink(x, y) {
                found = (found.0.min(x), found.1.min(y), found.2.max(x), found.3.max(y));
            }
        }
    }
    found
}

#[test]
fn every_picture_is_in_the_middle_of_its_tile_and_of_one_size() {
    let mut wrong = Vec::new();
    for screen in OPTIONAL {
        let (left, top, right, bottom) = drawn(screen);
        assert!(right > left && bottom > top, "{screen:?} has no picture");
        let (across, down) = (i64::from(left + right) / 2, i64::from(top + bottom) / 2);
        let longest = (right - left).max(bottom - top);
        if (across - i64::from(WIDE / 2)).abs() > 3 || (down - i64::from(TALL / 2)).abs() > 3 {
            wrong.push(format!("{screen:?} centred at {across},{down}"));
        }
        if !(32..=48).contains(&longest) {
            wrong.push(format!("{screen:?} is {longest} px"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
