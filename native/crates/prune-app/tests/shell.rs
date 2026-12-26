//! The window shell: navigation, 3.x's keyboard shortcuts, idle without a
//! subscription, and a second launch handing over to the first.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use prune_app::access::RESIDENT_SUBSCRIPTIONS as RESIDENT;
use prune_app::app::{App, Message, Startup, Wheel};
use prune_app::rail::Stop;
use prune_app::screen::Screen;
use prune_app::shortcut::{KeyPress, Shortcut, match_shortcut};
use prune_app::window_state;
use prune_app::zoom::ZoomAction;

fn app() -> App {
    App::new(Startup::default())
}

#[test]
fn navigate_sets_screen() {
    let mut app = app();
    assert_eq!(app.screen(), Screen::Dashboard);
    for screen in Screen::ORDER {
        let _ = app.update(Message::Navigate(screen));
        assert_eq!(app.screen(), screen);
    }
}

#[test]
fn screen_order_and_ids_match_3x() {
    // frontend/src/lib/screenOrder.js, with 4.0's modules before Settings.
    let ids: Vec<_> = Screen::ORDER.iter().map(Screen::key).collect();
    assert_eq!(
        ids,
        [
            "dashboard",
            "diskmap",
            "applications",
            "quarantine",
            "startup",
            "duplicates",
            "deepclean",
            "brokenshortcuts",
            "installer",
            "updates",
            "games",
            "restorepoints",
            "organizer",
            "scheduledClean",
            "storageWatch",
            "storageReport",
            "similarPhotos",
            "gameAnalyzer",
            "freshSetup",
            "features",
            "settings"
        ]
    );
    // NavRail.jsx's NAV_KEYS
    let keys: Vec<_> = Screen::ORDER.iter().map(Screen::nav_key).collect();
    assert_eq!(
        keys,
        [
            "nav.dashboard",
            "nav.diskMap",
            "nav.applications",
            "nav.quarantine",
            "nav.startup",
            "nav.duplicates",
            "nav.deepClean",
            "nav.brokenShortcuts",
            "nav.installer",
            "nav.updates",
            "nav.games",
            "nav.restorePoints",
            "nav.organizer",
            "nav.scheduledClean",
            "nav.storageWatch",
            "nav.storageReport",
            "nav.similarPhotos",
            "nav.gameAnalyzer",
            "nav.freshSetup",
            "nav.features",
            "nav.settings"
        ]
    );
}

/// 3.x's `press(key, over)`: no modifiers, focus on a plain element.
fn press(key: &str) -> KeyPress<'_> {
    KeyPress { key, code: "", ctrl: false, meta: false, shift: false, alt: false, typing: false }
}

fn ctrl(key: &str) -> KeyPress<'_> {
    KeyPress { ctrl: true, ..press(key) }
}

/// Every case in frontend/src/lib/shortcutMatch.test.js.
#[test]
fn shortcuts_match_3x() {
    // finds the search box on Ctrl+K and Ctrl+F
    assert_eq!(match_shortcut(&ctrl("k")), Some(Shortcut::Search));
    assert_eq!(match_shortcut(&ctrl("f")), Some(Shortcut::Search));
    // accepts Cmd as well as Ctrl
    assert_eq!(match_shortcut(&KeyPress { meta: true, ..press("k") }), Some(Shortcut::Search));
    // opens settings on Ctrl+comma
    assert_eq!(match_shortcut(&ctrl(",")), Some(Shortcut::Settings));
    // opens the shortcut list on Ctrl+slash
    assert_eq!(match_shortcut(&ctrl("/")), Some(Shortcut::Help));
    assert_eq!(match_shortcut(&KeyPress { shift: true, ..ctrl("?") }), Some(Shortcut::Help));
    // ignores the key on its own
    assert_eq!(match_shortcut(&press("k")), None);
    assert_eq!(match_shortcut(&press(",")), None);
    // is not case sensitive
    assert_eq!(match_shortcut(&ctrl("K")), Some(Shortcut::Search));
    // stays out of the way while typing in a field
    assert_eq!(match_shortcut(&KeyPress { typing: true, ..ctrl("f") }), None);
    assert_eq!(match_shortcut(&KeyPress { typing: true, ..ctrl("k") }), None);
    // still opens settings from inside a field
    assert_eq!(match_shortcut(&KeyPress { typing: true, ..ctrl(",") }), Some(Shortcut::Settings));
    // ignores a chord with Alt in it (Ctrl+Alt is AltGr)
    assert_eq!(match_shortcut(&KeyPress { alt: true, ..ctrl("k") }), None);
    assert_eq!(match_shortcut(&KeyPress { alt: true, ..ctrl(",") }), None);
    // jumps to the Nth screen on Ctrl+1 to Ctrl+8
    for n in 1..=8 {
        let key = n.to_string();
        assert_eq!(match_shortcut(&ctrl(&key)), Some(Shortcut::Screen(n)));
    }
    // claims neither Ctrl+9 nor Ctrl+0 nor a bare digit
    assert_eq!(match_shortcut(&ctrl("9")), None);
    assert_eq!(match_shortcut(&ctrl("0")), None);
    assert_eq!(match_shortcut(&press("3")), None);
    // does not jump screens while typing in a field, or on a chord with Alt
    assert_eq!(match_shortcut(&KeyPress { typing: true, ..ctrl("2") }), None);
    assert_eq!(match_shortcut(&KeyPress { alt: true, ..ctrl("2") }), None);
    // finds Ctrl+1 by its physical key on AZERTY
    assert_eq!(match_shortcut(&KeyPress { code: "Digit1", ..ctrl("&") }), Some(Shortcut::Screen(1)));
    assert_eq!(match_shortcut(&KeyPress { code: "Digit2", ..ctrl("é") }), Some(Shortcut::Screen(2)));
    assert_eq!(match_shortcut(&KeyPress { code: "Numpad4", ..ctrl("4") }), Some(Shortcut::Screen(4)));
    // does not take Ctrl+Shift+digit by position, nor Digit0 or Digit9
    assert_eq!(match_shortcut(&KeyPress { code: "Digit1", shift: true, ..ctrl("!") }), None);
    assert_eq!(match_shortcut(&KeyPress { code: "Digit0", ..ctrl("à") }), None);
    assert_eq!(match_shortcut(&KeyPress { code: "Digit9", ..ctrl("ç") }), None);
    // still defers a positional digit to a focused field
    assert_eq!(match_shortcut(&KeyPress { code: "Digit1", typing: true, ..ctrl("&") }), None);
    // has no opinion about anything else
    assert_eq!(match_shortcut(&ctrl("s")), None);
}

