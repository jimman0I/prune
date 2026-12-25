//! `Prune.exe --render-screens <dir>`: every screen as a PNG, so the UI can
//! be checked without a person at the keyboard.
//!
//! No window is made. The view is laid out and drawn by iced's tiny-skia
//! renderer straight into a pixel buffer (the same code path a window's
//! `screenshot` uses), so nothing flashes on screen, no GPU or display is
//! needed, and it can run while the real Prune is open: it takes neither the
//! single-instance mutex nor `window-state.json` nor `settings.json`. It
//! starts from default settings plus the flags.

use std::borrow::Cow;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Once;

use iced::advanced::graphics::Viewport;
use iced::advanced::graphics::text::font_system;
use iced::advanced::layout::{Layout, Limits};
use iced::advanced::renderer;
use iced::advanced::widget::Tree;
use iced::advanced::{Shell, clipboard};
use iced::{Element, Event, Pixels, Point, Size, mouse};
use iced_tiny_skia::window::compositor::screenshot;

use prune_core::settings::{Settings, ThemeChoice};

use crate::app::{App, Message, Startup};
use crate::screen::{self, Screen};
use crate::theme::{self, Palette};
use crate::window_state::{DEFAULT_HEIGHT, DEFAULT_WIDTH, MIN_HEIGHT, MIN_WIDTH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RailMode {
    Collapsed,
    Expanded,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Options {
    /// What the Applications screen shows: made-up rows, never this machine's.
    pub applications: crate::applications::fixture::Fixture,
    pub theme: ThemeChoice,
    pub lang: String,
    pub scale: f32,
    pub rail: RailMode,
    /// Only the pictures whose file name starts with this.
    pub only: String,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            applications: crate::applications::fixture::Fixture::Loaded,
            theme: ThemeChoice::Dark,
            lang: "en".into(),
            scale: 1.0,
            rail: RailMode::Collapsed,
            only: String::new(),
        }
    }
}

/// Straight RGBA, row by row.
#[derive(Debug, Clone)]
pub struct Image {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

fn theme_name(t: ThemeChoice) -> &'static str {
    match t {
        ThemeChoice::Light => "light",
        _ => "dark",
    }
}

/// `<screen>-<theme>-<lang>-<scale>.png`.
pub fn file_name(screen: Screen, o: &Options) -> String {
    format!("{}-{}-{}-{}.png", screen.key(), theme_name(o.theme), o.lang, o.scale)
}

pub fn register_fonts() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        if let Ok(mut fonts) = font_system().write() {
            for bytes in theme::font_bytes() {
                fonts.load_font(Cow::Borrowed(bytes));
            }
        }
    });
}

/// The client area of the default window at `scale`, in physical pixels:
/// the 1280x860 DIP window (3.x's bounds, and so the app's, are the outer
/// rectangle) less the borders Windows keeps around it at that DPI (the
/// caption is the app's own title bar, drawn in the client area). That is
/// the size the real window's content has on a display with room for the
/// default (on a smaller one the window is fitted to the work area, see
/// [`crate::window_state::centred_in`]). Off Windows there is no frame to
/// take off, so the render is the outer size.
pub fn default_client_px(scale: f32) -> Size<u32> {
    #[cfg(windows)]
    let (fw, fh) = crate::window_state::win32::frame_px((96.0 * scale).round() as u32);
    #[cfg(not(windows))]
    let (fw, fh) = (0, 0);
    let outer = |dip: f64| (dip * f64::from(scale)).round() as u32;
    Size::new(outer(DEFAULT_WIDTH).saturating_sub(fw), outer(DEFAULT_HEIGHT).saturating_sub(fh))
}

/// The client area of the narrowest window the app lets itself become.
pub fn narrow_client_px(scale: f32) -> Size<u32> {
    let whole = default_client_px(scale);
    let less = |dip: f64| (dip * f64::from(scale)).round() as u32;
    let width = whole.width - less(DEFAULT_WIDTH - f64::from(MIN_WIDTH));
    Size::new(width, whole.height - less(DEFAULT_HEIGHT - f64::from(MIN_HEIGHT)))
}

