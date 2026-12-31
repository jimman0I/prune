//! Text cut where it really stops fitting (3.x's `truncate`): measured with
//! the same text engine the window draws with, not estimated per glyph.

use prune_app::measure::{fit, fit_middle, width};
use prune_app::render::register_fonts;

fn ready() {
    register_fonts();
}

#[test]
fn a_wider_string_measures_wider_and_a_bigger_size_measures_bigger() {
    ready();
    let short = width("Steam", 12.5, false);
    assert!(short > 10.0, "a real width, not zero: {short}");
    assert!(width("Steam Link Beta", 12.5, false) > short);
    assert!(width("Steam", 25.0, false) > short * 1.8);
}

#[test]
fn glyphs_are_not_all_one_width() {
    ready();
    // An estimate from the font size would call these equal.
    let narrow = width("iiiiiiiiii", 12.5, false);
    let wide = width("WWWWWWWWWW", 12.5, false);
    assert!(wide > narrow * 2.0, "{narrow} vs {wide}");
    // A monospaced face is the same width per character, whatever it is.
    let a = width("iiiiiiiiii", 11.5, true);
    let b = width("WWWWWWWWWW", 11.5, true);
    assert!((a - b).abs() < 0.5, "{a} vs {b}");
}

#[test]
fn text_that_fits_is_left_alone() {
    ready();
    let w = width("Steam", 12.5, false);
    assert_eq!(fit("Steam", w + 0.5, 12.5, false), "Steam");
    assert_eq!(fit("Steam", w, 12.5, false), "Steam", "exactly full still fits");
    assert_eq!(fit("", 0.0, 12.5, false), "");
}

#[test]
fn text_that_does_not_fit_ends_in_an_ellipsis_that_fits() {
    ready();
    let text = "Microsoft Visual C++ 2015-2022 Redistributable (x64)";
    for room in [40.0, 90.0, 140.0, 200.0] {
        let cut = fit(text, room, 12.5, false);
        assert!(cut.ends_with('\u{2026}'), "{cut}");
        assert!(width(&cut, 12.5, false) <= room, "{cut} is {} wide in {room}", width(&cut, 12.5, false));
        assert!(text.starts_with(cut.trim_end_matches('\u{2026}')), "{cut} is a start of the text");
    }
}

#[test]
fn it_keeps_as_much_as_fits_not_a_letter_less() {
    ready();
    let text = "Microsoft Visual C++ 2015-2022 Redistributable (x64)";
    let room = 150.0;
    let cut = fit(text, room, 12.5, false);
    // One more character would not have fitted.
    let kept = cut.trim_end_matches('\u{2026}').chars().count();
    let more: String = text.chars().take(kept + 1).collect();
    assert!(width(&format!("{}\u{2026}", more.trim_end()), 12.5, false) > room, "{cut} left room unused");
}

#[test]
fn a_cut_is_wider_for_narrow_letters_than_for_wide_ones() {
    ready();
    // Same room, same character count: more narrow letters fit than wide ones.
    let narrow = fit(&"i".repeat(60), 100.0, 12.5, false).chars().count();
    let wide = fit(&"W".repeat(60), 100.0, 12.5, false).chars().count();
    assert!(narrow > wide * 2, "{narrow} vs {wide}");
}

#[test]
fn no_room_still_leaves_the_ellipsis_and_never_panics() {
    ready();
    assert_eq!(fit("Steam", 0.0, 12.5, false), "\u{2026}");
    assert_eq!(fit("Steam", -5.0, 12.5, false), "\u{2026}");
}

#[test]
fn it_does_not_split_a_character_in_other_scripts() {
    ready();
    for text in
        ["Αρχείο μετατροπέας προγραμμάτων", "ファイル変換ツール長い名前のプログラム", "برنامج تحويل الملفات الطويل"]
    {
        let cut = fit(text, 80.0, 12.5, false);
        assert!(cut.ends_with('\u{2026}'), "{text} does not fit 80 px: {cut}");
        assert!(text.starts_with(cut.trim_end_matches('\u{2026}')), "{cut} is a start of {text}");
        assert!(width(&cut, 12.5, false) <= 80.0, "{cut} overflows: {}", width(&cut, 12.5, false));
    }
}

#[test]
fn asking_twice_gives_the_same_answer() {
    ready();
    let a = fit("Microsoft Visual C++ 2015-2022 Redistributable", 130.0, 12.5, false);
    let b = fit("Microsoft Visual C++ 2015-2022 Redistributable", 130.0, 12.5, false);
    assert_eq!(a, b);
}

#[test]
fn a_path_is_cut_in_the_middle_and_keeps_its_start_and_its_file_name() {
    ready();
    let path = r"C:\Users\someone\AppData\Local\Steam\htmlcache\Default\Cache\Cache_Data\data_0";
    assert_eq!(fit_middle(path, 2000.0, 11.0, true), path, "one that fits is left alone");
    for room in [120.0, 247.0, 330.0] {
        let cut = fit_middle(path, room, 11.0, true);
        let (start, end) = cut.split_once('\u{2026}').expect("a cut path says so");
        assert!(path.starts_with(start) && path.ends_with(end), "{cut}");
        assert!(start.starts_with('C') && end.ends_with("data_0"), "{cut}");
        let wide = width(&cut, 11.0, true);
        assert!(wide <= room && wide > room - 14.0, "{cut} is {wide} wide in {room}");
    }
}

#[test]
fn a_middle_cut_survives_no_room_and_other_scripts() {
    ready();
    assert_eq!(fit_middle(r"C:\a", 0.0, 11.0, true), "\u{2026}");
    assert_eq!(fit_middle("", 0.0, 11.0, true), "");
    let cut = fit_middle(r"C:\Χρήστες\Λήψεις\Φωτογραφίες διακοπών\αρχείο.tmp", 160.0, 11.0, true);
    assert!(cut.ends_with(".tmp") && width(&cut, 11.0, true) <= 160.0, "{cut}");
}