/// The app applies them: More features takes no number, so Ctrl+8 is still
/// Settings, Ctrl+2 Disk Map, and Ctrl+,
/// reaches Settings while a text field has focus when nothing else does.
#[test]
fn shortcuts_drive_the_app() {
    let mut app = app();
    let _ = app.update(Message::Key(prune_app::app::KeyInput::ctrl("8", "Digit8")));
    assert_eq!(app.screen(), Screen::Settings);
    let _ = app.update(Message::Key(prune_app::app::KeyInput::ctrl("2", "Digit2")));
    assert_eq!(app.screen(), Screen::DiskMap);

    app.set_typing(true);
    let _ = app.update(Message::Key(prune_app::app::KeyInput::ctrl("1", "Digit1")));
    assert_eq!(app.screen(), Screen::DiskMap, "Ctrl+1 defers to a focused field");
    let _ = app.update(Message::Key(prune_app::app::KeyInput::ctrl(",", "Comma")));
    assert_eq!(app.screen(), Screen::Settings, "Ctrl+, works from a field");
}

#[test]
fn zoom_keys_and_wheel_step_the_level() {
    let mut app = app();
    let _ = app.update(Message::Key(prune_app::app::KeyInput::ctrl("=", "Equal")));
    assert_eq!(app.zoom_level(), 0.5);
    let _ = app.update(Message::Zoom(ZoomAction::In));
    assert_eq!(app.zoom_level(), 1.0);
    let _ = app.update(Message::Key(prune_app::app::KeyInput::ctrl("-", "Minus")));
    assert_eq!(app.zoom_level(), 0.5);
    let _ = app.update(Message::Key(prune_app::app::KeyInput::ctrl("0", "Digit0")));
    assert_eq!(app.zoom_level(), 0.0);
    assert!((app.scale_factor() - 1.0).abs() < 1e-6);
    let _ = app.update(Message::Zoom(ZoomAction::In));
    let _ = app.update(Message::Zoom(ZoomAction::In));
    assert!((app.scale_factor() - 1.2).abs() < 1e-6, "level 1 is Chromium's 1.2x");
    // Ctrl+wheel up zooms in, down zooms out.
    let _ = app.update(Message::Modifiers(iced::keyboard::Modifiers::CTRL));
    let _ = app.update(Message::Wheel(Wheel::Lines(1.0)));
    assert_eq!(app.zoom_level(), 1.5);
    let _ = app.update(Message::Wheel(Wheel::Lines(-1.0)));
    assert_eq!(app.zoom_level(), 1.0);
    let _ = app.update(Message::Modifiers(iced::keyboard::Modifiers::empty()));
    let _ = app.update(Message::Wheel(Wheel::Lines(1.0)));
    assert_eq!(app.zoom_level(), 1.0, "a plain wheel is not zoom");
}

