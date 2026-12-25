//! The Applications heading's buttons stay inside the page at the smallest
//! window, in a language with long words too.
use prune_app::app::{App, Message, Startup};
use prune_app::render::{self, Image};
use prune_app::screen::Screen;
use prune_core::settings::Settings;

/// The sharpest step between neighbours in the strip right of the page. The
/// page's background is a gradient, so anything drawn there shows as a step.
fn sharpest_past_the_page(image: &Image) -> u8 {
    let pixel = |x: u32, y: u32| &image.rgba[((y * image.width + x) * 4) as usize..][..3];
    let mut most = 0;
    for y in 60..160 {
        for x in 854..image.width - 1 {
            for (a, b) in pixel(x, y).iter().zip(pixel(x + 1, y)) {
                most = most.max(a.abs_diff(*b));
            }
        }
    }
    most
}

#[test]
fn no_heading_button_is_drawn_past_the_page() {
    render::register_fonts();
    for language in ["en", "de"] {
        let mut settings = Settings::default();
        settings.language = language.into();
        let mut a = App::new(Startup { settings, reduced_motion: true, ..Startup::default() });
        let _ = a.update(Message::Navigate(Screen::Applications));
        let size = iced::Size::new(900, 640);
        let image = render::draw_view(a.view(), a.palette(), a.is_dark(), size, 1.0, &[], None);
        let step = sharpest_past_the_page(&image);
        assert!(step <= 4, "{language}: something is drawn past the page ({step})");
    }
}