/// One screen, drawn at the default window's client size (see
/// [`default_client_px`]) at the scale.
pub fn render_screen(screen: Screen, o: &Options) -> Image {
    let app = open_app(screen, o);
    draw(&app, o)
}

/// The app with `screen` open and made-up contents in it.
fn open_app(screen: Screen, o: &Options) -> App {
    let mut app = open_plain(screen, o);
    if screen == Screen::Applications {
        app.load_applications_fixture(o.applications);
    }
    if screen == Screen::Dashboard {
        app = dashboard_app(crate::dashboard::fixture::Shot::Found, o);
    }
    if screen == Screen::DeepClean {
        app = deep_clean_app(crate::deep_clean::fixture::Shot::Scanned, o);
    }
    if screen == Screen::DiskMap {
        app = disk_map_app(crate::disk_map::fixture::Shot::Scanned, o);
    }
    if screen == Screen::Duplicates {
        app = duplicates_app(crate::duplicates::fixture::Shot::Ticked, o);
    }
    if screen == Screen::Quarantine {
        app = quarantine_app(crate::quarantine::fixture::Shot::Held, o);
    }
    if screen == Screen::Settings {
        app = settings_app(crate::settings::fixture::Shot::General, o);
    }
    if screen == Screen::Startup {
        app = startup_app(crate::startup::fixture::Shot::Listed, o);
    }
    if o.rail == RailMode::Expanded {
        let _ = app.update(Message::RailHover(true));
    }
    app
}

/// The app on Deep Clean, in the state `shot`.
pub fn deep_clean_app(shot: crate::deep_clean::fixture::Shot, o: &Options) -> App {
    let mut app = open_plain(Screen::DeepClean, o);
    crate::deep_clean::fixture::show(&mut app, shot);
    app
}

/// The app on the Disk Map, in the state `shot`.
pub fn disk_map_app(shot: crate::disk_map::fixture::Shot, o: &Options) -> App {
    let mut app = open_plain(Screen::DiskMap, o);
    crate::disk_map::fixture::show(&mut app, shot);
    app
}

/// The app on Duplicates, in the state `shot`.
pub fn duplicates_app(shot: crate::duplicates::fixture::Shot, o: &Options) -> App {
    let mut app = open_plain(Screen::Duplicates, o);
    crate::duplicates::fixture::show(&mut app, shot);
    app
}

/// The app on Quarantine, in the state `shot`.
pub fn quarantine_app(shot: crate::quarantine::fixture::Shot, o: &Options) -> App {
    let mut app = open_plain(Screen::Quarantine, o);
    crate::quarantine::fixture::show(&mut app, shot);
    app
}

/// The app on Settings, in the state `shot`.
pub fn settings_app(shot: crate::settings::fixture::Shot, o: &Options) -> App {
    let mut app = open_plain(Screen::Settings, o);
    crate::settings::fixture::show(&mut app, shot);
    app
}

/// The app with Report a bug or What's new open, in the state `shot`.
pub fn notice_app(shot: crate::notices_fixture::Shot, o: &Options) -> App {
    let mut app = open_plain(Screen::Dashboard, o);
    crate::notices_fixture::show(&mut app, shot);
    app
}

/// The app on Startup, in the state `shot`.
pub fn startup_app(shot: crate::startup::fixture::Shot, o: &Options) -> App {
    let mut app = open_plain(Screen::Startup, o);
    crate::startup::fixture::show(&mut app, shot);
    app
}

/// The app on the Dashboard, in the state `shot`.
pub fn dashboard_app(shot: crate::dashboard::fixture::Shot, o: &Options) -> App {
    let mut app = open_plain(Screen::Dashboard, o);
    crate::dashboard::fixture::show(&mut app, shot);
    app
}

/// The app on Applications, with the rows `o` asks for.
pub fn applications_app(o: &Options) -> App {
    open_app(Screen::Applications, o)
}