#[test]
fn ctrl_wheel_steps_once_per_notch_of_travel() {
    let mut app = app();
    let _ = app.update(Message::Modifiers(iced::keyboard::Modifiers::CTRL));
    // A touchpad swipe: many small pixel deltas, 120 px to a notch.
    for _ in 0..3 {
        let _ = app.update(Message::Wheel(Wheel::Pixels(40.0)));
    }
    assert_eq!(app.zoom_level(), 0.5, "3 x 40 px = 120 px is one step");
    for _ in 0..2 {
        let _ = app.update(Message::Wheel(Wheel::Pixels(40.0)));
    }
    assert_eq!(app.zoom_level(), 0.5, "80 px more is not yet a step");
    let ctrl_again = |app: &mut App| {
        let _ = app.update(Message::Modifiers(iced::keyboard::Modifiers::empty()));
        let _ = app.update(Message::Modifiers(iced::keyboard::Modifiers::CTRL));
    };
    ctrl_again(&mut app);
    // A free-spinning wheel reporting fractions of a line.
    for _ in 0..4 {
        let _ = app.update(Message::Wheel(Wheel::Lines(0.25)));
    }
    assert_eq!(app.zoom_level(), 1.0);
    // Turning back starts a fresh notch rather than cancelling travel.
    ctrl_again(&mut app);
    let _ = app.update(Message::Wheel(Wheel::Lines(0.5)));
    let _ = app.update(Message::Wheel(Wheel::Lines(-1.0)));
    assert_eq!(app.zoom_level(), 0.5);
    // A big flick moves one step per notch, not straight to the limit.
    let _ = app.update(Message::Wheel(Wheel::Pixels(240.0)));
    assert_eq!(app.zoom_level(), 1.5);
    // Letting go of Ctrl drops leftover travel.
    let _ = app.update(Message::Wheel(Wheel::Pixels(100.0)));
    let _ = app.update(Message::Modifiers(iced::keyboard::Modifiers::empty()));
    let _ = app.update(Message::Modifiers(iced::keyboard::Modifiers::CTRL));
    let _ = app.update(Message::Wheel(Wheel::Pixels(100.0)));
    assert_eq!(app.zoom_level(), 1.5);
}

#[test]
fn minimum_size_stays_900_by_560_at_any_zoom() {
    use window_state::{Rect, min_track_px};
    // The minimum is the outer window's, in the monitor's pixels; the zoom
    // is not an input at all, so no zoom level can move it.
    let big = Rect { x: 0.0, y: 0.0, width: 1920.0, height: 1040.0 };
    assert_eq!(min_track_px(&big, 96), (900, 560));
    assert_eq!(min_track_px(&big, 120), (1125, 700));
    assert_eq!(min_track_px(&big, 144), (1350, 840));
    // A work area smaller than 3.x's minimum caps it.
    let small = Rect { x: 0.0, y: 0.0, width: 800.0, height: 520.0 };
    assert_eq!(min_track_px(&small, 96), (800, 520));
    assert_eq!(min_track_px(&small, 192), (1600, 1040));
    // Zooming leaves the window alone.
    let mut app = app();
    let _ = app.update(Message::Zoom(ZoomAction::In));
    let _ = app.update(Message::Zoom(ZoomAction::In));
    assert_eq!(app.zoom_level(), 1.0);
}

#[test]
fn a_launch_before_the_window_shows_is_kept() {
    let mut app = app();
    let _ = app.update(Message::SecondInstance(vec!["Prune.exe".into()]));
    assert!(app.reveal_requested(), "remembered until the window is placed");
    let _ = app.update(Message::WindowPrepared(None, false));
    assert!(!app.reveal_requested(), "applied when shown");
    let mut quiet = App::new(Startup::default());
    let _ = quiet.update(Message::SecondInstance(vec!["Prune.exe".into(), "--start-minimized".into()]));
    assert!(!quiet.reveal_requested(), "a silent start never asks to come forward");
}

#[test]
fn saved_zoom_is_restored() {
    let app = App::new(Startup {
        window_state: Some(serde_json::json!({ "x": 0, "y": 0, "width": 1000, "height": 700, "zoomLevel": 1 })),
        ..Startup::default()
    });
    assert_eq!(app.zoom_level(), 1.0);
}

#[test]
fn tab_moves_keyboard_focus_through_the_rail() {
    let mut app = app();
    let tab = || Message::Key(prune_app::app::KeyInput::named("Tab"));
    let shift_tab = || Message::Key(prune_app::app::KeyInput { shift: true, ..prune_app::app::KeyInput::named("Tab") });
    assert_eq!(app.focused(), None);
    let _ = app.update(tab());
    assert_eq!(app.focused(), Some(Stop::Screen(Screen::Dashboard)));
    assert!(app.rail_open(), "keyboard focus opens the rail");
    let _ = app.update(tab());
    assert_eq!(app.focused(), Some(Stop::Screen(Screen::DiskMap)));
    let _ = app.update(shift_tab());
    let _ = app.update(shift_tab());
    assert_eq!(app.focused(), Some(Stop::Screen(Screen::Settings)), "wraps");
    let _ = app.update(Message::Key(prune_app::app::KeyInput::named("Enter")));
    assert_eq!(app.screen(), Screen::Settings);
    let _ = app.update(Message::PointerPressed);
    assert_eq!(app.focused(), None, "a click ends keyboard focus");
    assert!(!app.rail_open());
}

