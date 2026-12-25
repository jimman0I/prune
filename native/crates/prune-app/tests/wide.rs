//! A maximized window is used to its right edge: 3.x stopped its pages at
//! 1400 px, which left everything at the left of one.

use iced::Size;
use prune_app::app::App;
use prune_app::render::{self, Options};

fn screens(o: &Options) -> Vec<(&'static str, App)> {
    vec![
        ("dashboard", render::dashboard_app(prune_app::dashboard::fixture::Shot::Found, o)),
        ("deep clean", render::deep_clean_app(prune_app::deep_clean::fixture::Shot::Scanned, o)),
        ("disk map", render::disk_map_app(prune_app::disk_map::fixture::Shot::Scanned, o)),
        ("duplicates", render::duplicates_app(prune_app::duplicates::fixture::Shot::Ticked, o)),
        ("quarantine", render::quarantine_app(prune_app::quarantine::fixture::Shot::Held, o)),
        ("settings", render::settings_app(prune_app::settings::fixture::Shot::General, o)),
        ("startup", render::startup_app(prune_app::startup::fixture::Shot::Listed, o)),
        ("applications", render::applications_app(o)),
    ]
}

#[test]
fn every_screen_reaches_the_right_edge_of_a_maximized_window() {
    let o = Options::default();
    let size = Size::new(1920u32, 1032u32);
    for (name, app) in &screens(&o) {
        let image = render::draw_view(app.view(), app.palette(), app.is_dark(), size, 1.0, &[], None);
        // Words are bright, and the page behind them is not. Under the title
        // bar, whose buttons are always there; 48 px of padding at the right.
        let bright = |x: u32, y: u32| image.rgba[((y * image.width + x) * 4 + 1) as usize] > 120;
        let last = (60..900).flat_map(|y| (0..1880).map(move |x| (x, y))).filter(|&(x, y)| bright(x, y));
        let last = last.map(|(x, _)| x).max().unwrap_or(0);
        assert!(last > 1800, "{name}: nothing to the right of {last}");
    }
}