/// The app with `screen` open and nothing in it yet.
fn open_plain(screen: Screen, o: &Options) -> App {
    register_fonts();
    let mut settings = Settings::default();
    settings.theme = if o.theme == ThemeChoice::Light { ThemeChoice::Light } else { ThemeChoice::Dark };
    settings.theme_synced = true;
    settings.language = o.lang.clone();
    // Reduced motion makes every transition land at once.
    let mut app = App::new(Startup { settings, reduced_motion: true, ..Startup::default() });
    // The task a first visit returns (its load) is dropped, never run: the
    // screen is filled with made-up things instead.
    let _ = app.update(Message::Navigate(screen));
    app
}

/// Every Disk Map state into `dir`, at the default window, at the narrowest one
/// and at one long enough for the whole page.
pub fn render_disk_map(dir: &Path, o: &Options) -> io::Result<Vec<PathBuf>> {
    fs::create_dir_all(dir)?;
    let mut files = Vec::new();
    for shot in crate::disk_map::fixture::SHOTS {
        if !wanted(o, &format!("disk-map-{}-", shot.name())) {
            continue;
        }
        let app = disk_map_app(shot, o);
        for (width, size) in [
            ("default", default_client_px(o.scale)),
            ("narrow", narrow_client_px(o.scale)),
            ("long", Size::new(default_client_px(o.scale).width, (1_700.0 * o.scale) as u32)),
        ] {
            let img = draw_view(app.view(), app.palette(), app.is_dark(), size, o.scale, &[], None);
            let name = format!("disk-map-{}-{width}-{}-{}-{}.png", shot.name(), theme_name(o.theme), o.lang, o.scale);
            let path = dir.join(name);
            write_png(&path, &img)?;
            files.push(path);
        }
    }
    Ok(files)
}

/// Every Quarantine state into `dir`, at the default window and the narrowest one.
pub fn render_quarantine(dir: &Path, o: &Options) -> io::Result<Vec<PathBuf>> {
    fs::create_dir_all(dir)?;
    let mut files = Vec::new();
    for shot in crate::quarantine::fixture::SHOTS {
        if !wanted(o, &format!("quarantine-{}-", shot.name())) {
            continue;
        }
        let app = quarantine_app(shot, o);
        for (width, size) in [("default", default_client_px(o.scale)), ("narrow", narrow_client_px(o.scale))] {
            let img = draw_view(app.view(), app.palette(), app.is_dark(), size, o.scale, &[], None);
            let name = format!("quarantine-{}-{width}-{}-{}-{}.png", shot.name(), theme_name(o.theme), o.lang, o.scale);
            let path = dir.join(name);
            write_png(&path, &img)?;
            files.push(path);
        }
    }
    Ok(files)
}

/// Every Settings state into `dir`, at the default window and at the narrowest
/// one, both long enough for the whole tab.
pub fn render_settings(dir: &Path, o: &Options) -> io::Result<Vec<PathBuf>> {
    fs::create_dir_all(dir)?;
    let mut files = Vec::new();
    for shot in crate::settings::fixture::SHOTS {
        if !wanted(o, &format!("settings-{}-", shot.name())) {
            continue;
        }
        let app = settings_app(shot, o);
        let (wide, narrow) = (default_client_px(o.scale), narrow_client_px(o.scale));
        let long = |width: u32, tall: f32| Size::new(width, (shot.tall() * tall * o.scale) as u32);
        for (width, size) in [("default", long(wide.width, 1.0)), ("narrow", long(narrow.width, 1.2))] {
            let img = draw_view(app.view(), app.palette(), app.is_dark(), size, o.scale, &[], None);
            let name = format!("settings-{}-{width}-{}-{}-{}.png", shot.name(), theme_name(o.theme), o.lang, o.scale);
            let path = dir.join(name);
            write_png(&path, &img)?;
            files.push(path);
        }
    }
    Ok(files)
}