/// Settle every animation by ticking well past its end.
fn settle(app: &mut App) {
    let t0 = Instant::now();
    let _ = app.update(Message::Tick(t0));
    let _ = app.update(Message::Tick(t0 + Duration::from_secs(2)));
}

#[test]
fn idle_has_no_subscription() {
    let mut app = app();
    assert_eq!(app.subscription().units(), RESIDENT, "nothing runs at start");

    let _ = app.update(Message::RailHover(true));
    assert!(app.subscription().units() > RESIDENT, "the rail is animating");
    settle(&mut app);
    assert_eq!(app.subscription().units(), RESIDENT, "idle after the rail opens");

    let _ = app.update(Message::Navigate(Screen::Startup));
    assert!(app.subscription().units() > RESIDENT, "the mark is sliding");
    settle(&mut app);
    let _ = app.update(Message::RailHover(false));
    settle(&mut app);
    assert_eq!(app.subscription().units(), RESIDENT, "idle after everything settles");
}

#[test]
fn reduced_motion_jumps_to_the_end() {
    let mut app = App::new(Startup { reduced_motion: true, ..Startup::default() });
    let _ = app.update(Message::RailHover(true));
    assert_eq!(app.subscription().units(), RESIDENT);
    assert_eq!(app.rail_width(), 200.0);
    let _ = app.update(Message::Navigate(Screen::Settings));
    assert_eq!(app.subscription().units(), RESIDENT);
}

#[test]
fn rail_width_follows_3x_timing() {
    let mut app = app();
    assert_eq!(app.rail_width(), 72.0);
    let _ = app.update(Message::RailHover(true));
    let t0 = Instant::now();
    let _ = app.update(Message::Tick(t0));
    let _ = app.update(Message::Tick(t0 + Duration::from_millis(160)));
    let mid = app.rail_width();
    assert!(mid > 72.0 && mid < 200.0, "halfway through the 320 ms open: {mid}");
    let _ = app.update(Message::Tick(t0 + Duration::from_millis(320)));
    assert_eq!(app.rail_width(), 200.0);

    // Closing waits 100 ms before it starts.
    let _ = app.update(Message::RailHover(false));
    let t1 = t0 + Duration::from_millis(400);
    let _ = app.update(Message::Tick(t1));
    let _ = app.update(Message::Tick(t1 + Duration::from_millis(90)));
    assert_eq!(app.rail_width(), 200.0, "still inside the close delay");
    let _ = app.update(Message::Tick(t1 + Duration::from_millis(420)));
    assert_eq!(app.rail_width(), 72.0);
}

#[test]
fn view_builds_for_every_screen() {
    let mut app = app();
    for screen in Screen::ORDER {
        let _ = app.update(Message::Navigate(screen));
        let _element = app.view();
    }
}

// ---- The real binary --------------------------------------------------

struct Profile(PathBuf);

impl Profile {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("prune-shell-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Profile(dir)
    }
    fn settings(&self) -> PathBuf {
        self.0.join("settings.json")
    }
}

impl Drop for Profile {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn prune(profile: &Profile) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_Prune"));
    cmd.env("UNREVO_SETTINGS_PATH", profile.settings())
        .env("PRUNE_TRACE_STARTUP", "1")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    cmd
}

/// Spawns Prune and forwards each stderr line to the returned channel.
fn spawn_logged(profile: &Profile) -> (Child, mpsc::Receiver<String>) {
    let mut child = prune(profile).spawn().expect("spawn Prune");
    let stderr = child.stderr.take().unwrap();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            let _ = tx.send(line);
        }
    });
    (child, rx)
}

fn wait_for_line(rx: &mpsc::Receiver<String>, needle: &str, timeout: Duration) -> Option<String> {
    let deadline = Instant::now() + timeout;
    while let Some(left) = deadline.checked_duration_since(Instant::now()) {
        match rx.recv_timeout(left) {
            Ok(line) if line.contains(needle) => return Some(line),
            Ok(_) => continue,
            Err(_) => return None,
        }
    }
    None
}

fn wait_exit(child: &mut Child, timeout: Duration) -> Option<std::process::ExitStatus> {
    let deadline = Instant::now() + timeout;
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return Some(status);
        }
        if Instant::now() > deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Asks every top-level window of `pid` to close, as the caption's close
