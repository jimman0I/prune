//! What reaches the window's pixels. Only what changed is painted, so whatever
//! the renderer takes for unchanged and is not stays on the screen: here each
//! screen scrolls and moves through the real view, and what was painted piece by
//! piece has to be what painting all of it anew gives.
//!
//! What a frame costs: `cargo test --release -p prune-app --test painting --
//! --ignored --nocapture`.
use std::time::{Duration, Instant};

use iced::advanced::graphics::{Viewport, damage};
use iced::advanced::{clipboard, renderer};
use iced::{Event, Pixels, Point, Rectangle, Size, mouse, window};
use iced_runtime::user_interface::{Cache, UserInterface};
use iced_tiny_skia::{Layer, Renderer};
use prune_app::app::App;
use prune_app::render::{self, Options};
use prune_app::screen;

struct Window {
    size: Size<u32>,
    scale: f32,
    renderer: Renderer,
    cache: Option<Cache>,
    pixels: Vec<u8>,
    before: Vec<Layer>,
    at: Point,
}

impl Window {
    fn new(scale: f32, at: (f32, f32)) -> Self {
        Self::sized(Size::new(1264.0, 852.0), scale, at)
    }

    fn sized(size: Size, scale: f32, at: (f32, f32)) -> Self {
        let size = Size::new((size.width * scale) as u32, (size.height * scale) as u32);
        Window {
            size,
            scale,
            renderer: Renderer::new(screen::geist(iced::font::Weight::Normal), Pixels(16.0)),
            cache: Some(Cache::new()),
            pixels: vec![0; (size.width * size.height * 4) as usize],
            before: Vec::new(),
            at: Point::new(at.0, at.1),
        }
    }

    /// One frame at `now`: how long view and layout, update, record and paint
    /// took, and how much of the window was painted.
    fn frame(&mut self, app: &App, wheel: f32, now: Instant) -> ([Duration; 4], f32) {
        let viewport = Viewport::with_physical_size(self.size, self.scale);
        let logical = viewport.logical_size();
        let cursor = mouse::Cursor::Available(self.at);
        let mut took = [Duration::ZERO; 4];
        let t = Instant::now();
        let cache = self.cache.take().expect("the last frame left it");
        let mut ui = UserInterface::build(app.view(), logical, cache, &mut self.renderer);
        took[0] = t.elapsed();
        let t = Instant::now();
        let delta = mouse::ScrollDelta::Pixels { x: 0.0, y: wheel };
        let events = [
            Event::Mouse(mouse::Event::CursorMoved { position: self.at }),
            Event::Mouse(mouse::Event::WheelScrolled { delta }),
            Event::Window(window::Event::RedrawRequested(now)),
        ];
        let _ = ui.update(&events, cursor, &mut self.renderer, &mut clipboard::Null, &mut Vec::new());
        took[1] = t.elapsed();
        let t = Instant::now();
        let style = renderer::Style { text_color: app.palette().text_primary };
        ui.draw(&mut self.renderer, &iced::Theme::Dark, &style, cursor);
        self.cache = Some(ui.into_cache());
        took[2] = t.elapsed();
        let t = Instant::now();
        let layers = self.renderer.layers().to_vec();
        let changed = damage::diff(&self.before, &layers, |l| vec![l.bounds], Layer::damage);
        let size = self.size;
        let mut pixels = tiny_skia::PixmapMut::from_bytes(&mut self.pixels, size.width, size.height).expect("pixels");
        self.renderer.draw(&mut pixels, &viewport, &changed, app.palette().bg_base);
        took[3] = t.elapsed();
        self.before = layers;
        let regions = iced_tiny_skia::regions(&changed, self.scale, size);
        let area: u32 = regions.iter().map(|r| r.width * r.height).sum();
        (took, area as f32 / (size.width * size.height) as f32)
    }

    /// Where the pixels are not what painting the whole window gives. A pixel or
    /// two on a round corner may come out a shade apart; what is left behind is
    /// more of them, or further off.
    fn wrong(&mut self, app: &App) -> Vec<(u32, u32)> {
        let size = self.size;
        let viewport = Viewport::with_physical_size(size, self.scale);
        let mut whole = vec![0; self.pixels.len()];
        let mut pixels = tiny_skia::PixmapMut::from_bytes(&mut whole, size.width, size.height).expect("pixels");
        let all = [Rectangle::with_size(viewport.logical_size())];
        self.renderer.draw(&mut pixels, &viewport, &all, app.palette().bg_base);
        let apart = |(a, b): (&[u8; 4], &[u8; 4])| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b)).max().unwrap_or(0);
        let (was, is) = (self.pixels.as_chunks::<4>().0.iter(), whole.as_chunks::<4>().0.iter());
        let wrong: Vec<(usize, u8)> = was.zip(is).map(apart).enumerate().filter(|(_, by)| *by > 6).collect();
        if wrong.len() < 10 && wrong.iter().all(|(_, by)| *by <= 32) {
            return Vec::new();
        }
        wrong.iter().map(|(i, _)| (*i as u32 % size.width, *i as u32 / size.width)).collect()
    }
}