/// Report a bug and What's new into `dir`, at the default window and the narrowest one.
pub fn render_notices(dir: &Path, o: &Options) -> io::Result<Vec<PathBuf>> {
    fs::create_dir_all(dir)?;
    let mut files = Vec::new();
    for shot in crate::notices_fixture::SHOTS {
        if !wanted(o, &format!("notice-{}-", shot.name())) {
            continue;
        }
        let app = notice_app(shot, o);
        for (width, size) in [("default", default_client_px(o.scale)), ("narrow", narrow_client_px(o.scale))] {
            let img = draw_view(app.view(), app.palette(), app.is_dark(), size, o.scale, &[], None);
            let name = format!("notice-{}-{width}-{}-{}-{}.png", shot.name(), theme_name(o.theme), o.lang, o.scale);
            let path = dir.join(name);
            write_png(&path, &img)?;
            files.push(path);
        }
    }
    Ok(files)
}

/// Every Duplicates state into `dir`, at the default window and the narrowest one.
pub fn render_duplicates(dir: &Path, o: &Options) -> io::Result<Vec<PathBuf>> {
    fs::create_dir_all(dir)?;
    let mut files = Vec::new();
    for shot in crate::duplicates::fixture::SHOTS {
        if !wanted(o, &format!("duplicates-{}-", shot.name())) {
            continue;
        }
        let app = duplicates_app(shot, o);
        for (width, size) in [("default", default_client_px(o.scale)), ("narrow", narrow_client_px(o.scale))] {
            let img = draw_view(app.view(), app.palette(), app.is_dark(), size, o.scale, &[], None);
            let name = format!("duplicates-{}-{width}-{}-{}-{}.png", shot.name(), theme_name(o.theme), o.lang, o.scale);
            let path = dir.join(name);
            write_png(&path, &img)?;
            files.push(path);
        }
    }
    Ok(files)
}

/// Every Dashboard state into `dir`, at the default window, at the narrowest one
/// and at one long enough for the whole page.
pub fn render_dashboard(dir: &Path, o: &Options) -> io::Result<Vec<PathBuf>> {
    fs::create_dir_all(dir)?;
    let mut files = Vec::new();
    for shot in crate::dashboard::fixture::SHOTS {
        if !wanted(o, &format!("dashboard-{}-", shot.name())) {
            continue;
        }
        let app = dashboard_app(shot, o);
        let long = |size: Size<u32>| Size::new(size.width, (2_000.0 * o.scale) as u32);
        for (width, size) in [
            ("default", default_client_px(o.scale)),
            ("narrow", long(narrow_client_px(o.scale))),
            ("long", long(default_client_px(o.scale))),
        ] {
            let img = draw_view(app.view(), app.palette(), app.is_dark(), size, o.scale, &[], None);
            let name = format!("dashboard-{}-{width}-{}-{}-{}.png", shot.name(), theme_name(o.theme), o.lang, o.scale);
            let path = dir.join(name);
            write_png(&path, &img)?;
            files.push(path);
        }
    }
    Ok(files)
}

/// Every Startup state into `dir`, at the default window and the narrowest one.
pub fn render_startup(dir: &Path, o: &Options) -> io::Result<Vec<PathBuf>> {
    fs::create_dir_all(dir)?;
    let mut files = Vec::new();
    for shot in crate::startup::fixture::SHOTS {
        if !wanted(o, &format!("startup-{}-", shot.name())) {
            continue;
        }
        let app = startup_app(shot, o);
        for (width, size) in [("default", default_client_px(o.scale)), ("narrow", narrow_client_px(o.scale))] {
            let img = draw_view(app.view(), app.palette(), app.is_dark(), size, o.scale, &[], None);
            let name = format!("startup-{}-{width}-{}-{}-{}.png", shot.name(), theme_name(o.theme), o.lang, o.scale);
            let path = dir.join(name);
            write_png(&path, &img)?;
            files.push(path);
        }
    }
    Ok(files)
}