/// button does.
#[cfg(windows)]
fn close_windows_of(pid: u32) {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{EnumWindows, GetWindowThreadProcessId, PostMessageW, WM_CLOSE};
    use windows::core::BOOL;

    unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> BOOL {
        let mut owner = 0u32;
        // SAFETY: `owner` outlives the call.
        unsafe { GetWindowThreadProcessId(hwnd, Some(&mut owner)) };
        if owner == lparam.0 as u32 {
            // SAFETY: posting to a window handle EnumWindows just gave us.
            let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
        }
        true.into()
    }
    // SAFETY: the callback only reads its arguments.
    let _ = unsafe { EnumWindows(Some(each), LPARAM(pid as isize)) };
}

/// The default window size (DIP) on this machine's primary display: 3.x's
/// 1280x860 fitted to its work area, read the way the app reads it.
#[cfg(windows)]
fn default_size_here() -> (f64, f64) {
    use prune_app::window_state::win32;
    use windows::Win32::UI::HiDpi::{DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, SetThreadDpiAwarenessContext};
    // The app is per-monitor aware; a test thread is not, and would read a
    // scaled work area.
    // SAFETY: changes only this thread's DPI awareness.
    unsafe { SetThreadDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
    let displays = win32::displays();
    let primary = displays.iter().find(|d| d.primary).or(displays.first()).expect("a display");
    let r = window_state::centred_in(&primary.work_dip(), window_state::DEFAULT_WIDTH, window_state::DEFAULT_HEIGHT);
    (r.width, r.height)
}

/// The client size (physical pixels) and DPI of `pid`'s main window: its
/// visible top-level window that is not a tool window.
#[cfg(windows)]
fn main_window_client(pid: u32) -> Option<((u32, u32), u32)> {
    use windows::Win32::Foundation::{HWND, LPARAM, RECT};
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GWL_EXSTYLE, GetClientRect, GetWindowLongW, GetWindowThreadProcessId, IsWindowVisible,
        WS_EX_TOOLWINDOW,
    };
    use windows::core::BOOL;

    struct Probe {
        pid: u32,
        found: Option<((u32, u32), u32)>,
    }
    unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> BOOL {
        // SAFETY: `lparam` is the `&mut Probe` below, alive for the call.
        let probe = unsafe { &mut *(lparam.0 as *mut Probe) };
        let mut owner = 0u32;
        let mut r = RECT::default();
        // SAFETY: out-pointers to locals; `hwnd` comes from EnumWindows.
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut owner));
            let tool = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0;
            if owner == probe.pid && !tool && IsWindowVisible(hwnd).as_bool() && GetClientRect(hwnd, &mut r).is_ok() {
                probe.found = Some((((r.right - r.left) as u32, (r.bottom - r.top) as u32), GetDpiForWindow(hwnd)));
            }
        }
        true.into()
    }
    let mut probe = Probe { pid, found: None };
    // SAFETY: the callback only touches `probe`, which outlives the call.
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&raw mut probe as isize)) };
    probe.found
}

fn read_json(path: &Path) -> serde_json::Value {
    serde_json::from_slice(&std::fs::read(path).expect("window-state.json written")).expect("valid JSON")
}

#[cfg(windows)]
#[test]
fn second_instance_signals_first() {
    let profile = Profile::new("second");
    let (mut first, log) = spawn_logged(&profile);
    let frame = wait_for_line(&log, "first-frame-ms=", Duration::from_secs(30));
    assert!(frame.is_some(), "the first instance never drew a frame");

    let started = Instant::now();
    let mut second = prune(&profile).stderr(Stdio::null()).spawn().expect("spawn second");
    let status = wait_exit(&mut second, Duration::from_secs(2));
    let elapsed = started.elapsed();
    assert!(status.is_some_and(|s| s.success()), "second instance: {status:?} after {elapsed:?}");

    let focus = wait_for_line(&log, "focus-request", Duration::from_secs(2));

    close_windows_of(first.id());
    let closed = wait_exit(&mut first, Duration::from_secs(10));
    if closed.is_none() {
        let _ = first.kill();
    }
    assert!(focus.is_some(), "the first instance never logged focus-request");
    assert!(closed.is_some_and(|s| s.success()), "first instance on close: {closed:?}");
}

