//! The table's grid and its windowing: the numbers come from the real 3.x,
//! measured in a browser at a 1264 px window.

use prune_app::applications::grid::*;
use prune_core::programs::model::Program;

#[test]
fn the_narrow_grid_matches_3x_at_a_1264_px_window() {
    // Pane 1096: the row is 1084 wide (the panel's 1 px border each side and
    // the 10 px scrollbar are not the row's), Name came out 320 px and
    // Company 224 px.
    let c = columns(1096.0);
    assert!((c.name - 320.0).abs() < 1.0, "{}", c.name);
    assert!((c.publisher - 224.0).abs() < 1.0, "{}", c.publisher);
    assert_eq!((c.version, c.website), (None, None));
    assert_eq!((c.select, c.size, c.kind, c.installed, c.new, c.action), (30.0, 72.0, 52.0, 74.0, 46.0, 164.0));
}

#[test]
fn version_and_website_come_back_from_a_1380_px_window() {
    assert!(!is_wide(1380.0 - PANE_INSET - 1.0));
    assert!(is_wide(1380.0 - PANE_INSET));
    let c = columns(1700.0);
    assert_eq!(c.version, Some(128.0));
    assert!(c.website.unwrap() >= 92.0 && c.name > c.publisher && c.publisher > c.website.unwrap());
    // At the 900 px minimum window the pane cannot hold the floors: the grid
    // keeps them and the table scrolls sideways.
    let tight = columns(900.0 - PANE_INSET);
    assert_eq!((tight.name, tight.publisher), (190.0, 112.0));
    assert!(tight.total > 900.0 - PANE_INSET);
}

#[test]
fn the_row_is_as_wide_as_3x_lets_it_be() {
    // Pane 1096 holds a 1084 px row, and the tracks fill it exactly.
    assert!((columns(1096.0).total - 1084.0).abs() < 0.01);
    assert!((columns(1212.0).total - 1200.0).abs() < 0.01);
    // 3.x's `min-width` (`tableFloor`): the floors, the gaps and the padding.
    // Narrow 842 px, wide 1082 px; the row never goes under them.
    assert_eq!(columns(0.0).total, 842.0);
    // The narrow pane at the 1380 px window is the wide grid's first one.
    let first_wide = columns(WIDE_WINDOW - PANE_INSET);
    assert_eq!(first_wide.version, Some(128.0));
    assert!(first_wide.total >= 1082.0);
    // Wide with room to spare: 10 tracks, 9 gaps.
    let c = columns(1700.0);
    assert!((c.total - (1700.0 - 12.0)).abs() < 0.01);
}

#[test]
fn a_track_that_would_fall_under_its_floor_is_frozen_and_the_rest_share_what_is_left() {
    // At 850 the two share 298 px: Name's 1fr (175 px) falls under its 190
    // floor first and is frozen there; Company is then left 108 px, under its
    // 112, and is frozen too.
    let c = columns(850.0);
    assert_eq!((c.name, c.publisher), (190.0, 112.0));
    // With a little more room only Name is frozen, and Company takes the rest.
    let w = share(310.0, &[(190.0, 1.0), (112.0, 0.7)]);
    assert!(w[0] == 190.0 && (w[1] - 120.0).abs() < 0.01, "{w:?}");
}

/// Measured on 3.x at 1264 x 800: rows follow each other every 51.5 px with a
/// Folder button and every 44.25 px without, each figure counting the 1 px
/// divider above the row (the first row has none, so it is 50.5 or 43.25).
#[test]
fn rows_are_as_tall_as_3x_draws_them() {
    let with_folder = Program { install_location: Some(r"C:\x".into()), ..Program::default() };
    assert_eq!(row_height(&with_folder) + 1.0, 51.5);
    assert_eq!(row_height(&Program::default()) + 1.0, 44.25);
}

#[test]
fn only_the_rows_near_the_viewport_are_built() {
    let heights = vec![50.0; 200];
    let (first, last, above, below) = window(&heights, 0.0, 500.0);
    assert_eq!((first, above), (0, 0.0));
    assert!((10..30).contains(&last), "{last}");
    assert_eq!(above + heights[first..last].iter().sum::<f32>() + below, 10_000.0);

    let (first, last, above, below) = window(&heights, 5_000.0, 500.0);
    assert!(first > 80 && first < 100 && last > 110 && last < 125, "{first}..{last}");
    assert_eq!(above + heights[first..last].iter().sum::<f32>() + below, 10_000.0);

    // Scrolled past the end after the list shrank: nothing built, one spacer.
    assert_eq!(window(&heights, 99_000.0, 500.0).0, 200);
    assert_eq!(window(&[], 0.0, 500.0), (0, 0, 0.0, 0.0));
}