/// Every Deep Clean state into `dir`, at the default window and at the
/// narrowest one.
pub fn render_deep_clean(dir: &Path, o: &Options) -> io::Result<Vec<PathBuf>> {
    fs::create_dir_all(dir)?;
    let mut files = Vec::new();
    for shot in crate::deep_clean::fixture::SHOTS {
        if !wanted(o, &format!("deep-clean-{}-", shot.name())) {
            continue;
        }
        let app = deep_clean_app(shot, o);
        for (width, size) in [("default", default_client_px(o.scale)), ("narrow", narrow_client_px(o.scale))] {
            let img = draw_view(app.view(), app.palette(), app.is_dark(), size, o.scale, &[], None);
            let name = format!("deep-clean-{}-{width}-{}-{}-{}.png", shot.name(), theme_name(o.theme), o.lang, o.scale);
            let path = dir.join(name);
            write_png(&path, &img)?;
            files.push(path);
        }
    }
    Ok(files)
}

/// The app as it stands, drawn into a pixel buffer with no window.
pub fn draw(app: &App, o: &Options) -> Image {
    draw_view(app.view(), app.palette(), app.is_dark(), default_client_px(o.scale), o.scale, &[], None)
}

/// Any view, `physical` px in size, on the page's colour, as it is after
/// `events` with the pointer at `pointer`.
pub fn draw_view<M>(
    mut element: Element<'_, M>,
    palette: &Palette,
    dark: bool,
    physical: Size<u32>,
    scale: f32,
    events: &[Event],
    pointer: Option<Point>,
) -> Image {
    register_fonts();
    let viewport = Viewport::with_physical_size(physical, scale);
    let logical = viewport.logical_size();

    let mut ui = iced_tiny_skia::Renderer::new(screen::geist(iced::font::Weight::Normal), Pixels(16.0));
    let mut tree = Tree::new(element.as_widget());
    let node = element.as_widget_mut().layout(&mut tree, &ui, &Limits::new(Size::ZERO, logical));
    let cursor = pointer.map_or(mouse::Cursor::Unavailable, mouse::Cursor::Available);
    let bounds = iced::Rectangle::with_size(logical);
    for event in events {
        let (mut said, layout) = (Vec::new(), Layout::new(&node));
        let mut shell = Shell::new(&mut said);
        let view = element.as_widget_mut();
        view.update(&mut tree, event, layout, cursor, &ui, &mut clipboard::Null, &mut shell, &bounds);
    }
    let style = renderer::Style { text_color: palette.text_primary };
    let iced_theme = if dark { iced::Theme::Dark } else { iced::Theme::Light };
    element.as_widget().draw(&tree, &mut ui, &iced_theme, &style, Layout::new(&node), cursor, &bounds);
    let rgba = screenshot(&mut ui, &viewport, palette.bg_base);
    Image { width: physical.width, height: physical.height, rgba }
}