#[cfg(windows)]
#[test]
fn closing_saves_window_state_in_3x_shape() {
    let profile = Profile::new("close");
    let (mut child, log) = spawn_logged(&profile);
    let frame = wait_for_line(&log, "first-frame-ms=", Duration::from_secs(30));
    assert!(frame.is_some(), "never drew a frame");
    let ms: f64 = frame.unwrap().trim().trim_start_matches("first-frame-ms=").parse().expect("a number");
    assert!(ms > 0.0);
    // The headless render draws what this window's content really is.
    let (client, dpi) = main_window_client(child.id()).expect("the main window");
    if default_size_here() == (window_state::DEFAULT_WIDTH, window_state::DEFAULT_HEIGHT) {
        let want = prune_app::render::default_client_px(dpi as f32 / 96.0);
        assert_eq!(client, (want.width, want.height), "client area at {dpi} dpi");
    }

    close_windows_of(child.id());
    let status = wait_exit(&mut child, Duration::from_secs(10));
    if status.is_none() {
        let _ = child.kill();
    }
    assert!(status.is_some_and(|s| s.success()), "exit on close: {status:?}");

    let state = read_json(&profile.0.join("window-state.json"));
    let keys: Vec<_> = state.as_object().unwrap().keys().cloned().collect();
    assert_eq!(keys, ["x", "y", "width", "height", "isMaximized", "zoomLevel"]);
    // The 3.x default size, saved as DIP, fitted to the primary display's
    // work area (a 1024x768 CI runner has less room than 1280x860).
    let (w, h) = default_size_here();
    let near = |v: &serde_json::Value, want: f64| v.as_f64().is_some_and(|v| (v - want).abs() <= 1.0);
    assert!(near(&state["width"], w), "width {} for a default of {w}", state["width"]);
    assert!(near(&state["height"], h), "height {} for a default of {h}", state["height"]);
    assert_eq!(state["isMaximized"], false);
    assert_eq!(state["zoomLevel"], 0);
    assert!(!profile.settings().exists(), "opening and closing never writes settings.json");
}

/// `pid`'s main window: visible, top-level, not a tool window.
#[cfg(windows)]
fn main_window_of(pid: u32) -> Option<windows::Win32::Foundation::HWND> {
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GWL_EXSTYLE, GetWindowLongW, GetWindowThreadProcessId, IsWindowVisible, WS_EX_TOOLWINDOW,
    };
    use windows::core::BOOL;

    struct Probe {
        pid: u32,
        found: Option<HWND>,
    }
    unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> BOOL {
        // SAFETY: `lparam` is the `&mut Probe` below, alive for the call.
        let probe = unsafe { &mut *(lparam.0 as *mut Probe) };
        let mut owner = 0u32;
        // SAFETY: out-pointer to a local; `hwnd` comes from EnumWindows.
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut owner));
            let tool = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0;
            if owner == probe.pid && !tool && IsWindowVisible(hwnd).as_bool() {
                probe.found = Some(hwnd);
            }
        }
        true.into()
    }
    let mut probe = Probe { pid, found: None };
    // SAFETY: the callback only touches `probe`, which outlives the call.
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&raw mut probe as isize)) };
    probe.found
}

