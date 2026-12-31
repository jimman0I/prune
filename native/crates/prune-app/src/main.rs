// A release build is a GUI program: no console window behind it.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Mutex;
use std::time::Instant;

use iced::{font, theme};
use prune_app::app::{App, Startup};
use prune_app::single_instance::{self, Claim};
use prune_app::{motion, screen, window_state};
use prune_core::{open_request, settings};

fn view(app: &App, _window: iced::window::Id) -> iced::Element<'_, prune_app::app::Message> {
    app.view()
}

/// `PRUNE_TRACE_STARTUP=1`: how long since the process started.
fn trace(started: Option<Instant>, phase: &str) {
    if let Some(start) = started {
        eprintln!("trace {phase}-ms={:.1}", start.elapsed().as_secs_f64() * 1000.0);
    }
}

fn main() -> iced::Result {
    let started = Instant::now();
    let traced = std::env::var_os("PRUNE_TRACE_STARTUP").is_some_and(|v| v == "1").then_some(started);
    // The system font scan (cosmic-text reading every installed font) is
    // the largest single cost before the first frame. Started here, on its
    // own thread, it runs while the window is made; whoever needs the font
    // system first waits for this one scan rather than starting its own.
    std::thread::spawn(move || {
        trace(traced, "font-scan-start");
        let _ = iced::advanced::graphics::text::font_system();
        trace(traced, "font-scan-done");
    });
    let args: Vec<String> = std::env::args().collect();
    // The elevated copy Prune starts for work that needs administrator
    // rights (prune_core::uninstall::elevate): one request, its answer, and
    // gone, before any window or the single-instance mutex.
    if args.get(1).map(String::as_str) == Some("--elevated") {
        let (Some(request), Some(response), Some(sha256)) = (args.get(2), args.get(3), args.get(4)) else {
            std::process::exit(2)
        };
        std::process::exit(prune_core::uninstall::elevate::serve_guarded(
            std::path::Path::new(request),
            std::path::Path::new(response),
            sha256,
            // Nothing this copy does as an administrator follows a folder link
            // that was made without those rights.
            || {
                prune_core::redirection_guard::enable();
            },
        ));
    }
    // Not in the elevated copy above: it writes nothing into a folder an
    // ordinary program could have arranged.
    prune_core::crash_log::install(prune_core::crash_log::path(), env!("CARGO_PKG_VERSION"));
    // A render needs no window and must not claim the single-instance
    // mutex, so it runs beside a Prune that is open.
    if let Some(parsed) = prune_app::render::parse_args(&args) {
        prune_app::render::attach_console();
        let code = match parsed {
            Ok((dir, options)) => prune_app::render::run(&dir, &options),
            Err(e) => {
                eprintln!("{e}");
                2
            }
        };
        std::process::exit(code);
    }
    // Started by "Restart as administrator": the old instance holds the
    // single-instance claim until it ends, so wait for it first.
    if let Some(pid) = prune_core::relaunch::parse_relaunch_arg(&args) {
        let _ = prune_core::relaunch::wait_for_parent(pid);
    }
    let later_launches = match single_instance::claim(&args) {
        Claim::First(rx) => rx,
        // The running Prune has been told; this launch is done.
        Claim::Second => return Ok(()),
    };

    prune_core::notify::name_process();
    let state_path = window_state::path();
    let settings_file = settings::settings_path();
    let mut saved = settings::load_or_begin(&settings_file);
    prune_core::installer_choices::apply(&settings_file, &mut saved);
    if prune_core::update_install::this_copy_is_installed() {
        std::thread::spawn(prune_core::update_install::tidy);
    }
    prune_app::density::follow(&saved);
    motion::set_low_power(prune_app::settings::state::is_true(&saved, "lowPowerMode"));
    let startup = Startup {
        start: open_request::start_mode(&args, saved.minimize_to_tray),
        request: open_request::parse(&args),
        settings: saved,
        window_state: window_state::load(&state_path),
        window_state_path: Some(state_path),
        os_light: prune_app::theme::os_prefers_light(),
        taskbar_light: prune_app::theme::taskbar_is_light(),
        shortcuts: prune_app::appicon::own_shortcuts(),
        elevated: prune_core::uninstall::elevate::is_elevated(),
        reduced_motion: motion::reduced_motion(),
        trace_startup: traced,
        settings_path: Some(settings_file.clone()),
        downloads: std::env::var("USERPROFILE").ok().map(|home| format!(r"{home}\Downloads")),
    };
    // iced asks for a boot function it may call more than once in
    // principle; it runs once, and takes the startup state when it does.
    let tray_commands = prune_app::tray::install_event_forwarding();
    if let Some(dir) = settings_file.parent() {
        prune_core::installer_quit::watch(dir.to_owned(), prune_app::tray::ask_to_make_way);
    }
    let once = Mutex::new(Some((startup, later_launches, tray_commands)));
    let boot = move || {
        let (startup, rx, tray_rx) = once.lock().ok().and_then(|mut g| g.take()).unwrap_or_else(|| {
            (
                Startup::default(),
                iced::futures::channel::mpsc::unbounded().1,
                iced::futures::channel::mpsc::unbounded().1,
            )
        });
        App::boot(startup, rx, tray_rx)
    };

    trace(traced, "daemon");
    let mut program = iced::daemon(boot, App::update, view)
        .title(|_: &App, _| String::from("Prune"))
        .subscription(App::subscription)
        .scale_factor(|app: &App, _| app.scale_factor())
        .theme(|app: &App, _| if app.is_dark() { iced::Theme::Dark } else { iced::Theme::Light })
        .style(|app: &App, _| theme::Style {
            background_color: app.palette().bg_base,
            text_color: app.palette().text_primary,
        })
        .default_font(screen::geist(font::Weight::Normal));
    for bytes in prune_app::theme::font_bytes() {
        program = program.font(bytes);
    }
    let ended = program.run();
    prune_app::update_button::closed();
    ended
}