pub fn write_png(path: &Path, img: &Image) -> io::Result<()> {
    let file = io::BufWriter::new(fs::File::create(path)?);
    let mut encoder = png::Encoder::new(file, img.width, img.height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().map_err(io::Error::other)?;
    writer.write_image_data(&img.rgba).map_err(io::Error::other)?;
    writer.finish().map_err(io::Error::other)
}

/// Whether `--only` asks for this picture; `name` may be the start of its name.
pub fn wanted(o: &Options, name: &str) -> bool {
    name.starts_with(&o.only) || o.only.starts_with(name)
}

/// All eight screens into `dir` (made if missing), in rail order; returns
/// the files written.
pub fn render_screens(dir: &Path, o: &Options) -> io::Result<Vec<PathBuf>> {
    fs::create_dir_all(dir)?;
    Screen::ORDER
        .iter()
        .filter(|&&s| wanted(o, &file_name(s, o)))
        .map(|&s| {
            let path = dir.join(file_name(s, o));
            write_png(&path, &render_screen(s, o))?;
            Ok(path)
        })
        .collect()
}

const USAGE: &str = "usage: Prune --render-screens <dir> [--theme dark|light] [--lang <code>] [--scale <f32>] [--rail expanded|collapsed] [--only <start of a file name>]";

/// `None` when the command line is not asking for a render; otherwise the
/// directory and options, or what is wrong with them.
pub fn parse_args(args: &[String]) -> Option<Result<(PathBuf, Options), String>> {
    let at = args.iter().position(|a| a == "--render-screens")?;
    Some(parse(&args[at + 1..]))
}

fn parse(rest: &[String]) -> Result<(PathBuf, Options), String> {
    let mut it = rest.iter();
    let dir = it.next().filter(|d| !d.starts_with("--")).ok_or(USAGE)?;
    let mut o = Options::default();
    while let Some(flag) = it.next() {
        let value = it.next().ok_or_else(|| format!("{flag} needs a value. {USAGE}"))?;
        match flag.as_str() {
            "--theme" => {
                o.theme = match value.as_str() {
                    "dark" => ThemeChoice::Dark,
                    "light" => ThemeChoice::Light,
                    v => return Err(format!("--theme is dark or light, not {v}")),
                }
            }
            "--lang" => {
                if !prune_core::settings::LANGUAGES.contains(&value.as_str()) {
                    return Err(format!("--lang {value} is not one of the app's languages"));
                }
                o.lang = value.clone();
            }
            "--scale" => {
                o.scale = value
                    .parse::<f32>()
                    .ok()
                    .filter(|s| s.is_finite() && (0.25..=4.0).contains(s))
                    .ok_or_else(|| format!("--scale is a number from 0.25 to 4, not {value}"))?;
            }
            "--only" => o.only.clone_from(value),
            "--rail" => {
                o.rail = match value.as_str() {
                    "expanded" => RailMode::Expanded,
                    "collapsed" => RailMode::Collapsed,
                    v => return Err(format!("--rail is expanded or collapsed, not {v}")),
                }
            }
            other => return Err(format!("unknown option {other}. {USAGE}")),
        }
    }
    Ok((PathBuf::from(dir), o))
}

/// The whole mode, for `main`: returns the process's exit code.
pub fn run(dir: &Path, o: &Options) -> i32 {
    match render_screens(dir, o).and_then(|mut files| {
        files.extend(crate::render_dialogs::render_dialogs(dir, o)?);
        files.extend(render_deep_clean(dir, o)?);
        files.extend(render_disk_map(dir, o)?);
        files.extend(render_duplicates(dir, o)?);
        files.extend(render_startup(dir, o)?);
        files.extend(render_quarantine(dir, o)?);
        files.extend(render_settings(dir, o)?);
        files.extend(render_dashboard(dir, o)?);
        files.extend(render_notices(dir, o)?);
        Ok(files)
    }) {
        Ok(files) => {
            for f in &files {
                println!("{}", f.display());
            }
            0
        }
        Err(e) => {
            eprintln!("render failed: {e}");
            1
        }
    }
}

/// A release build is a GUI program with no console, so `println!` goes
/// nowhere. Attach to the calling shell's console and, for each of stdout
/// and stderr that is not already redirected, point it there. Without a
/// parent console (double-click) this does nothing.
#[cfg(windows)]
pub fn attach_console() {
    use std::os::windows::io::AsRawHandle;
    use windows::Win32::Foundation::HANDLE;
    use windows::Win32::System::Console::{
        ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_ERROR_HANDLE, STD_OUTPUT_HANDLE, SetStdHandle,
    };
    // SAFETY: plain Win32 console calls; the handle is leaked on purpose so
    // it stays valid for the life of the process.
    unsafe {
        if AttachConsole(ATTACH_PARENT_PROCESS).is_err() {
            return;
        }
        let Ok(out) = fs::OpenOptions::new().write(true).open("CONOUT$") else { return };
        let raw = HANDLE(out.as_raw_handle());
        std::mem::forget(out);
        for which in [STD_OUTPUT_HANDLE, STD_ERROR_HANDLE] {
            let current = GetStdHandle(which).unwrap_or_default();
            if current.is_invalid() || current.0.is_null() {
                let _ = SetStdHandle(which, raw);
            }
        }
    }
}

#[cfg(not(windows))]
pub fn attach_console() {}