/// The real window has no system caption: its client area starts at the
/// window's top edge (the left, right and bottom borders stay), and
/// Windows' own WM_NCHITTEST answers with the title bar's regions,
/// HTMAXBUTTON included, which is what Snap Layouts keys on.
#[cfg(windows)]
#[test]
fn the_real_window_has_prunes_own_title_bar() {
    use prune_app::titlebar::{HTCAPTION, HTCLIENT, HTCLOSE, HTMAXBUTTON, HTMINBUTTON, HTTOP};
    use windows::Win32::Foundation::{LPARAM, POINT, RECT, WPARAM};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, GetWindowRect, SendMessageW, WM_NCHITTEST};

    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow};
    use windows::Win32::UI::WindowsAndMessaging::{SC_MAXIMIZE, SendMessageW as Send, WM_SYSCOMMAND};

    /// Window rect, client rect, client origin on screen, DPI, and the
    /// hit-test answers at the named client points (DIP from the client's
    /// top-left; negative x counts from the right edge).
    struct Look {
        outer: RECT,
        client: RECT,
        origin: POINT,
        dpi: u32,
        hits: Vec<(&'static str, u32)>,
    }
    fn look(hwnd: HWND, points: &[(&'static str, f32, f32)]) -> Look {
        let (mut outer, mut client, mut origin) = (RECT::default(), RECT::default(), POINT::default());
        // SAFETY: out-pointers to locals; reading another process's window.
        unsafe {
            let _ = GetWindowRect(hwnd, &mut outer);
            let _ = GetClientRect(hwnd, &mut client);
            let _ = ClientToScreen(hwnd, &mut origin);
            let dpi = GetDpiForWindow(hwnd);
            let s = dpi as f32 / 96.0;
            let hits = points
                .iter()
                .map(|&(name, x, y)| {
                    let px = if x < 0.0 { client.right + (x * s) as i32 } else { (x * s) as i32 };
                    let (sx, sy) = (origin.x + px, origin.y + (y * s) as i32);
                    let lparam = LPARAM(((sy as u16 as isize) << 16) | sx as u16 as isize);
                    (name, SendMessageW(hwnd, WM_NCHITTEST, Some(WPARAM(0)), Some(lparam)).0 as u32)
                })
                .collect();
            Look { outer, client, origin, dpi, hits }
        }
    }

    let profile = Profile::new("titlebar");
    let (mut child, log) = spawn_logged(&profile);
    let framed = wait_for_line(&log, "first-frame-ms=", Duration::from_secs(30)).is_some();
    let hwnd = main_window_of(child.id());
    let restored = hwnd.map(|h| {
        look(
            h,
            &[
                ("top edge", 400.0, 1.0),
                ("drag area", 400.0, 20.0),
                ("logo", 36.0, 20.0),
                ("minimize", -115.0, 20.0),
                ("maximize", -69.0, 20.0),
                ("close", -23.0, 20.0),
                ("page", 400.0, 60.0),
            ],
        )
    });
    // Maximized: no top band, the client area is the work area, and the
    // buttons reach the screen's top-right corner.
    let maximized = hwnd.map(|h| {
        // SAFETY: a system command to another process's window.
        unsafe { Send(h, WM_SYSCOMMAND, Some(WPARAM(SC_MAXIMIZE as usize)), None) };
        std::thread::sleep(Duration::from_millis(300));
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        // SAFETY: `info` is a local with its size set.
        let _ = unsafe { GetMonitorInfoW(MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST), &mut info) };
        let l = look(h, &[("top edge", 400.0, 0.0), ("corner", -1.0, 0.0), ("page", 400.0, 60.0)]);
        (l, info.rcWork)
    });
    close_windows_of(child.id());
    let status = wait_exit(&mut child, Duration::from_secs(10));
    if status.is_none() {
        let _ = child.kill();
    }

    assert!(framed, "never drew a frame");
    let r = restored.expect("the main window");
    assert_eq!(r.origin.y, r.outer.top, "the client area starts at the window's top: no caption strip");
    assert!(r.origin.x > r.outer.left, "the left resize border is kept");
    assert!(r.client.bottom < r.outer.bottom - r.outer.top, "the bottom resize border is kept");
    assert_eq!(
        r.hits.iter().map(|(_, h)| *h).collect::<Vec<_>>(),
        [HTTOP, HTCAPTION, HTCAPTION, HTMINBUTTON, HTMAXBUTTON, HTCLOSE, HTCLIENT],
        "{:?} at {} dpi",
        r.hits,
        r.dpi
    );
    let (m, work) = maximized.unwrap();
    let client_on_screen = (m.origin.x, m.origin.y, m.origin.x + m.client.right, m.origin.y + m.client.bottom);
    // An auto-hide taskbar leaves its edge 2 px short; allow that.
    let near = |a: i32, b: i32| (a - b).abs() <= 2;
    assert!(
        near(client_on_screen.0, work.left)
            && near(client_on_screen.1, work.top)
            && near(client_on_screen.2, work.right)
            && near(client_on_screen.3, work.bottom),
        "maximized client {client_on_screen:?} is not the work area {work:?}"
    );
    assert_eq!(m.hits.iter().map(|(_, h)| *h).collect::<Vec<_>>(), [HTCAPTION, HTCLOSE, HTCLIENT], "{:?}", m.hits);
    assert!(status.is_some_and(|s| s.success()), "exit on close: {status:?}");
}

#[cfg(windows)]
#[test]
fn saved_bounds_and_zoom_come_back() {
    let profile = Profile::new("restore");
    let path = profile.0.join("window-state.json");
    std::fs::write(&path, r#"{"x":120,"y":90,"width":1000,"height":700,"isMaximized":false,"zoomLevel":1}"#).unwrap();
    let (mut child, log) = spawn_logged(&profile);
    assert!(wait_for_line(&log, "first-frame-ms=", Duration::from_secs(30)).is_some());
    close_windows_of(child.id());
    let status = wait_exit(&mut child, Duration::from_secs(10));
    if status.is_none() {
        let _ = child.kill();
    }
    assert!(status.is_some_and(|s| s.success()));
    let state = read_json(&path);
    assert_eq!(
        (&state["x"], &state["y"], &state["width"], &state["height"], &state["zoomLevel"]),
        (
            &serde_json::json!(120),
            &serde_json::json!(90),
            &serde_json::json!(1000),
            &serde_json::json!(700),
            &serde_json::json!(1)
        )
    );
}

/// `(shown, maximized)` for each top-level window of `pid`. Shown is
/// visible and not cloaked; tool windows are left out (winit's message
/// window is a visible but transparent 16x16 tool window).
#[cfg(windows)]
fn window_states_of(pid: u32) -> Vec<(bool, bool)> {
    use windows::Win32::Foundation::{HWND, LPARAM};
    use windows::Win32::Graphics::Dwm::{DWMWA_CLOAKED, DwmGetWindowAttribute};
    use windows::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GWL_EXSTYLE, GetWindowLongW, GetWindowThreadProcessId, IsWindowVisible, IsZoomed, WS_EX_TOOLWINDOW,
    };
    use windows::core::BOOL;

    struct Probe {
        pid: u32,
        seen: Vec<(bool, bool)>,
    }
    unsafe extern "system" fn each(hwnd: HWND, lparam: LPARAM) -> BOOL {
        // SAFETY: `lparam` is the `&mut Probe` below, alive for the call.
        let probe = unsafe { &mut *(lparam.0 as *mut Probe) };
        let mut owner = 0u32;
        let mut cloaked = 0u32;
        // SAFETY: out-pointers to locals; `hwnd` comes from EnumWindows.
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut owner));
            let tool = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0;
            if owner == probe.pid && !tool {
                let _ = DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED, (&raw mut cloaked).cast(), 4);
                let shown = IsWindowVisible(hwnd).as_bool() && cloaked == 0;
                probe.seen.push((shown, IsZoomed(hwnd).as_bool()));
            }
        }
        true.into()
    }
    let mut probe = Probe { pid, seen: Vec::new() };
    // SAFETY: the callback only touches `probe`, which outlives the call.
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&raw mut probe as isize)) };
    probe.seen
}