fn screens(o: &Options) -> Vec<(&'static str, App, (f32, f32))> {
    use prune_app::{dashboard, deep_clean, disk_map, settings, startup};
    vec![
        ("dashboard", render::dashboard_app(dashboard::fixture::Shot::Found, o), (640.0, 500.0)),
        ("deep clean", render::deep_clean_app(deep_clean::fixture::Shot::Scanned, o), (400.0, 500.0)),
        ("startup", render::startup_app(startup::fixture::Shot::Listed, o), (640.0, 500.0)),
        ("disk map", render::disk_map_app(disk_map::fixture::Shot::Scanned, o), (640.0, 300.0)),
        ("settings", render::settings_app(settings::fixture::Shot::Cleanup, o), (640.0, 500.0)),
        ("applications", render::applications_app(o), (640.0, 500.0)),
    ]
}

#[test]
fn scrolling_leaves_nothing_behind() {
    for scale in [1.0, 1.25] {
        for (name, app, at) in screens(&Options::default()) {
            let mut window = Window::new(scale, at);
            let now = Instant::now();
            let mut moved = 0.0;
            for (i, wheel) in [0.0, -18.0, -37.0, -1.0, -120.0, 55.0, -400.0, 90.0].into_iter().enumerate() {
                let (_, share) = window.frame(&app, wheel, now + Duration::from_millis(16 * i as u64));
                moved += if i > 0 { share } else { 0.0 };
                let wrong = window.wrong(&app);
                assert!(wrong.is_empty(), "{name} at {scale}, step {i}: {} left, {:?}", wrong.len(), wrong.first());
            }
            assert!(moved > 0.1, "{name}: nothing scrolled");
        }
    }
}

/// 3.x's ring turns where it is. The renderer once drew it along a line towards
/// the window's corner, and left it there.
#[test]
fn what_turns_while_something_runs_leaves_nothing_behind() {
    use prune_app::{deep_clean, disk_map};
    let o = Options::default();
    for scale in [1.0, 1.25] {
        for (name, app) in [
            ("deep clean", render::deep_clean_app(deep_clean::fixture::Shot::Scanning, &o)),
            ("cleaning", render::deep_clean_app(deep_clean::fixture::Shot::Cleaning, &o)),
            ("disk map", render::disk_map_app(disk_map::fixture::Shot::Fast, &o)),
        ] {
            let mut window = Window::new(scale, (2.0, 2.0));
            let now = Instant::now();
            for i in 0..12 {
                window.frame(&app, 0.0, now + Duration::from_millis(97 * i));
                let wrong = window.wrong(&app);
                assert!(wrong.is_empty(), "{name} at {scale}, step {i}: {} left, {:?}", wrong.len(), wrong.first());
            }
        }
    }
}

#[test]
#[ignore = "a measurement, not a check"]
fn what_a_scrolled_frame_costs() {
    for size in [Size::new(1264.0, 852.0), Size::new(1920.0, 1032.0)] {
        println!("{size:?}, ms per frame:");
        println!("{:14}{:>8}{:>8}{:>8}{:>8}{:>9}", "", "build", "update", "record", "paint", "painted");
        for (name, app, at) in screens(&Options::default()) {
            let mut window = Window::sized(size, 1.0, at);
            let (mut spent, mut painted) = ([Duration::ZERO; 4], 0.0);
            for i in 0..63 {
                let wheel = if i / 8 % 2 == 0 { -60.0 } else { 60.0 };
                let (took, share) = window.frame(&app, wheel, Instant::now());
                // The first few fill the caches.
                if i >= 3 {
                    (0..4).for_each(|i| spent[i] += took[i]);
                    painted += share;
                }
            }
            let ms = spent.map(|d| d.as_secs_f64() * 1000.0 / 60.0);
            let share = painted / 60.0 * 100.0;
            println!("{name:14}{:8.2}{:8.2}{:8.2}{:8.2}{share:8.0}%", ms[0], ms[1], ms[2], ms[3]);
        }
    }
}