#[cfg(windows)]
#[test]
fn a_maximized_window_is_never_seen_restored() {
    let profile = Profile::new("maximized");
    let path = profile.0.join("window-state.json");
    std::fs::write(&path, r#"{"x":100,"y":100,"width":1000,"height":700,"isMaximized":true,"zoomLevel":0}"#).unwrap();
    let (mut child, log) = spawn_logged(&profile);
    // Watch from launch until well after the first frame: every look at
    // the shown window must find it maximized.
    let (mut looks, mut restored) = (0, 0);
    let mut framed: Option<Instant> = None;
    let deadline = Instant::now() + Duration::from_secs(30);
    while Instant::now() < deadline && framed.is_none_or(|t| t.elapsed() < Duration::from_millis(500)) {
        for (shown, zoomed) in window_states_of(child.id()) {
            if shown {
                looks += 1;
                restored += usize::from(!zoomed);
            }
        }
        if framed.is_none() && log.try_iter().any(|l| l.contains("first-frame-ms=")) {
            framed = Some(Instant::now());
        }
    }
    close_windows_of(child.id());
    let status = wait_exit(&mut child, Duration::from_secs(10));
    if status.is_none() {
        let _ = child.kill();
    }
    assert!(framed.is_some(), "never drew a frame");
    assert!(looks > 0, "the window was never seen");
    assert_eq!(restored, 0, "seen restored {restored} times out of {looks}");
    assert!(status.is_some_and(|s| s.success()));
    let state = read_json(&path);
    assert_eq!(state["isMaximized"], true);
    assert_eq!(
        (&state["x"], &state["y"], &state["width"], &state["height"]),
        (&serde_json::json!(100), &serde_json::json!(100), &serde_json::json!(1000), &serde_json::json!(700)),
        "the restored bounds are kept"
    );
}

fn tray_app(minimize_to_tray: bool) -> App {
    let mut app = App::new(Startup::default());
    app.set_minimize_to_tray(minimize_to_tray);
    app.set_tray_present(true);
    let _ = app.update(Message::WindowPrepared(None, false));
    app
}

#[test]
fn closing_hides_to_the_tray_when_the_setting_is_on() {
    let mut app = tray_app(true);
    let _ = app.update(Message::CloseRequested);
    assert!(app.hidden_to_tray());
}

#[test]
fn closing_does_not_hide_when_the_setting_is_off_or_there_is_no_icon() {
    let mut off = tray_app(false);
    let _ = off.update(Message::CloseRequested);
    assert!(!off.hidden_to_tray());
    let mut no_icon = tray_app(true);
    no_icon.set_tray_present(false);
    let _ = no_icon.update(Message::CloseRequested);
    assert!(!no_icon.hidden_to_tray(), "no icon, so the window could not come back");
}

#[test]
fn a_hidden_window_comes_back_from_the_tray_and_from_a_second_launch() {
    use prune_app::tray::TrayCommand;
    let mut app = tray_app(true);
    let _ = app.update(Message::CloseRequested);
    let _ = app.update(Message::Tray(TrayCommand::Open));
    assert!(!app.hidden_to_tray(), "the tray's Open shows it");
    let _ = app.update(Message::CloseRequested);
    assert!(app.hidden_to_tray());
    let _ = app.update(Message::SecondInstance(vec!["Prune.exe".into()]));
    assert!(!app.hidden_to_tray(), "a second launch reveals it");
    let _ = app.update(Message::CloseRequested);
    let _ = app.update(Message::SecondInstance(vec!["Prune.exe".into(), "--start-minimized".into()]));
    assert!(app.hidden_to_tray(), "a silent launch leaves it in the tray");
}
