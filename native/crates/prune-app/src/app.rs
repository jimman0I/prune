//! The app: state, messages, update and view.
//!
//! Nothing here ticks while the window is still. Keyboard, wheel and window
//! events arrive through the root [`listener`] rather than a subscription,
//! later launches through a task started at boot, and the frame clock
//! (`window::frames`) is subscribed to only while a transition is moving.
//! At rest [`App::subscription`] is empty, which is what lets an idle
//! Prune sit at 0% CPU.

mod broken;
mod dashboard;
mod disk;
mod duplicates;
mod entry;
mod features;
mod games;
mod installer;
mod notices;
pub use notices::Notice;
mod analyzer;
mod fresh;
mod icon;
mod organizer;
mod preferences;
mod preselect;
mod quarantine;
mod report;
mod restore;
mod scheduled;
mod similar;
mod startup;
mod update;
mod watch;

use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::{Duration, Instant};

use iced::keyboard::{self, Key, Modifiers, key::Named};
use iced::widget::{column, container, operation, row, space, stack};
use iced::{Background, Element, Event, Length, Point, Size, Subscription, Task, mouse, window};
use serde_json::Value;

use prune_core::i18n::Catalog;
use prune_core::interface::{self, Mode, Modules};
use prune_core::open_request::{OpenRequest, StartMode};

use crate::toast::{NewToast, ToastAction, Toasts, Tone};
use prune_core::settings::{self, Settings, ThemeChoice};

use crate::applications::{self, Applications};
use crate::aurora;
use crate::bar::{self, Bar as SideBar};
use crate::listener::listener;
use crate::low_disk_watch::InFront;
use crate::motion::{STANDARD, Tween};
use crate::rail::{self, COLLAPSED_WIDTH, EXPANDED_WIDTH, Rail, Stop};
use crate::screen::Screen;
use crate::shortcut::{KeyPress, Shortcut, match_shortcut};
use crate::theme::{self, Palette};
use crate::titlebar::{self, Bar, Button, CaptionEvent};
use crate::tray::{self, CloseAction, Tray, TrayCommand};
use crate::window_state::{self, Rect, WindowState};
use crate::zoom::{self, ZoomAction};

/// 3.x's rail timing (NavRail.jsx): width 320 ms, closing after 100 ms;
/// labels fade over 200 ms, starting 100 ms into an open; the mark slides
/// over 300 ms. All on cubic-bezier(0.4, 0, 0.2, 1), which is also
/// Tailwind's default for the labels' `transition-opacity`.
const WIDTH_MS: u64 = 320;
const CLOSE_DELAY_MS: u64 = 100;
const LABEL_MS: u64 = 200;
const LABEL_DELAY_MS: u64 = 100;
const MARK_MS: u64 = 300;
/// The Deep Clean tree making room for the log (3.x's `transition-[width]
/// duration-500` and its easing).
const SPLIT: Duration = Duration::from_millis(500);
const COUNT_UP: Duration = Duration::from_millis(200);
const SPLIT_EASE: crate::motion::CubicBezier = crate::motion::CubicBezier(0.22, 1.0, 0.36, 1.0);

/// What the app starts from. `Default` is a fresh profile with no window
/// state, as the tests use.
#[derive(Debug, Clone, Default)]
pub struct Startup {
    pub settings: Settings,
    /// `window-state.json` as read, if it was.
    pub window_state: Option<Value>,
    /// Whether the taskbar is light.
    pub taskbar_light: bool,
    /// The shortcuts that take the chosen icon. None in tests and renders.
    pub shortcuts: Vec<PathBuf>,
    /// Where to save window state; `None` never writes.
    pub window_state_path: Option<PathBuf>,
    /// Windows' "apps use light theme", if readable.
    pub os_light: Option<bool>,
    /// Windows' "show animations" is off.
    pub reduced_motion: bool,
    /// Prune runs as administrator.
    pub elevated: bool,
    /// Asked to stay out of the way, or not.
    pub start: StartMode,
    /// What File Explorer started Prune for.
    pub request: Option<OpenRequest>,
    /// Set by `PRUNE_TRACE_STARTUP=1`: when the process started.
    pub trace_startup: Option<Instant>,
    /// Where a changed setting is saved; `None` never writes (the tests).
    pub settings_path: Option<PathBuf>,
    /// The person's Downloads folder: a copy there is the one to remove.
    pub downloads: Option<String>,
}

/// A key press, in the shape 3.x's shortcut code reads (`event.key`,
/// `event.code` and the modifier flags).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyInput {
    pub key: String,
    pub code: String,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub meta: bool,
}

impl KeyInput {
    /// Ctrl + `key` on the physical key `code` (for tests and docs).
    pub fn ctrl(key: &str, code: &str) -> Self {
        KeyInput { key: key.into(), code: code.into(), ctrl: true, alt: false, shift: false, meta: false }
    }

    /// A named key with no modifiers (`"Tab"`, `"Enter"`, `" "`).
    pub fn named(key: &str) -> Self {
        KeyInput { key: key.into(), code: String::new(), ctrl: false, alt: false, shift: false, meta: false }
    }

    /// A press as the app reads it; `None` for a key nothing here uses.
    pub fn from_event(event: &keyboard::Event) -> Option<Self> {
        let keyboard::Event::KeyPressed { modified_key, physical_key, modifiers, .. } = event else {
            return None;
        };
        let key = match modified_key {
            Key::Character(c) => c.to_string(),
            Key::Named(Named::Tab) => "Tab".into(),
            Key::Named(Named::Enter) => "Enter".into(),
            // Without this no dialog could be closed from the keyboard: the
            // handler tests for "Escape", and tests built that by hand.
            Key::Named(Named::Escape) => "Escape".into(),
            Key::Named(Named::Space) => " ".into(),
            Key::Named(Named::ArrowUp) => "ArrowUp".into(),
            Key::Named(Named::ArrowDown) => "ArrowDown".into(),
            Key::Named(Named::Home) => "Home".into(),
            Key::Named(Named::End) => "End".into(),
            Key::Named(Named::Backspace) => "Backspace".into(),
            Key::Named(Named::ContextMenu) => "ContextMenu".into(),
            Key::Named(Named::F10) => "F10".into(),
            _ => return None,
        };
        let code = match physical_key {
            keyboard::key::Physical::Code(code) => format!("{code:?}"),
            keyboard::key::Physical::Unidentified(_) => String::new(),
        };
        Some(KeyInput {
            key,
            code,
            ctrl: modifiers.control(),
            alt: modifiers.alt(),
            shift: modifiers.shift(),
            meta: modifiers.logo(),
        })
    }
}

/// One wheel event's vertical movement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Wheel {
    /// Notches (a mouse wheel: 1.0 per click).
    Lines(f32),
    /// Pixels (touchpads, free-spinning wheels).
    Pixels(f32),
}

/// Pixels that count as one wheel notch (Windows' WHEEL_DELTA).
pub const PIXELS_PER_NOTCH: f32 = 120.0;

#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Screen),
    /// The More features tab: add, remove or look at an optional screen.
    Features(crate::features::Msg),
    /// Pressed on a look at a feature: nothing happens.
    Inert,
    ReportBug,
    /// What's new, if it still has to come by itself.
    WhatsNewDue,
    ModeQuestionDue,
    /// The pointer entered (`true`) or left the rail.
    RailHover(bool),
    /// The pointer entered or left one row.
    ItemHover(Stop, bool),
    Zoom(ZoomAction),
    /// A frame, while something is moving.
    Tick(Instant),
    Key(KeyInput),
    Modifiers(Modifiers),
    /// A wheel turn; positive is away from the person. Zoom only with Ctrl.
    Wheel(Wheel),
    PointerPressed,
    /// The left button went down here (window coordinates).
    PressedAt(Point),
    /// A file is being dragged over the window / left it.
    DropHover(bool),
    /// A file was dropped on the window.
    FileDropped(PathBuf),
    /// The right button went down here (window coordinates).
    RightPressed(Point),
    /// Windows' Properties sheet was asked for: it opened, or why not.
    PropertiesDone(Result<(), String>),
    /// An install trace was deleted (or not): its id.
    TraceDeleted(String, bool),
    WindowOpened(window::Id),
    /// The window is placed and painted; carries its HWND and whether to
    /// show it maximized.
    WindowPrepared(Option<isize>, bool),
    WindowChanged,
    /// The window is this wide now.
    WindowResized(f32),
    WindowFocused,
    /// The window lost focus (another window, minimized, hidden).
    WindowUnfocused,
    CloseRequested,
    SaveTimer,
    FirstFrame,
    FirstFramePresented,
    IconReady(window::Icon),
    /// A later launch's command line.
    SecondInstance(Vec<String>),
    /// The help strip's.
    Guide(crate::guide::Msg),
    /// The update button's own messages.
    Update(crate::update_button::Msg),
    /// The tray icon's click or menu.
    Tray(TrayCommand),
    /// The title bar's buttons and the window's maximized state, from the
    /// window procedure.
    Caption(CaptionEvent),
    /// The Applications screen's own messages.
    Applications(applications::Msg),
    /// The Deep Clean screen's own messages.
    DeepClean(crate::deep_clean::Msg),
    /// The Disk Map's own messages.
    DiskMap(crate::disk_map::Msg),
    Duplicates(crate::duplicates::Msg),
    Startup(crate::startup::Msg),
    BrokenLinks(crate::broken_links::Msg),
    Installer(crate::installer::Msg),
    Updates(crate::installer::Msg),
    Games(crate::games::Msg),
    RestorePoints(crate::restore::Msg),
    Organizer(crate::organizer::Msg),
    ScheduledClean(crate::scheduled::Msg),
    StorageWatch(crate::watch::Msg),
    StorageReport(crate::report::Msg),
    SimilarPhotos(crate::similar::Msg),
    GameAnalyzer(crate::analyzer::Msg),
    FreshSetup(crate::fresh::Msg),
    Dashboard(crate::dashboard::Msg),
    Quarantine(crate::quarantine::Msg),
    Settings(crate::settings::Msg),
    /// Time to read what Deep Clean knows, for the Dashboard.
    ReadRules,
    /// Windows would not open a file's folder: why.
    RevealFailed(String),
    /// The schedule ran while Prune was open: what it saved about that.
    ScheduleRan(Value),
    /// Whether the search box has the keyboard, from the focus query run after a click.
    SearchFocus(bool),
    /// The toasts' own messages.
    Toast(crate::toast::Msg),
    /// Quarantine batches an Undo tried to bring back, and how it went.
    Undone(crate::uninstall::flow::Restored, usize),
    /// The open dialog's own messages.
    Modal(crate::modal::ModalMsg),
    /// A screen reader pressed something (see [`crate::access`]).
    Access(crate::access::Command),
}

/// What a dialog's update answered, before the app runs it.
enum Effects {
    Single(Vec<crate::uninstall::dialog::Effect>),
    Batch(Vec<crate::uninstall::batch::Effect>),
    Source(Vec<crate::uninstall::source::Effect>),
    Forced(Vec<crate::uninstall::forced::Effect>),
    Hunter(Vec<crate::uninstall::hunter::Effect>),
    Monitor(Vec<crate::uninstall::monitor::Effect>),
    Accounts(Vec<crate::uninstall::other_accounts::Effect>),
    Find(Vec<crate::uninstall::find::Effect>),
    Junk(Vec<crate::deep_clean::junk_dialog::Effect>),
    Shred(Vec<crate::deep_clean::shred_dialog::Effect>),
    Wipe(Vec<crate::deep_clean::wipe_dialog::Effect>),
    Disk(Vec<crate::disk_map::dialogs::Effect>),
    Duplicates(crate::duplicates::confirm::Msg),
    AddStartup(Option<crate::startup::add::Effect>),
    Tools(Option<crate::dashboard::tools::Effect>),
    BugReport(Vec<crate::bug_report::Effect>),
    WhatsNew(bool, crate::whats_new::Msg),
}

pub struct App {
    screen: Screen,
    catalog: Catalog,
    theme: ThemeChoice,
    dark: bool,
    reduced_motion: bool,
    rail_hover: bool,
    item_hover: Option<Stop>,
    focus: Option<Stop>,
    typing: bool,
    rail_width: Tween,
    taskbar_light: bool,
    shortcuts: Vec<PathBuf>,
    /// The icon last put on the window, the tray and the shortcuts.
    icon_out: Option<crate::appicon::Look>,
    /// The window's width, for whether there is room for the tab names.
    window_width: f32,
    label_opacity: Tween,
    mark_top: Tween,
    mark_share: Tween,
    zoom_level: f64,
    modifiers: Modifiers,
    window: Option<window::Id>,
    hwnd: Option<isize>,
    saved_window: Option<Value>,
    state_path: Option<PathBuf>,
    /// The last bounds read from the window, kept for a save when they
    /// cannot be read again.
    bounds: Option<Rect>,
    is_maximized: bool,
    save_pending: bool,
    last_change: Option<Instant>,
    trace_startup: Option<Instant>,
    /// The window has been placed and asked to show.
    shown: bool,
    /// A later launch asked to come forward before the window was shown
    /// (3.x's `revealRequested`).
    reveal_requested: bool,
    /// Hunter's crosshair, while one is open.
    hunt_widget: crate::hunter_widget::Handle,
    /// "Install with monitoring": one monitored install at a time.
    install_monitor: prune_core::monitor::session::Monitor,
    /// Ctrl+wheel travel not yet turned into a zoom step, in notches.
    wheel_travel: f32,
    first_frame_seen: bool,
    /// `minimizeToTray`: closing hides to the tray instead of quitting.
    minimize_to_tray: bool,
    /// The notification-area icon, once created (after the first frame).
    tray: Option<Tray>,
    /// Whether a tray icon exists; the tests set it without a real one.
    tray_present: bool,
    /// The window is hidden, waiting in the tray.
    hidden_to_tray: bool,
    /// A file is being dragged over the Applications screen.
    drop_hover: bool,
    /// When the window lost focus or was hidden, until it comes back
    /// (3.x `useReturnToWindow`'s `leftAt`): the first moment counts.
    away_since: Option<Instant>,
    /// The caption button under the pointer, and the one held down.
    caption_hover: Option<Button>,
    caption_pressed: Option<Button>,
    /// Maximized: the maximize button shows the restore glyph.
    maximized: bool,
    applications: Applications,
    deep_clean: crate::deep_clean::DeepClean,
    disk_map: crate::disk_map::DiskMap,
    disk_memory_asked: bool,
    duplicates: crate::duplicates::Duplicates,
    startup: crate::startup::Startup,
    /// A Dashboard button was pressed, and its screen is still being read.
    first_step: Option<crate::dashboard::state::Want>,
    broken: crate::broken_links::BrokenLinks,
    installer: crate::installer::Installer,
    updates: crate::installer::Installer,
    games: crate::games::Games,
    restore: crate::restore::Restore,
    organizer: crate::organizer::Organizer,
    scheduled: crate::scheduled::Scheduled,
    watch: crate::watch::Watch,
    report: crate::report::Sheet,
    similar: crate::similar::Similar,
    analyzer: crate::analyzer::Analyzer,
    fresh: crate::fresh::Fresh,
    /// The read the Games screen wants once the program list has arrived.
    games_waiting: Option<u64>,
    /// The feature being looked at on More features.
    preview: Option<crate::features::Preview>,
    dashboard: crate::dashboard::Dashboard,
    quarantine: crate::quarantine::Quarantine,
    settings_page: crate::settings::SettingsPage,
    /// Stops the running scan / clean.
    scan_stop: crate::deep_clean::Stopper,
    clean_stop: crate::deep_clean::Stopper,
    /// The junk scan or the shred of the open dialog.
    tool_stop: crate::deep_clean::Stopper,
    /// How far the tree has narrowed beside the log: 0 while choosing, 1 while a
    /// clean runs.
    clean_split: Tween,
    /// Deep Clean's freed figure counting up to its total.
    freed_count: Tween,
    elevated: bool,
    /// Runs the schedule while Prune is open.
    checker: crate::schedule::Checker,
    settings_saver: crate::deep_clean::Saver,
    memory_saver: crate::deep_clean::Saver,
    disk_saver: crate::deep_clean::Saver,
    toasts: Toasts,
    /// The toasts' clock: milliseconds are counted from here.
    epoch: Instant,
    /// The wake-up already scheduled for the toasts, in their milliseconds.
    toast_wake: Option<u64>,
    settings: Settings,
    settings_path: Option<PathBuf>,
    guide: crate::guide::Guide,
    downloads: String,
    /// The dialog over the page, if one is open.
    modal: Option<crate::modal::Modal>,
    /// What's new has been open since Prune started.
    whats_new_settled: bool,
    start: StartMode,
    /// What File Explorer asked for and could not be shown yet, oldest first.
    requests: VecDeque<OpenRequest>,
    /// A newer Prune, while the check is on.
    update_button: crate::update_button::UpdateButton,
    /// What a launch owes has been started.
    chores_done: bool,
    /// For the low-disk watcher, which is on a thread of its own.
    in_front: InFront,
    /// Numbers each dialog, so work answering a closed one is dropped.
    next_generation: u64,
}

impl App {
    pub fn new(startup: Startup) -> Self {
        let Startup {
            downloads,
            settings,
            window_state,
            taskbar_light,
            shortcuts,
            window_state_path,
            os_light,
            reduced_motion,
            elevated,
            start,
            request,
            trace_startup,
            settings_path,
        } = startup;
        let theme = settings::effective_theme(&settings);
        let minimize_to_tray = settings.minimize_to_tray;
        // One settings key and the date: nothing is read until the screen opens.
        let applications = Applications::new(&settings, settings::settings_path());
        let bar = SideBar::of(&settings);
        let screen = bar.first();
        let (top, share) = rail::mark_anchor(screen, bar);
        let mut app = App {
            screen,
            taskbar_light,
            shortcuts,
            icon_out: None,
            // Until the window says otherwise.
            window_width: window_state::DEFAULT_WIDTH as f32,
            catalog: Catalog::load(&settings.language),
            theme,
            dark: theme::is_dark(theme, os_light),
            reduced_motion,
            toasts: Toasts::with_reduced_motion(reduced_motion),
            epoch: Instant::now(),
            toast_wake: None,
            settings: settings.clone(),
            settings_path,
            guide: Default::default(),
            downloads: downloads.unwrap_or_default(),
            modal: None,
            whats_new_settled: false,
            start,
            requests: request.into_iter().collect(),
            chores_done: false,
            update_button: Default::default(),
            in_front: InFront::default(),
            next_generation: 0,
            rail_hover: false,
            item_hover: None,
            focus: None,
            typing: false,
            rail_width: Tween::at(COLLAPSED_WIDTH),
            label_opacity: Tween::at(0.0),
            mark_top: Tween::at(top),
            mark_share: Tween::at(share),
            zoom_level: zoom::resolve_saved_zoom(window_state.as_ref()),
            modifiers: Modifiers::empty(),
            window: None,
            hwnd: None,
            saved_window: window_state,
            state_path: window_state_path,
            bounds: None,
            is_maximized: false,
            save_pending: false,
            last_change: None,
            trace_startup,
            shown: false,
            reveal_requested: false,
            hunt_widget: crate::hunter_widget::Handle::new(),
            install_monitor: prune_core::monitor::session::Monitor::new(prune_core::monitor::session::Deps::system()),
            wheel_travel: 0.0,
            first_frame_seen: false,
            minimize_to_tray,
            tray: None,
            tray_present: false,
            hidden_to_tray: false,
            drop_hover: false,
            away_since: None,
            caption_hover: None,
            caption_pressed: None,
            maximized: false,
            applications,
            deep_clean: Default::default(),
            disk_map: Default::default(),
            disk_memory_asked: false,
            duplicates: Default::default(),
            startup: Default::default(),
            first_step: None,
            broken: Default::default(),
            installer: Default::default(),
            updates: crate::installer::Installer::updates(),
            games: Default::default(),
            restore: Default::default(),
            organizer: Default::default(),
            scheduled: Default::default(),
            watch: Default::default(),
            report: Default::default(),
            similar: Default::default(),
            analyzer: Default::default(),
            fresh: Default::default(),
            games_waiting: None,
            preview: None,
            dashboard: Default::default(),
            quarantine: Default::default(),
            settings_page: Default::default(),
            scan_stop: Default::default(),
            clean_stop: Default::default(),
            tool_stop: Default::default(),
            clean_split: Tween::at(0.0),
            freed_count: Tween::at(1.0),
            elevated,
            checker: Default::default(),
            settings_saver: Default::default(),
            memory_saver: Default::default(),
            disk_saver: Default::default(),
        };
        // The first screen is a visit like any other; a later save keeps it.
        app.guide.follow(app.screen, &app.settings);
        app
    }

    /// The app plus the task that opens its window and listens for later
    /// launches.
    pub fn boot(
        startup: Startup,
        later_launches: iced::futures::channel::mpsc::UnboundedReceiver<Vec<String>>,
        tray_commands: iced::futures::channel::mpsc::UnboundedReceiver<TrayCommand>,
    ) -> (Self, Task<Message>) {
        let mut app = App::new(startup);
        app.trace("boot");
        let open = app.open_window();
        let launches = Task::run(later_launches, Message::SecondInstance);
        let tray = Task::run(tray_commands, Message::Tray);
        let caption = Task::run(titlebar::events(), Message::Caption);
        (app, Task::batch([open, launches, tray, caption]))
    }

    /// Opens the main window hidden; it is shown once placed and given its
    /// own title bar (see `WindowPrepared`), so it never flashes at the
    /// wrong place or with the system's caption.
    fn open_window(&mut self) -> Task<Message> {
        let (id, open) = window::open(window::Settings {
            size: Size::new(window_state::DEFAULT_WIDTH as f32, window_state::DEFAULT_HEIGHT as f32),
            // None, ever: 3.x's minimum is the outer window, and the title
            // bar's window procedure enforces it as one (WM_GETMINMAXINFO).
            // winit would turn a client-area minimum into an outer one with
            // the standard caption's height added, and grow the window by
            // that much whenever the minimum was set.
            min_size: None,
            visible: false,
            exit_on_close_request: false,
            ..window::Settings::default()
        });
        self.window = Some(id);
        open.map(Message::WindowOpened)
    }

    /// For rendering and tests: the Applications screen filled with made-up data.
    pub fn load_applications_fixture(&mut self, f: applications::fixture::Fixture) {
        self.applications.load_fixture(f);
    }

    pub fn applications(&self) -> &Applications {
        &self.applications
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    pub fn screen(&self) -> Screen {
        self.screen
    }

    pub fn zoom_level(&self) -> f64 {
        self.zoom_level
    }

    /// The zoom as iced's scale factor; iced multiplies it with the
    /// display's own.
    pub fn scale_factor(&self) -> f32 {
        zoom::factor(self.zoom_level) as f32
    }

    /// Whether closing hides to the tray (the `minimizeToTray` setting).
    pub fn minimize_to_tray(&self) -> bool {
        self.minimize_to_tray
    }

    /// For the Settings screen when the setting changes.
    pub fn set_minimize_to_tray(&mut self, on: bool) {
        self.minimize_to_tray = on;
    }

    /// Whether the tray icon exists. Tests stand in for it with
    /// [`App::set_tray_present`].
    pub fn tray_present(&self) -> bool {
        self.tray_present
    }

    pub fn set_tray_present(&mut self, present: bool) {
        self.tray_present = present;
    }

    /// A file is being dragged over the Applications screen.
    pub fn drop_hover(&self) -> bool {
        self.drop_hover
    }

    /// The window is hidden, waiting in the tray.
    pub fn hidden_to_tray(&self) -> bool {
        self.hidden_to_tray
    }

    /// A later launch asked to come forward before the window was shown.
    pub fn reveal_requested(&self) -> bool {
        self.reveal_requested
    }

    /// Whether a text field has the keyboard.
    pub fn typing(&self) -> bool {
        self.typing
    }

    pub fn focused(&self) -> Option<Stop> {
        self.focus
    }

    /// Whether a text field has keyboard focus. Phase 1 has none; screens
    /// with fields set this as their fields gain and lose focus.
    pub fn set_typing(&mut self, typing: bool) {
        self.typing = typing;
    }

    /// Open on pointer hover or keyboard focus, as 3.x's `:hover` /
    /// `:has(:focus-visible)`.
    pub fn rail_open(&self) -> bool {
        self.rail_hover || self.focus.is_some()
    }

    pub fn rail_width(&self) -> f32 {
        self.rail_width.value()
    }

    pub fn palette(&self) -> &'static Palette {
        theme::tinted(self.dark, prune_core::accent::Accent::of(&self.settings))
    }

    pub fn is_dark(&self) -> bool {
        self.dark
    }

    /// The caption button under the pointer.
    pub fn caption_hover(&self) -> Option<Button> {
        self.caption_hover
    }

    /// Where the side bar's mark is, as [`rail::mark_anchor`] counts it.
    pub fn mark(&self) -> (f32, f32) {
        (self.mark_top.value(), self.mark_share.value())
    }

    fn is_animating(&self) -> bool {
        let moving = [
            &self.rail_width,
            &self.label_opacity,
            &self.mark_top,
            &self.mark_share,
            &self.clean_split,
            &self.freed_count,
        ];
        moving.iter().any(|t| t.is_moving())
    }

    /// The frame clock while something moves; nothing otherwise.
    pub fn subscription(&self) -> Subscription<Message> {
        let frames = if self.is_animating() { window::frames().map(Message::Tick) } else { Subscription::none() };
        Subscription::batch([frames, crate::access::commands().map(Message::Access)])
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        // What only moves or lights up something changes no word of the tree.
        let looks_only = matches!(
            message,
            Message::Tick(_)
                | Message::RailHover(_)
                | Message::ItemHover(..)
                | Message::Modifiers(_)
                | Message::Wheel(_)
                | Message::Caption(_)
                | Message::WindowChanged
                | Message::WindowResized(_)
                | Message::Quarantine(crate::quarantine::Msg::Scrolled(_))
                | Message::Applications(
                    applications::Msg::Hover(_)
                        | applications::Msg::Unhover(_)
                        | applications::Msg::FocusRow(_)
                        | applications::Msg::MoveRow(_)
                        | applications::Msg::Scrolled(..)
                )
                | Message::Modal(crate::modal::ModalMsg::Junk(crate::deep_clean::junk_dialog::Msg::Scrolled(_)))
        );
        let task = self.update_inner(message);
        let next = self.take_first_step();
        let task = Task::batch([task, next]);
        // Free up space opens on its short list, unless it is busy in the long one.
        let arriving = self.guide.arriving(self.screen, &self.settings);
        if arriving && !self.deep_clean.cleaning && !self.deep_clean.confirming {
            self.deep_clean.everything = false;
        }
        self.guide.follow(self.screen, &self.settings);
        // There the long list is what "More options" shows: one answer to both.
        if self.screen == Screen::DeepClean {
            self.guide.unfolded = self.deep_clean.everything;
        }
        self.preselect();
        // Simple's Dashboard counts the startup programs that can wait: read once.
        let simple = prune_core::interface::mode(&self.settings) == prune_core::interface::Mode::Simple;
        let wanted = simple && self.screen == Screen::Dashboard && !self.startup.asked();
        let task = if wanted { Task::batch([task, self.startup_opened()]) } else { task };
        let task = match self.next_request() {
            Some(open) => Task::batch([task, self.show_request(open)]),
            None => task,
        };
        self.in_front.store(self.is_in_front(), std::sync::atomic::Ordering::Relaxed);
        if !looks_only {
            self.publish_access();
        }
        task
    }

    /// What the window says to a screen reader, as plain words (see [`crate::access`]).
    pub fn access_snapshot(&self) -> crate::access::Snapshot {
        let t = |key: &str| self.catalog.t(key, &[]);
        let heading = match self.screen {
            Screen::Applications => "app.installedApplications",
            Screen::DeepClean => "deepClean.title",
            Screen::DiskMap => "diskMap.title",
            Screen::Duplicates => "duplicates.title",
            Screen::Startup => "startup.title",
            Screen::Quarantine => "quarantine.title",
            Screen::BrokenShortcuts => "nav.brokenShortcuts",
            Screen::Installer => "nav.installer",
            Screen::Updates => "nav.updates",
            Screen::Games => "nav.games",
            Screen::RestorePoints => "nav.restorePoints",
            Screen::Organizer => "nav.organizer",
            Screen::ScheduledClean => "nav.scheduledClean",
            Screen::StorageWatch => "nav.storageWatch",
            Screen::StorageReport => "nav.storageReport",
            Screen::SimilarPhotos => "nav.similarPhotos",
            Screen::GameAnalyzer => "nav.gameAnalyzer",
            Screen::FreshSetup => "nav.freshSetup",
            Screen::Features => "nav.features",
            Screen::Settings => "settings.title",
            Screen::Dashboard => self.screen.nav_key(),
        };
        let mut snap = crate::access::Snapshot { heading: t(heading), ..Default::default() };
        if self.update_is_open() {
            snap.heading = crate::update_page::title(&self.update_button);
            snap.summary = crate::update_page::summary(&self.catalog);
        } else if self.screen == Screen::DeepClean {
            let c = self.deep_clean_ctx();
            snap.heading = crate::deep_clean::simple::title(&c);
            snap.summary = if crate::deep_clean::simple::shows(&self.deep_clean, c.settings) {
                t("dashboardQolV3.clean.intro")
            } else {
                crate::deep_clean::page::subtitle(&c)
            };
        }
        snap.title = "Prune".into();
        let update = self.offered_update();
        let word = |s: &Stop| match update {
            Some(update) if *s == Stop::Update => update.said(&self.catalog),
            _ => t(s.key(self.mode())),
        };
        let here = if self.update_is_open() { Stop::Update } else { Stop::Screen(self.screen) };
        snap.nav = self.stops().iter().map(|s| (word(s), *s == here)).collect();
        let (dialog, page) = self.access_page();
        (snap.page, snap.page_top, snap.dialog) = (page.nodes, page.top, dialog);
        let notices = self.access_notices();
        (snap.notices, snap.notices_top) = (notices.nodes, notices.top);
        snap
    }

    /// What lies over the page or the dialog: the toasts.
    fn access_notices(&self) -> crate::access::Laid<Message> {
        let toasts = crate::toast::access(&self.toasts, &self.catalog.t("toastHost.dismiss", &[]));
        crate::access::lay(toasts.into_iter().map(|i| i.map(&Message::Toast)).collect(), "notices")
    }

    /// What a press on this means now. Asked again for each press, so a press
    /// means what it says on the screen now.
    fn pressed(&self, id: accesskit::NodeId) -> Option<Message> {
        let in_page = self.access_page().1.presses.remove(&id);
        in_page.or_else(|| self.access_notices().presses.remove(&id))
    }

    /// Simple: the advanced controls of the open screen are showing.
    pub fn unfolded(&self) -> bool {
        self.guide.unfolded
    }

    /// Whether this screen has controls that "More options" brings: Simple
    /// only, and only where pressing it would change something.
    fn folds(&self) -> bool {
        self.mode() == Mode::Simple
            && match self.screen {
                // Its filters are the folder and the search: nothing to fold.
                Screen::Settings | Screen::Features | Screen::Duplicates => false,
                Screen::Dashboard => self.dashboard.drive_open,
                _ => true,
            }
    }

    /// Whether the advanced controls of this screen are put away.
    pub(crate) fn folded(&self) -> bool {
        self.mode() == Mode::Simple && !self.guide.unfolded
    }

    /// What is on the page, or in the dialog over it (its title comes first), and
    /// what a press on each thing means.
    fn access_page(&self) -> (Option<String>, crate::access::Laid<Message>) {
        let (dialog, page) = self.access_screen();
        if dialog.is_some() || self.update_is_open() {
            return (dialog, page);
        }
        let (folds, groups) = (self.folds(), self.layout_groups());
        let items = crate::guide::access(&self.guide, self.screen, folds, &self.settings, &groups, &self.catalog);
        let mut strip = crate::access::lay(items.into_iter().map(|i| i.map(&Message::Guide)).collect(), "guide");
        strip.nodes.extend(page.nodes);
        strip.top.extend(page.top);
        strip.presses.extend(page.presses);
        (None, strip)
    }

    fn access_screen(&self) -> (Option<String>, crate::access::Laid<Message>) {
        use crate::access::{Item, lay};
        use crate::deep_clean::access;
        let page = |items: Vec<Item<crate::deep_clean::Msg>>| -> Vec<Item<Message>> {
            items.into_iter().map(|i| i.map(&Message::DeepClean)).collect()
        };
        if let Some(modal) = &self.modal {
            let items = modal.access(&self.dialog_ctx()).into_iter().map(|i| i.map(&Message::Modal)).collect();
            let title = modal.label(&self.catalog);
            let laid = lay(items, &title);
            return (Some(title), laid);
        }
        if self.update_is_open() {
            let items = crate::update_page::access(&self.update_button, &self.catalog);
            return (None, lay(items.into_iter().map(|i| i.map(&Message::Update)).collect(), "update"));
        }
        match self.screen {
            Screen::DiskMap => self.disk_map_access(),
            Screen::Duplicates => (None, self.duplicates_access()),
            Screen::Startup => self.startup_access(),
            Screen::Dashboard => (None, self.dashboard_access()),
            Screen::Quarantine => (None, self.quarantine_access()),
            Screen::BrokenShortcuts => (None, self.broken_access()),
            Screen::Installer => (None, self.installer_access()),
            Screen::Updates => (None, self.updates_access()),
            Screen::Games => (None, self.games_access()),
            Screen::RestorePoints => (None, self.restore_access()),
            Screen::Organizer => (None, self.organizer_access()),
            Screen::ScheduledClean => (None, self.scheduled_access()),
            Screen::StorageWatch => (None, self.watch_access()),
            Screen::StorageReport => (None, self.report_access()),
            Screen::SimilarPhotos => (None, self.similar_access()),
            Screen::GameAnalyzer => (None, self.analyzer_access()),
            Screen::FreshSetup => (None, self.fresh_access()),
            Screen::Features => (None, self.features_access()),
            Screen::Settings => (None, self.settings_access()),
            Screen::Applications => {
                let c = applications::view::Ctx {
                    catalog: &self.catalog,
                    palette: self.palette(),
                    handles: &self.applications.handles,
                    folded: self.folded(),
                    columns: self.application_columns(),
                };
                let items = applications::access::page(&self.applications, &c);
                let items = items.into_iter().map(|i| i.map(&Message::Applications)).collect();
                (None, lay(items, self.screen.key()))
            }
            Screen::DeepClean => {
                let c = self.deep_clean_ctx();
                if let Some((title, items)) = access::warning(&self.deep_clean, &c) {
                    let laid = lay(page(items), &title);
                    return (Some(title), laid);
                }
                (None, lay(page(access::page(&self.deep_clean, &c, unix_ms())), self.screen.key()))
            }
        }
    }

    fn deep_clean_ctx(&self) -> crate::deep_clean::tree::Ctx<'_> {
        crate::deep_clean::tree::Ctx {
            catalog: &self.catalog,
            palette: self.palette(),
            settings: &self.settings,
            units: self.applications.units,
            elevated: self.elevated,
            icons: &self.deep_clean.icons,
        }
    }

    fn dialog_ctx(&self) -> crate::uninstall::view::Ctx<'_> {
        crate::uninstall::view::Ctx {
            catalog: &self.catalog,
            palette: self.palette(),
            units: self.applications.units,
            // Ctrl+digit reaches eight of them.
            screens: Screen::numbered(self.bar()).len().min(8),
            glass: crate::rail::glass(self.palette(), self.dark),
        }
    }

    /// The question before a rule that loses something is over the page.
    fn warning_is_open(&self) -> bool {
        self.screen == Screen::DeepClean && self.modal.is_none() && self.deep_clean.warning().is_some()
    }

    /// Keeps the screen-reader tree in step with the state. Cheap when no
    /// screen reader is running: the tree is built and kept, and only sent on
    /// when one has asked for it.
    fn publish_access(&self) {
        #[cfg(windows)]
        crate::access::publish(crate::access::tree(&self.access_snapshot()));
    }

    fn update_inner(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Navigate(screen) => return self.go(screen),
            Message::Features(msg) => return self.features_update(msg),
            Message::Inert => {}
            Message::Guide(msg) => {
                self.guide.update(msg);
                if let Some(layout) = self.arranged(msg) {
                    self.settings.set_rest(crate::layout::KEY, layout);
                    return self.save_settings();
                }
                // Free up space: what it folds is the long list itself.
                if msg == crate::guide::Msg::More && self.screen == Screen::DeepClean {
                    self.deep_clean.everything = self.guide.unfolded;
                }
            }
            Message::ReportBug => return self.open_bug_report(),
            Message::WhatsNewDue => self.whats_new_comes(),
            Message::ModeQuestionDue => self.mode_question_comes(),
            Message::Access(command) => {
                use crate::access::Command;
                return match command {
                    // Not in the tree while a dialog is open, but a press can come late.
                    Command::Nav(_) if self.modal.is_some() || self.warning_is_open() => Task::none(),
                    Command::Press(id) => match self.pressed(id) {
                        // A field is written in, not pressed.
                        Some(message) if written(&message, "").is_none() => self.update_inner(message),
                        _ => Task::none(),
                    },
                    Command::Write(id, text) => match self.pressed(id).and_then(|field| written(&field, &text)) {
                        Some(message) => self.update_inner(message),
                        None => Task::none(),
                    },
                    Command::Nav(i) => match self.stops().get(i) {
                        Some(&stop) => self.press_stop(stop),
                        None => Task::none(),
                    },
                };
            }
            Message::RailHover(hover) => {
                self.rail_hover = hover;
                self.sync_rail();
            }
            Message::ItemHover(stop, true) => self.item_hover = Some(stop),
            Message::ItemHover(stop, false) => {
                if self.item_hover == Some(stop) {
                    self.item_hover = None;
                }
            }
            Message::Zoom(action) => return self.zoom(action),
            Message::Tick(now) => {
                let moving = [
                    &mut self.rail_width,
                    &mut self.label_opacity,
                    &mut self.mark_top,
                    &mut self.mark_share,
                    &mut self.clean_split,
                    &mut self.freed_count,
                ];
                for t in moving {
                    t.tick(now);
                }
                self.deep_clean.counted = self.freed_count.is_moving().then(|| self.freed_count.value());
            }
            Message::Key(key) => return self.key(&key),
            Message::Toast(msg) => return self.toast_msg(msg),
            Message::Undone(outcome, total) => return self.undone(&outcome, total),
            Message::Modifiers(m) => {
                if !m.control() {
                    self.wheel_travel = 0.0;
                }
                self.modifiers = m;
            }
            Message::Wheel(wheel) => return self.wheel(wheel),
            Message::RightPressed(at) => {
                if self.modal.is_none() && self.screen == Screen::Applications && !self.typing {
                    return self.applications_update(applications::Msg::OpenMenu(at));
                }
                if self.modal.is_none() && self.screen == Screen::DiskMap {
                    return self.disk_map_update(crate::disk_map::Msg::RightPressed(at));
                }
                if self.modal.is_none() && self.screen == Screen::Startup {
                    return self.startup_update(crate::startup::Msg::RightPressed(at));
                }
            }
            Message::PropertiesDone(Err(reason)) => {
                let words = self
                    .catalog
                    .t("propertiesV1.failed", &[("reason", prune_core::i18n::FluentValue::from(reason.as_str()))]);
                return self.toast(NewToast { tone: Tone::Danger, ..NewToast::new(words) });
            }
            Message::PropertiesDone(Ok(())) => {}
            Message::DropHover(on) => {
                if let Some(crate::modal::Modal::Shred(_)) = &self.modal {
                    return self.shred_update(crate::deep_clean::shred_dialog::Msg::Drag(on));
                }
                self.drop_hover = on && self.screen == Screen::Applications && self.modal.is_none();
            }
            Message::FileDropped(path) => return self.file_dropped(&path),
            Message::TraceDeleted(id, ok) => {
                let key =
                    if ok { "uninstallerV3.monitor.traceDeleted" } else { "uninstallerV3.monitor.traceDeleteFailed" };
                let words = self.catalog.t(key, &[]);
                let tone = if ok { Tone::Info } else { Tone::Danger };
                let _ = self.applications.update(applications::Msg::TraceDeleted(id, ok));
                return self.toast(NewToast { tone, ..NewToast::new(words) });
            }
            Message::PressedAt(at) => {
                self.disk_map.pointer = at;
                self.startup.pointer = at;
                return self.update_inner(Message::PointerPressed);
            }
            Message::RevealFailed(why) => {
                return self.toast(NewToast { tone: Tone::Warning, ..NewToast::new(why) });
            }
            Message::PointerPressed => {
                // A click is not keyboard focus (`:focus-visible`).
                if self.focus.take().is_some() {
                    self.sync_rail();
                }
                // A click moves focus off the row the arrow keys were on.
                self.applications.blur_row();
                // Whether the click landed in or out of the search box decides whether
                // letters are typing or shortcuts: ask the runtime once the click has been handled.
                if self.screen == Screen::Applications {
                    return iced::widget::operation::is_focused(applications::SEARCH_ID).map(Message::SearchFocus);
                }
                if self.screen == Screen::DeepClean {
                    use crate::deep_clean::tree::FILTER_ID;
                    return iced::widget::operation::is_focused(FILTER_ID).map(Message::SearchFocus);
                }
                if self.screen == Screen::DiskMap {
                    use crate::disk_map::page::SEARCH_ID;
                    return iced::widget::operation::is_focused(SEARCH_ID).map(Message::SearchFocus);
                }
                if self.screen == Screen::Duplicates {
                    use crate::duplicates::page::FOLDER_ID;
                    return iced::widget::operation::is_focused(FOLDER_ID).map(Message::SearchFocus);
                }
                if self.screen == Screen::Startup {
                    use crate::startup::page::SEARCH_ID;
                    return iced::widget::operation::is_focused(SEARCH_ID).map(Message::SearchFocus);
                }
            }
            Message::WindowOpened(id) => {
                self.trace("window-created");
                return self.prepare_window(id);
            }
            Message::WindowPrepared(hwnd, maximized) => {
                self.hwnd = hwnd;
                self.shown = true;
                self.maximized = maximized;
                self.trace("window-shown");
                let reveal = std::mem::take(&mut self.reveal_requested);
                let Some(id) = self.window else { return Task::none() };
                if self.start != StartMode::Normal && !reveal && self.requests.is_empty() {
                    return self.start_out_of_the_way(id);
                }
                let mut show = window::set_mode(id, window::Mode::Windowed);
                // `prepare` already maximized it while hidden, so it shows
                // maximized; this only keeps winit's own state in step.
                if maximized {
                    show = show.chain(window::maximize(id, true));
                }
                if reveal {
                    show = show.chain(window::gain_focus(id));
                }
                return show;
            }
            Message::WindowChanged => return self.window_changed(Instant::now()),
            Message::WindowResized(width) => {
                self.window_width = width;
                return self.window_changed(Instant::now());
            }
            Message::SaveTimer => return self.save_timer(Instant::now()),
            Message::Applications(applications::Msg::OpenQuarantine) => {
                return self.open_kept(crate::quarantine::Tab::Quarantine);
            }
            Message::Applications(applications::Msg::Uninstall(id) | applications::Msg::ForceRemove(id)) => {
                return self.open_uninstall(&id);
            }
            Message::Applications(applications::Msg::RemoveStore(id) | applications::Msg::RemoveSource(id)) => {
                return self.open_source(&id);
            }
            Message::Applications(applications::Msg::BatchUninstall) => return self.open_batch(),
            Message::Applications(applications::Msg::Properties(id)) => return self.show_properties(&id),
            Message::Applications(applications::Msg::CopyCommand(id)) => return self.copy_uninstall_command(&id),
            Message::Applications(applications::Msg::DeleteTrace(id)) => return self.delete_trace(&id),
            Message::Applications(applications::Msg::SetHidden(id, hide)) => return self.set_hidden(&id, hide),
            Message::Applications(applications::Msg::ManageExtension(id)) => return self.copy_extension_address(&id),
            Message::Applications(applications::Msg::RemoveLeftover(id)) => {
                let Some(program) = self.find_program(&id) else { return Task::none() };
                let folder = program.install_location.clone().unwrap_or_default();
                return self.open_forced(&program.name, &folder);
            }
            Message::Applications(applications::Msg::Inert(applications::Tool::Forced)) => {
                return self.open_forced("", "");
            }
            Message::Applications(applications::Msg::Inert(applications::Tool::Hunter)) => return self.open_hunter(),
            Message::Applications(applications::Msg::Inert(applications::Tool::Monitor)) => return self.open_monitor(),
            Message::Applications(applications::Msg::Inert(applications::Tool::OtherAccounts)) => {
                return self.open_accounts();
            }
            Message::Modal(msg) => return self.modal_update(msg),
            Message::Applications(m) => return self.applications_update(m),
            Message::DeepClean(m) => {
                if let crate::deep_clean::Msg::Filter(_) = &m {
                    self.typing = true;
                }
                return self.deep_clean_update(m);
            }
            Message::DiskMap(m) => return self.disk_map_update(m),
            Message::Duplicates(m) => return self.duplicates_update(m),
            Message::Startup(m) => return self.startup_update(m),
            Message::BrokenLinks(m) => return self.broken_update(m),
            Message::Installer(m) => return self.installer_update(crate::installer::Kind::Install, m),
            Message::Updates(m) => return self.installer_update(crate::installer::Kind::Update, m),
            Message::Games(m) => return self.games_update(m),
            Message::RestorePoints(m) => return self.restore_update(m),
            Message::Organizer(m) => return self.organizer_update(m),
            Message::ScheduledClean(m) => return self.scheduled_update(m),
            Message::StorageWatch(m) => return self.watch_update(m),
            Message::StorageReport(m) => return self.report_update(m),
            Message::SimilarPhotos(m) => return self.similar_update(m),
            Message::GameAnalyzer(m) => return self.analyzer_update(m),
            Message::FreshSetup(m) => return self.fresh_update(m),
            Message::Dashboard(m) => return self.dashboard_update(m),
            Message::Quarantine(m) => return self.quarantine_update(m),
            Message::Settings(m) => return self.settings_update(m),
            Message::ReadRules => return self.read_rules(),
            Message::ScheduleRan(result) => {
                // The runner wrote this to the file; the copy in memory follows.
                if let Some(at) = result["at"].as_i64() {
                    prune_core::clean::scheduler::set_last_run(&mut self.settings, at, &result);
                }
            }
            Message::SearchFocus(on) => self.typing = on,
            Message::WindowFocused => return self.window_back_at(Instant::now()),
            Message::WindowUnfocused => self.window_away_at(Instant::now()),
            Message::CloseRequested => {
                self.save_window_state();
                if tray::close_action(self.minimize_to_tray, self.tray_present) == CloseAction::HideToTray {
                    self.hidden_to_tray = true;
                    self.window_away_at(Instant::now());
                    return self.window.map_or_else(Task::none, |id| window::set_mode(id, window::Mode::Hidden));
                }
                return iced::exit();
            }
            Message::Tray(TrayCommand::Open) => return self.reveal(),
            Message::Tray(TrayCommand::Quit) => {
                self.save_window_state();
                return iced::exit();
            }
            Message::Tray(TrayCommand::Replaced) => {
                self.save_window_state();
                crate::update_button::install_on_quit(None);
                return iced::exit();
            }
            Message::Update(m) => return self.update_pressed(m),
            Message::Tray(TrayCommand::QuickClean) => return self.quick_clean(),
            Message::Tray(TrayCommand::Pointed) => {
                if let Some(tray) = &self.tray {
                    tray.say(&tray::tooltip_now(self.settings.size_units));
                }
            }
            Message::FirstFrame => {
                // A frame drawn while the window is still hidden is not one
                // anybody saw; the next one, after showing, is.
                if self.shown && !self.first_frame_seen {
                    self.first_frame_seen = true;
                    // The frame being drawn now is presented before the
                    // event loop next looks at the task queue.
                    let presented = Task::future(async {}).map(|()| Message::FirstFramePresented);
                    // A chosen icon is put on the window with the tray's.
                    let shipped = if self.icon_as_shipped() { load_icon() } else { Task::none() };
                    return Task::batch([presented, shipped]);
                }
            }
            Message::FirstFramePresented => {
                // Now, not at boot, so that it never delays the first frame.
                let chores = self.launch_chores();
                if let Some(start) = self.trace_startup {
                    eprintln!("tray-created={}", self.tray_present);
                    eprintln!("first-frame-ms={:.1}", start.elapsed().as_secs_f64() * 1000.0);
                }
                return Task::batch([chores, self.start_screen(), self.notices_soon()]);
            }
            Message::IconReady(icon) => {
                if let Some(id) = self.window {
                    return window::set_icon(id, icon);
                }
            }
            Message::Caption(CaptionEvent::Hover(b)) => self.caption_hover = b,
            Message::Caption(CaptionEvent::Pressed(b)) => self.caption_pressed = b,
            Message::Caption(CaptionEvent::Maximized(m)) => self.maximized = m,
            Message::SecondInstance(args) => {
                self.ask(prune_core::open_request::parse(&args));
                if crate::single_instance::should_reveal(&args) {
                    eprintln!("focus-request");
                    if !self.shown {
                        // Placing and showing it will bring it forward.
                        self.reveal_requested = true;
                    } else {
                        return self.reveal();
                    }
                }
            }
        }
        Task::none()
    }

    /// The window went away (lost focus, minimized, hidden to the tray) at
    /// `now`. Only the first moment counts until it comes back.
    pub fn window_away_at(&mut self, now: Instant) {
        self.away_since.get_or_insert(now);
    }

    /// The window has focus again at `now`.
    pub fn window_back_at(&mut self, now: Instant) -> Task<Message> {
        // Both are Windows settings the person may have just changed.
        self.recheck_os_theme();
        self.reduced_motion = crate::motion::reduced_motion();
        self.toasts.reduced = self.reduced_motion;
        let away = self.away_since.take().map_or(Duration::ZERO, |left| now.saturating_duration_since(left));
        // Who is running may have changed while the window was away, and
        // after a real absence what is installed may have too.
        let listed = self.applications.returned(away).map(Message::Applications);
        Task::batch([listed, self.check_for_update()])
    }

    /// 3.x's revealSteps: restore, show, focus. Also brings a window back
    /// from the tray.
    fn reveal(&mut self) -> Task<Message> {
        self.hidden_to_tray = false;
        let Some(id) = self.window.filter(|_| self.shown) else { return Task::none() };
        Task::batch([
            window::minimize(id, false),
            window::set_mode(id, window::Mode::Windowed),
            window::gain_focus(id),
            self.notices_soon(),
        ])
    }

    fn press_stop(&mut self, stop: Stop) -> Task<Message> {
        match stop {
            Stop::Screen(screen) => self.go(screen),
            Stop::Report => self.open_bug_report(),
            Stop::Update => self.update_pressed(crate::update_button::Msg::Show),
        }
    }

    /// Goes to a screen, and does what opening or leaving one does. The
    /// Applications screen reads nothing until it is first opened.
    /// Reads what `screen` shows, as it is entered.
    pub(super) fn opened(&mut self, screen: Screen) -> Task<Message> {
        match screen {
            Screen::Dashboard => self.dashboard_opened(),
            Screen::Applications => self.applications.opened().map(Message::Applications),
            Screen::DeepClean => {
                let effects = self.deep_clean.opened();
                Task::batch(effects.into_iter().map(|e| self.deep_clean_effect(e)).collect::<Vec<_>>())
            }
            Screen::DiskMap => self.disk_map_opened(),
            Screen::Duplicates => self.load_disk_memory(),
            Screen::Startup => self.startup_opened(),
            Screen::Quarantine => self.quarantine_opened(),
            Screen::BrokenShortcuts => self.broken_opened(),
            Screen::Installer => self.installer_opened(crate::installer::Kind::Install),
            Screen::Updates => self.installer_opened(crate::installer::Kind::Update),
            Screen::Games => self.games_opened(),
            Screen::RestorePoints => self.restore_opened(),
            Screen::Organizer => self.organizer_opened(),
            Screen::ScheduledClean => self.scheduled_opened(),
            Screen::StorageWatch => self.watch_opened(),
            Screen::StorageReport => self.report_opened(),
            Screen::SimilarPhotos => self.similar_opened(),
            Screen::GameAnalyzer => self.analyzer_opened(),
            Screen::FreshSetup => self.fresh_opened(),
            Screen::Features => Task::none(),
            Screen::Settings => self.settings_opened(),
        }
    }

    fn application_columns(&self) -> [Option<&'static str>; 7] {
        let mut shown =
            crate::layout::shown(&self.settings, Screen::Applications, crate::layout::Part::Columns).into_iter();
        std::array::from_fn(|_| shown.next())
    }

    pub(super) fn startup_columns(&self) -> crate::startup::page::Shown {
        let mut shown = crate::layout::shown(&self.settings, Screen::Startup, crate::layout::Part::Columns).into_iter();
        std::array::from_fn(|_| shown.next())
    }

    /// The groups of this screen's list, as Prune orders them.
    fn own_groups(&self) -> Vec<String> {
        match self.screen {
            Screen::DeepClean => self.deep_clean.groups.iter().flatten().map(|g| g.category.clone()).collect(),
            Screen::Startup => self.startup.groups().into_iter().map(|g| g.key).collect(),
            _ => Vec::new(),
        }
    }

    /// The Startup groups' keys where Edit layout has them.
    pub(super) fn startup_order(&self) -> Vec<String> {
        let own: Vec<String> = self.startup.groups().into_iter().map(|g| g.key).collect();
        let own: Vec<&str> = own.iter().map(String::as_str).collect();
        let order = crate::layout::group_order(&self.settings, Screen::Startup, &own);
        order.into_iter().map(str::to_owned).collect()
    }

    /// The groups Edit layout lists: the ones on this screen, in order.
    fn layout_groups(&self) -> Vec<(String, String)> {
        match self.screen {
            Screen::DeepClean => {
                let env = crate::deep_clean::Env { settings: &self.settings, catalog: self.catalog, now_ms: 0 };
                let name = |id: &str| crate::deep_clean::words::category_name(&self.catalog, id);
                let all = self.deep_clean.categories(&env);
                all.into_iter().map(|id| (id.to_owned(), name(id))).collect()
            }
            Screen::Startup => {
                let c = self.disk_map_ctx();
                let (groups, _) = crate::startup::page::shown_groups(&self.startup, &c, &self.startup_order());
                let name = |g: &_| crate::startup::page::group_label(g, &c);
                groups.into_iter().map(|g| (g.key.clone(), name(&g))).collect()
            }
            _ => Vec::new(),
        }
    }

    /// The saved layout after `msg`, where it changes it.
    fn arranged(&self, msg: crate::guide::Msg) -> Option<Value> {
        use crate::guide::Msg;
        use crate::layout;
        let (settings, screen) = (&self.settings, self.screen);
        Some(match msg {
            Msg::Shift(part, id, by) => layout::moved(settings, screen, part, id, by),
            Msg::Show(part, id) => layout::hiding(settings, screen, part, id),
            Msg::Half(id) => layout::halved(settings, screen, id),
            Msg::Size(id, size) => layout::sized(settings, screen, id, size),
            Msg::Reset => layout::reset(settings, screen),
            Msg::ShiftGroup(at, by) => {
                let visible = self.layout_groups();
                let visible: Vec<&str> = visible.iter().map(|(id, _)| id.as_str()).collect();
                let own = self.own_groups();
                let own: Vec<&str> = own.iter().map(String::as_str).collect();
                layout::moved_group(settings, screen, &own, &visible, visible.get(at)?, by)
            }
            Msg::Explain | Msg::More | Msg::Arrange => return None,
        })
    }

    fn go(&mut self, screen: Screen) -> Task<Message> {
        let was = self.screen;
        self.applications.menu = None;
        self.disk_map.menu = None;
        self.startup.menu = None;
        self.update_button.open = false;
        // Any press of the side bar puts a look at a feature away.
        self.preview = None;
        self.navigate(screen);
        // And, on Games, one game's page: the rail is a way back to the wall.
        if screen == Screen::Games {
            self.games.close();
        }
        if was == screen {
            return Task::none();
        }
        self.typing = false;
        if was == Screen::Applications {
            self.applications.left();
        }
        if was == Screen::Dashboard {
            self.dashboard.left();
        }
        if was == Screen::Quarantine {
            self.quarantine.left();
        }
        if was == Screen::Settings {
            self.settings_page.left();
        }
        if was == Screen::Installer {
            self.installer.left();
        }
        if was == Screen::Updates {
            self.updates.left();
        }
        let shown = self.rail_in_sight(screen);
        let opened = self.opened(screen);
        Task::batch([shown, opened])
    }

    /// What a launch owes the schedule, and the checker if a schedule is on. Not
    /// for a window that saves nothing (the renders, the tests).
    fn start_schedule(&mut self) -> Task<Message> {
        if self.settings_path.is_none() {
            return Task::none();
        }
        let automation = self.settings.rest.get("automation").cloned().unwrap_or(Value::Null);
        let checker = if crate::schedule::is_on(Some(&automation)) { self.checker.start() } else { Task::none() };
        Task::batch([crate::schedule::upkeep(automation, self.settings.language.clone()), checker])
    }

    /// For the Settings screen when the schedule changes: saved, followed by a
    /// Windows task that exists, and checked for while Prune is open.
    pub fn set_automation(&mut self, automation: Value) -> Task<Message> {
        self.settings.set_rest("automation", automation.clone());
        self.scheduled_follow();
        let saved = self.save_settings();
        let checker = if crate::schedule::is_on(Some(&automation)) {
            self.checker.start()
        } else {
            self.checker.stop();
            Task::none()
        };
        Task::batch([saved, crate::schedule::reconcile(automation), checker])
    }

    /// Whether the schedule is being checked for in this window.
    pub fn checks_schedule(&self) -> bool {
        self.checker.is_running()
    }

    fn applications_update(&mut self, m: applications::Msg) -> Task<Message> {
        if let applications::Msg::Query(_) = &m {
            self.typing = true;
        }
        let news = match &m {
            applications::Msg::Stage(_) => Some(false),
            applications::Msg::LoadDone(_) => Some(true),
            _ => None,
        };
        let task = self.applications.update(m).map(Message::Applications);
        if news.is_some()
            && let Some(crate::modal::Modal::Monitor(d)) = &mut self.modal
        {
            let programs: Vec<_> = self.applications.all_programs().cloned().collect();
            d.programs = crate::uninstall::monitor::Installed::of(&programs);
        }
        match news.filter(|_| self.screen == Screen::Games) {
            Some(finished) => Task::batch([task, self.games_programs_changed(finished)]),
            None => task,
        }
    }

    fn navigate(&mut self, screen: Screen) {
        if self.screen == screen {
            return;
        }
        self.screen = screen;
        self.anchor_mark();
    }

    /// How much of Prune is shown.
    pub fn mode(&self) -> Mode {
        interface::mode(&self.settings)
    }

    /// The screens a person has switched on.
    pub fn modules(&self) -> Modules {
        interface::modules(&self.settings)
    }

    /// The side bar as arranged.
    pub fn bar(&self) -> SideBar {
        SideBar::of(&self.settings)
    }

    /// The tabs' names stay up, where there is room for them and the page.
    fn names_up(&self) -> bool {
        self.bar().names && self.window_width >= bar::NAMES_FROM
    }

    /// The width the page keeps clear for the side bar.
    pub fn rail_room(&self) -> f32 {
        if self.names_up() { EXPANDED_WIDTH } else { COLLAPSED_WIDTH }
    }

    /// Lists a module's screen in the side bar, from the screen's own preview.
    fn switch_module_on(&mut self, key: &str) -> Task<Message> {
        self.settings.set_rest(key, serde_json::Value::Bool(true));
        self.anchor_mark();
        self.save_settings()
    }

    /// A crowded side bar scrolls to `screen`'s row. Where the rows cannot be
    /// too many, nothing is asked for.
    fn rail_in_sight(&self, screen: Screen) -> Task<Message> {
        let share = rail::list_share(screen, self.bar());
        match share.filter(|_| rail::may_crowd(self.stops().len())) {
            Some(y) => operation::snap_to(rail::LIST_ID, operation::RelativeOffset { x: None, y: Some(y) }),
            None => Task::none(),
        }
    }

    /// Moves the side bar's mark to the open screen's row, where it has one.
    fn anchor_mark(&mut self) {
        if !Screen::listed(self.bar()).contains(&self.screen) {
            return;
        }
        let (top, share) = rail::mark_anchor(self.screen, self.bar());
        let d = Duration::from_millis(MARK_MS);
        self.mark_top.set(top, d, Duration::ZERO, STANDARD, self.reduced_motion);
        self.mark_share.set(share, d, Duration::ZERO, STANDARD, self.reduced_motion);
    }

    /// Retargets the rail's width and labels after hover or focus changed.
    fn sync_rail(&mut self) {
        let rm = self.reduced_motion;
        let ms = Duration::from_millis;
        if self.rail_open() {
            self.rail_width.set(EXPANDED_WIDTH, ms(WIDTH_MS), Duration::ZERO, STANDARD, rm);
            self.label_opacity.set(1.0, ms(LABEL_MS), ms(LABEL_DELAY_MS), STANDARD, rm);
        } else {
            self.rail_width.set(COLLAPSED_WIDTH, ms(WIDTH_MS), ms(CLOSE_DELAY_MS), STANDARD, rm);
            self.label_opacity.set(0.0, ms(LABEL_MS), Duration::ZERO, STANDARD, rm);
        }
    }

    fn zoom(&mut self, action: ZoomAction) -> Task<Message> {
        let level = zoom::apply_zoom_action(self.zoom_level, Some(action));
        if level == self.zoom_level {
            return Task::none();
        }
        // The same window is fewer points wide the further it is zoomed.
        self.window_width *= (zoom::factor(self.zoom_level) / zoom::factor(level)) as f32;
        self.zoom_level = level;
        // The bar's height and buttons follow the zoom, so hit-testing does.
        titlebar::set_zoom_level(level);
        // 3.x saves the level with the bounds, debounced like a resize.
        // The minimum is the outer window's, so the zoom leaves it alone.
        self.window_changed(Instant::now())
    }

    /// Electron's `zoom-changed`: Ctrl+wheel with nothing else held, one
    /// step per notch. Movement is added up so a touchpad swipe or a
    /// free-spinning wheel steps once per notch's worth, not once per event.
    fn wheel(&mut self, wheel: Wheel) -> Task<Message> {
        let m = self.modifiers;
        if !m.control() || m.alt() || m.logo() {
            self.wheel_travel = 0.0;
            return Task::none();
        }
        let notches = match wheel {
            Wheel::Lines(y) => y,
            Wheel::Pixels(y) => y / PIXELS_PER_NOTCH,
        };
        if notches == 0.0 {
            return Task::none();
        }
        if self.wheel_travel != 0.0 && notches.signum() != self.wheel_travel.signum() {
            // Turning back starts a fresh notch.
            self.wheel_travel = 0.0;
        }
        self.wheel_travel += notches;
        let mut tasks = Vec::new();
        while self.wheel_travel.abs() >= 1.0 - 1e-4 {
            let action = if self.wheel_travel > 0.0 { ZoomAction::In } else { ZoomAction::Out };
            self.wheel_travel -= self.wheel_travel.signum();
            if self.wheel_travel.abs() < 1e-4 {
                self.wheel_travel = 0.0;
            }
            tasks.push(self.zoom(action));
        }
        Task::batch(tasks)
    }

    /// `PRUNE_TRACE_STARTUP=1`: how long since the process started.
    fn trace(&self, phase: &str) {
        if let Some(start) = self.trace_startup {
            eprintln!("trace {phase}-ms={:.1}", start.elapsed().as_secs_f64() * 1000.0);
        }
    }

    fn key(&mut self, k: &KeyInput) -> Task<Message> {
        // Zoom first: 3.x's shell takes these before the page sees them,
        // text field or not.
        if let Some(action) = zoom::zoom_action_for_input(&k.key, k.ctrl, k.alt, k.meta) {
            return self.zoom(action);
        }
        // An open dialog has the keyboard: Escape closes it unless it is
        // busy, and nothing reaches the page behind it.
        if let Some(modal) = &self.modal {
            if k.key == "Escape" && !modal.busy() {
                let close = modal.close_msg();
                return self.modal_update(close);
            }
            return Task::none();
        }
        if self.warning_is_open() {
            return match k.key.as_str() {
                "Escape" => self.deep_clean_update(crate::deep_clean::Msg::WarningNo),
                _ => Task::none(),
            };
        }
        // The update screen lies over the screen it was opened from, which
        // hears nothing. Enter presses its main button.
        if self.update_is_open() {
            return self.update_key(k);
        }
        // An open row menu has the keyboard: Escape and Tab close it, the
        // arrows and Home/End move, Enter chooses.
        if self.screen == Screen::Applications && self.applications.menu.is_some() {
            let msg = match k.key.as_str() {
                "Escape" | "Tab" => Some(applications::Msg::CloseMenu),
                "ArrowUp" => Some(applications::Msg::MenuKey(applications::RowMove::Up)),
                "ArrowDown" => Some(applications::Msg::MenuKey(applications::RowMove::Down)),
                "Home" => Some(applications::Msg::MenuKey(applications::RowMove::Home)),
                "End" => Some(applications::Msg::MenuKey(applications::RowMove::End)),
                "Enter" => Some(applications::Msg::MenuEnter),
                _ => None,
            };
            if let Some(msg) = msg {
                return self.applications_update(msg);
            }
        }
        if self.screen == Screen::DiskMap
            && let Some(done) = self.disk_map_key(k)
        {
            return done;
        }
        if self.screen == Screen::Startup
            && let Some(done) = self.startup_key(k)
        {
            return done;
        }
        if k.key == "Escape" && self.typing {
            use crate::deep_clean::{Msg, tree::FILTER_ID};
            // The field has let go of the keyboard. In Deep Clean the first
            // Escape clears the filter and stays in it.
            if self.screen == Screen::DeepClean && !self.deep_clean.query.is_empty() {
                let cleared = self.deep_clean_update(Msg::Filter(String::new()));
                return Task::batch([cleared, iced::widget::operation::focus(FILTER_ID)]);
            }
            self.typing = false;
            return Task::none();
        }
        let press = KeyPress {
            key: &k.key,
            code: &k.code,
            ctrl: k.ctrl,
            meta: k.meta,
            shift: k.shift,
            alt: k.alt,
            typing: self.typing,
        };
        match match_shortcut(&press) {
            // The shortcut belongs to the app, the box to one screen (3.x's
            // `data-app-search`): elsewhere it does nothing.
            Some(Shortcut::Search) if self.screen == Screen::Applications => {
                self.typing = true;
                self.applications.blur_row();
                iced::widget::operation::focus(applications::SEARCH_ID)
            }
            Some(Shortcut::Search) if self.screen == Screen::DiskMap => {
                self.typing = true;
                iced::widget::operation::focus(crate::disk_map::page::SEARCH_ID)
            }
            Some(Shortcut::Search) if self.screen == Screen::Duplicates => {
                self.typing = true;
                iced::widget::operation::focus(crate::duplicates::page::FOLDER_ID)
            }
            Some(Shortcut::Search) if self.screen == Screen::Startup => {
                self.typing = true;
                iced::widget::operation::focus(crate::startup::page::SEARCH_ID)
            }
            Some(Shortcut::Search) => Task::none(),
            None if self.screen == Screen::Applications
                && !self.typing
                && !(k.ctrl || k.alt || k.meta)
                && matches!(k.key.as_str(), "ArrowUp" | "ArrowDown" | "Home" | "End") =>
            {
                self.row_key(&k.key)
            }
            _ => self.shell_key(k),
        }
    }

    /// The keys that work whatever the page shows: the side bar, the shortcuts
    /// to its screens, and help.
    pub(super) fn shell_key(&mut self, k: &KeyInput) -> Task<Message> {
        let press = KeyPress {
            key: &k.key,
            code: &k.code,
            ctrl: k.ctrl,
            meta: k.meta,
            shift: k.shift,
            alt: k.alt,
            typing: self.typing,
        };
        match match_shortcut(&press) {
            Some(Shortcut::Settings) => self.go(Screen::Settings),
            Some(Shortcut::Screen(n)) => match Screen::numbered(self.bar()).get(n - 1) {
                Some(screen) => self.go(*screen),
                None => Task::none(),
            },
            Some(Shortcut::Help) => {
                self.modal = Some(crate::modal::Modal::Shortcuts);
                Task::none()
            }
            Some(Shortcut::Search) => Task::none(),
            None if !(k.ctrl || k.alt || k.meta) => self.focus_key(k),
            None => Task::none(),
        }
    }

    /// Arrow keys, Home and End move between rows only while no text field has
    /// the keyboard (3.x: only while the row itself has focus).
    fn row_key(&mut self, key: &str) -> Task<Message> {
        let to = match key {
            "ArrowUp" => applications::RowMove::Up,
            "ArrowDown" => applications::RowMove::Down,
            "Home" => applications::RowMove::Home,
            "End" => applications::RowMove::End,
            _ => return Task::none(),
        };
        self.applications.update(applications::Msg::MoveRow(to)).map(Message::Applications)
    }

    /// The open dialog, if any.
    pub fn modal(&self) -> Option<&crate::modal::Modal> {
        self.modal.as_ref()
    }

    /// Shows a prepared dialog (the renders and tests).
    pub fn show_modal(&mut self, modal: crate::modal::Modal) {
        self.modal = Some(modal);
    }

    pub fn catalog(&self) -> &Catalog {
        &self.catalog
    }

    /// The Undo toast at a fixed time, so a render is the same every run.
    pub fn show_undo_toast_for_render(&mut self, program_name: &str, batch: PathBuf) {
        let _ = self.offer_undo(program_name, batch);
    }

    fn uninstall_options(&self) -> prune_core::uninstall::options::UninstallOptions {
        prune_core::uninstall::options::from_settings(&self.settings)
    }

    fn generation(&mut self) -> u64 {
        self.next_generation += 1;
        self.next_generation
    }

    /// The program with this id: among the rows showing, else on any of the
    /// lists whatever filter or search is on (a program found by a dropped
    /// file may be filtered out of view).
    fn find_program(&self, id: &str) -> Option<prune_core::programs::model::Program> {
        // What is on screen first (browser extensions live only there), then everything.
        self.applications
            .rows()
            .find(|p| p.id == id)
            .or_else(|| self.applications.all_programs().find(|p| p.id == id))
            .cloned()
    }

    /// A file dropped on the window: on the Applications screen, a program
    /// (.exe) or shortcut (.lnk) is looked up; anything else is refused with
    /// a reason that clears itself. Nothing is removed by dropping.
    fn file_dropped(&mut self, path: &std::path::Path) -> Task<Message> {
        self.drop_hover = false;
        if let Some(crate::modal::Modal::Shred(_)) = &self.modal {
            let dropped = path.to_string_lossy().into_owned();
            return self.shred_update(crate::deep_clean::shred_dialog::Msg::Dropped(dropped));
        }
        if self.screen != Screen::Applications || self.modal.is_some() {
            return Task::none();
        }
        let text = path.to_string_lossy().into_owned();
        let lower = text.to_lowercase();
        let refusal = if !(lower.ends_with(".exe") || lower.ends_with(".lnk")) {
            Some("explorerV3.drop.notProgram")
        } else if !prune_core::programs::find::is_drive_path(&text) {
            Some("explorerV3.drop.unreadable")
        } else {
            None
        };
        if let Some(key) = refusal {
            let words = self.catalog.t(key, &[]);
            return self.toast(NewToast { tone: Tone::Danger, ttl: Some(8000), ..NewToast::new(words) });
        }
        self.open_find(&text)
    }

    /// "Find in Prune": look the file up, then hand a match to the ordinary
    /// uninstall dialog or offer Forced uninstall.
    pub fn open_find(&mut self, path: &str) -> Task<Message> {
        let generation = self.generation();
        let programs: Vec<_> = self.applications.all_programs().cloned().collect();
        self.modal = Some(crate::modal::Modal::Find(Box::new(crate::uninstall::find::Find::new(path, generation))));
        crate::modal::find_lookup(generation, path.to_owned(), programs)
    }

    fn find_effect(&mut self, e: crate::uninstall::find::Effect) -> Task<Message> {
        use crate::uninstall::find::Effect;
        match e {
            Effect::Remove { program_id } => self.open_removal(&program_id),
            Effect::Forced { name, folder } => self.open_forced(&name, &folder),
            Effect::Close => self.close_modal(false),
        }
    }

    /// The right review for a program a dropped file belongs to: the uninstall
    /// dialog for a registry program, the source dialog for Store apps,
    /// packages, updates and features, Forced uninstall for what nothing
    /// registered.
    fn open_removal(&mut self, id: &str) -> Task<Message> {
        use prune_core::programs::model::Source;
        let Some(program) = self.find_program(id) else { return self.close_modal(false) };
        match program.source {
            Source::Registry => self.open_uninstall(id),
            Source::Unregistered | Source::OtherUser => {
                self.open_forced(&program.name, program.install_location.as_deref().unwrap_or(""))
            }
            Source::Extension => self.close_modal(false),
            _ => self.open_source(id),
        }
    }

    fn open_uninstall(&mut self, id: &str) -> Task<Message> {
        let Some(program) = self.find_program(id) else { return Task::none() };
        let running = self.applications.running.contains_key(id);
        let generation = self.generation();
        let d = crate::uninstall::dialog::Uninstall::new(program, running, self.uninstall_options(), None, generation);
        self.modal = Some(crate::modal::Modal::Uninstall(Box::new(d)));
        Task::none()
    }

    /// Windows' Properties sheet for the program's main executable. The file
    /// is looked for off the UI thread: finding it can walk a whole folder.
    fn show_properties(&mut self, id: &str) -> Task<Message> {
        let Some(program) = self.find_program(id) else { return Task::none() };
        applications::blocking(move || {
            let Some(target) = prune_core::programs::properties::main_executable_for(&program) else {
                return Err("No program file was found for this program.".to_owned());
            };
            let path = prune_core::programs::properties::resolve_properties_target(&target).map_err(str::to_owned)?;
            prune_core::programs::hunter::show_file_properties(&path)
        })
        .map(Message::PropertiesDone)
    }

    fn copy_uninstall_command(&mut self, id: &str) -> Task<Message> {
        let Some(command) = self.find_program(id).and_then(|p| p.uninstall_string) else { return Task::none() };
        let words = self.catalog.t("applications.commandCopied", &[]);
        let toast = self.toast(NewToast { tone: Tone::Info, ..NewToast::new(words) });
        Task::batch([iced::clipboard::write(command), toast])
    }

    /// Forgets the install monitor's record of this program. Nothing on the
    /// machine changes; the program loses its Monitored badge.
    fn delete_trace(&mut self, id: &str) -> Task<Message> {
        let Some(program) = self.find_program(id) else { return Task::none() };
        let Some(trace) = prune_core::programs::accounts::trace_for_program(&program, &self.applications.table.traces)
        else {
            return Task::none();
        };
        let trace_id = trace.id.clone();
        let Some(root) = self.settings_path.as_ref().and_then(|p| p.parent()).map(|d| d.join("install-traces")) else {
            return Task::none();
        };
        applications::blocking(move || {
            let ok = prune_core::monitor::traces::Store { root }.delete(&trace_id);
            (trace_id, ok)
        })
        .map(|(id, ok)| Message::TraceDeleted(id, ok))
    }

    /// Hides or shows one program, saved straight away. The list is read from
    /// the settings at the moment of the click, so two quick hides do not
    /// start from the same list. The toast carries Undo, because the row it
    /// talks about has just gone from under the pointer.
    fn set_hidden(&mut self, id: &str, hide: bool) -> Task<Message> {
        use prune_core::i18n::FluentValue;
        use prune_core::programs::hidden::{normalize_hidden_programs, program_hide_key, with_program_hidden};
        let Some(program) = self.applications.all_programs().find(|p| p.id == id).cloned() else {
            return Task::none();
        };
        let Some(key) = program_hide_key(&program) else { return Task::none() };
        let current = normalize_hidden_programs(self.settings.rest.get("hiddenPrograms"));
        let next = with_program_hidden(&current, &program, hide);
        self.settings.set_rest("hiddenPrograms", Value::Array(next.into_iter().map(Value::String).collect()));
        self.applications.set_hidden(&key, hide);
        let name = [("name", FluentValue::from(program.name.as_str()))];
        let toast = if hide {
            let undo = self.catalog.t("dashboardQolV3.undo.action", &[]);
            NewToast {
                action: Some((undo, ToastAction::Unhide(program.id.clone()))),
                ..NewToast::new(self.catalog.t("hiddenProgramsV1.hiddenToast", &name))
            }
        } else {
            NewToast::new(self.catalog.t("hiddenProgramsV1.unhiddenToast", &name))
        };
        let said = self.toast(toast);
        Task::batch([said, self.save_settings()])
    }

    /// Writes the settings as they are now. Two saves close together land in the
    /// order they were asked for.
    fn save_settings(&mut self) -> Task<Message> {
        let Some(path) = self.settings_path.clone() else { return Task::none() };
        let settings = self.settings.clone();
        let (said, heard) = std::sync::mpsc::channel();
        let save = self.settings_saver.save(move || {
            let saved = prune_core::clean::scheduler::save_beside_the_runner(&path, &settings);
            let _ = said.send(saved.err().map(|e| e.to_string()));
        });
        crate::modal::worker(move |send| {
            save();
            // Nothing is said when a newer save has written these settings too.
            if let Ok(error) = heard.try_recv() {
                send(Message::Settings(crate::settings::Msg::Saved(error)));
            }
        })
    }

    pub fn deep_clean(&self) -> &crate::deep_clean::DeepClean {
        &self.deep_clean
    }

    fn deep_clean_update(&mut self, msg: crate::deep_clean::Msg) -> Task<Message> {
        let env = crate::deep_clean::Env { settings: &self.settings, catalog: self.catalog, now_ms: unix_ms() };
        let was_cleaning = self.deep_clean.cleaning;
        let effects = self.deep_clean.update(msg, &env);
        let narrow = if self.deep_clean.cleaning { 1.0 } else { 0.0 };
        self.clean_split.set(narrow, SPLIT, Duration::ZERO, SPLIT_EASE, self.reduced_motion);
        let mut tasks: Vec<Task<Message>> = effects.into_iter().map(|e| self.deep_clean_effect(e)).collect();
        tasks.push(self.ask_about_wipe());
        tasks.push(self.dashboard_follows(was_cleaning));
        Task::batch(tasks)
    }

    /// The free-space wipe has a question of its own, asked every time it is
    /// ticked. It opens once nothing else is being asked.
    fn ask_about_wipe(&mut self) -> Task<Message> {
        let asked = self.deep_clean.warning().is_some_and(|row| row.rule.confirm_every_time);
        if !asked || self.modal.is_some() {
            return Task::none();
        }
        let generation = self.generation();
        let (wipe, effects) = crate::deep_clean::wipe_dialog::Wipe::new(&self.settings, generation);
        self.modal = Some(crate::modal::Modal::Wipe(Box::new(wipe)));
        let tasks: Vec<Task<Message>> = effects.into_iter().map(|e| self.wipe_effect(e)).collect();
        Task::batch(tasks)
    }

    fn wipe_effect(&mut self, e: crate::deep_clean::wipe_dialog::Effect) -> Task<Message> {
        use crate::deep_clean::Msg as Screen;
        use crate::deep_clean::wipe_dialog::Effect;
        match e {
            Effect::LoadDrives { generation } => crate::modal::wipe_drives(generation),
            Effect::Measure { generation, ask, drive, passes } => {
                crate::modal::wipe_measure(generation, ask, drive, passes)
            }
            // The wipe runs inside an ordinary clean, which reads the choice
            // from the settings in memory: set here, before the rule is ticked.
            Effect::Add { drive, passes } => {
                self.settings.set_rest("wipeDrive", drive.map_or(Value::Null, Value::String));
                self.settings.set_rest("wipePasses", passes.into());
                let saved = self.save_settings();
                self.modal = None;
                Task::batch([saved, self.deep_clean_update(Screen::WarningYes(false))])
            }
            Effect::Cancel => {
                self.modal = None;
                self.deep_clean_update(Screen::WarningNo)
            }
        }
    }

    fn open_junk(&mut self) -> Task<Message> {
        let generation = self.generation();
        let (junk, effects) = crate::deep_clean::junk_dialog::Junk::new(&self.settings, generation);
        self.modal = Some(crate::modal::Modal::Junk(Box::new(junk)));
        let tasks: Vec<Task<Message>> = effects.into_iter().map(|e| self.junk_effect(e)).collect();
        Task::batch(tasks)
    }

    fn junk_effect(&mut self, e: crate::deep_clean::junk_dialog::Effect) -> Task<Message> {
        use crate::deep_clean::junk_dialog::Effect;
        use crate::deep_clean::{self, Stopper, words};
        use crate::modal::ModalMsg;
        let wrap = |m| Message::Modal(ModalMsg::Junk(m));
        match e {
            Effect::LoadDrives { generation } => crate::modal::junk_drives(generation),
            Effect::Pick { generation } => crate::modal::junk_pick(generation),
            Effect::Scan { generation, roots, patterns } => {
                self.tool_stop = Stopper::default();
                let stop = self.tool_stop.clone();
                deep_clean::junk_scan(generation, roots, patterns, &self.settings, stop).map(wrap)
            }
            Effect::Stop => {
                self.tool_stop.stop();
                Task::none()
            }
            Effect::Remove { generation, paths, patterns } => {
                let limits = self.uninstall_options();
                deep_clean::junk_remove(generation, paths, patterns, &self.settings, limits).map(wrap)
            }
            Effect::SayRemoved(removal) => {
                let removed = [("n", prune_core::i18n::grouped_count(removal.removed_count))];
                let kept = removal.result.skipped.len();
                let result = deep_clean::state::CleanResult::of(vec![removal.result], false);
                let units = self.applications.units;
                let words = format!(
                    "{} {}",
                    self.catalog.t("junkFiles.toast.removed", &removed),
                    words::result_text(&self.catalog, &result, units)
                );
                let label = self.catalog.t("dashboardQolV3.undo.action", &[]);
                let undo = result.batches();
                let action = (!undo.is_empty()).then_some((label, ToastAction::Undo(undo)));
                let said = self.toast(NewToast { tone: Tone::Success, action, ..NewToast::new(words) });
                if kept == 0 {
                    return said;
                }
                let n = [("n", prune_core::i18n::grouped_count(kept as u64))];
                let toast = NewToast {
                    tone: Tone::Warning,
                    detail: Some(self.catalog.t("junkFiles.toast.keptDetail", &[])),
                    ..NewToast::new(self.catalog.t("junkFiles.toast.kept", &n))
                };
                Task::batch([said, self.toast(toast)])
            }
            Effect::SayFailed(why) => {
                let why = [("m", prune_core::i18n::FluentValue::from(why))];
                let words = self.catalog.t("junkFiles.errors.removeFailed", &why);
                self.toast(NewToast { tone: Tone::Danger, ..NewToast::new(words) })
            }
            Effect::Reveal(path) => crate::modal::junk_reveal(path),
            Effect::SayRevealFailed(why) => self.toast(NewToast { tone: Tone::Warning, ..NewToast::new(why) }),
            Effect::OpenSettings => {
                self.modal = None;
                self.go(Screen::Settings)
            }
            Effect::Close => self.close_modal(false),
        }
    }

    /// The Shred tool, with nothing in its list, or with what File Explorer was
    /// asked to shred. That only fills the list: nothing is counted or destroyed
    /// until the person goes on.
    pub fn open_shred(&mut self, paths: Vec<String>) -> Task<Message> {
        if !matches!(self.modal, Some(crate::modal::Modal::Shred(_))) {
            let generation = self.generation();
            let shred = crate::deep_clean::shred_dialog::Shred::new(&self.settings, generation);
            self.modal = Some(crate::modal::Modal::Shred(Box::new(shred)));
        }
        self.shred_update(crate::deep_clean::shred_dialog::Msg::Requested(paths))
    }

    fn shred_update(&mut self, msg: crate::deep_clean::shred_dialog::Msg) -> Task<Message> {
        self.modal_update(crate::modal::ModalMsg::Shred(msg))
    }

    fn shred_effect(&mut self, e: crate::deep_clean::shred_dialog::Effect) -> Task<Message> {
        use crate::deep_clean::shred_dialog::Effect;
        use crate::deep_clean::{self, Stopper};
        use crate::modal::ModalMsg;
        match e {
            Effect::Pick { generation, folders } => crate::modal::shred_pick(generation, folders),
            Effect::Preview { generation, paths } => {
                let guards = prune_core::clean::guards::CleanGuards::from_settings(&self.settings, None);
                crate::modal::shred_preview(generation, paths, guards)
            }
            Effect::Start { generation, paths, passes } => {
                self.tool_stop = Stopper::default();
                let stop = self.tool_stop.clone();
                deep_clean::shred(generation, paths, passes, &self.settings, stop)
                    .map(|m| Message::Modal(ModalMsg::Shred(m)))
            }
            Effect::Stop => {
                self.tool_stop.stop();
                Task::none()
            }
            Effect::Close => self.close_modal(false),
        }
    }

    fn deep_clean_effect(&mut self, effect: crate::deep_clean::Effect) -> Task<Message> {
        use crate::deep_clean::{self, Effect, Stopper, words};
        use prune_core::data_dirs::deep_clean_ui_file;
        let units = self.applications.units;
        match effect {
            Effect::Load => deep_clean::load(deep_clean_ui_file()).map(Message::DeepClean),
            Effect::LoadIcons => deep_clean::icons().map(Message::DeepClean),
            Effect::StartScan(number) => {
                self.scan_stop = Stopper::default();
                deep_clean::scan(number, &self.settings, self.scan_stop.clone()).map(Message::DeepClean)
            }
            Effect::StopScan => {
                self.scan_stop.stop();
                Task::none()
            }
            Effect::StartClean { number, ids, removal } => {
                self.clean_stop = Stopper::default();
                deep_clean::clean(number, ids, removal, &self.settings, self.clean_stop.clone()).map(Message::DeepClean)
            }
            Effect::StopClean => {
                self.clean_stop.stop();
                Task::none()
            }
            Effect::CleanElevated { number, ids } => {
                deep_clean::elevated(number, ids, &self.settings).map(Message::DeepClean)
            }
            Effect::Set(key, value) => {
                self.settings.set_rest(key, value);
                self.save_settings()
            }
            Effect::Remember(memory) => {
                let save = self.memory_saver.save(move || {
                    let _ = memory.save(&deep_clean_ui_file());
                });
                crate::modal::worker(move |_| save())
            }
            Effect::SayCleaned { result, undo } => {
                self.freed_count = Tween::at(0.0);
                self.freed_count.set(1.0, COUNT_UP, Duration::ZERO, crate::motion::STANDARD, self.reduced_motion);
                self.deep_clean.counted = self.freed_count.is_moving().then_some(0.0);
                let lead = if result.stopped { "deepClean.cleanupStopped" } else { "deepClean.cleanupComplete" };
                let words =
                    format!("{} {}", self.catalog.t(lead, &[]), words::result_text(&self.catalog, &result, units));
                let tone = if result.stopped { Tone::Warning } else { Tone::Success };
                let label = self.catalog.t("dashboardQolV3.undo.action", &[]);
                let action = (!undo.is_empty()).then_some((label, ToastAction::Undo(undo)));
                let said = self.toast(NewToast { tone, action, ..NewToast::new(words) });
                let locked = if result.stopped { Vec::new() } else { words::locked_files(&result) };
                if locked.is_empty() {
                    return said;
                }
                let n = [("count", prune_core::i18n::count(locked.len()))];
                let toast = NewToast {
                    tone: Tone::Warning,
                    detail: Some(self.catalog.t("deepClean.locked.detail", &[])),
                    paths: locked.iter().take(5).map(|p| (*p).to_owned()).collect(),
                    ..NewToast::new(self.catalog.t("deepClean.locked.message", &n))
                };
                Task::batch([said, self.toast(toast)])
            }
            Effect::SayFailed(why) => self.toast(NewToast { tone: Tone::Warning, ..NewToast::new(why) }),
            Effect::OpenQuarantine => self.open_kept(crate::quarantine::Tab::Quarantine),
            Effect::OpenJunk => self.open_junk(),
            Effect::OpenShred => self.open_shred(Vec::new()),
        }
    }

    /// An extension's "Copy page address": the address goes on the clipboard
    /// and a toast says where to paste it. Prune never starts a browser.
    fn copy_extension_address(&mut self, id: &str) -> Task<Message> {
        use prune_core::i18n::FluentValue;
        let Some(program) = self.find_program(id) else { return Task::none() };
        let browser = program.browser.clone().unwrap_or_default();
        let address = prune_core::programs::extensions::extension_page_address(
            &browser,
            program.extension_id.as_deref().unwrap_or(""),
        );
        let Some(address) = address else {
            let words = self.catalog.t("uninstallerV3.extensions.failed", &[]);
            return self.toast(NewToast { tone: Tone::Danger, ..NewToast::new(words) });
        };
        let words = self.catalog.t("uninstallerV3.extensions.copied", &[("b", FluentValue::from(browser))]);
        let toast = self.toast(NewToast { tone: Tone::Info, ..NewToast::new(words) });
        Task::batch([iced::clipboard::write(address), toast])
    }

    /// The Forced uninstall tool: a name and a folder, then the standalone
    /// uninstall dialog. Hunter hands its findings in as `name` and `folder`.
    fn open_forced(&mut self, name: &str, folder: &str) -> Task<Message> {
        let generation = self.generation();
        self.modal = Some(crate::modal::Modal::Forced(Box::new(crate::uninstall::forced::Forced::new(
            name, folder, generation,
        ))));
        Task::none()
    }

    /// Hunter: minimise Prune, show the crosshair, read what it was dropped
    /// on, and bring Prune back with the answer.
    fn open_hunter(&mut self) -> Task<Message> {
        let generation = self.generation();
        self.modal = Some(crate::modal::Modal::Hunter(Box::new(crate::uninstall::hunter::Hunter::new(generation))));
        Task::none()
    }

    fn hunter_effect(&mut self, e: crate::uninstall::hunter::Effect) -> Task<Message> {
        use crate::uninstall::hunter::Effect;
        match e {
            Effect::StartWidget { generation } => {
                let hint = crate::hunter_widget::sanitize_label(
                    &self.catalog.t("uninstallerV3.hunter.widgetHint", &[]),
                    "Drag onto a window",
                );
                let minimize = self.window.map_or_else(Task::none, |id| window::minimize(id, true));
                Task::batch([minimize, crate::modal::hunt_widget(self.hunt_widget.clone(), generation, hint)])
            }
            Effect::CancelWidget => {
                self.hunt_widget.close();
                Task::none()
            }
            Effect::Lookup { generation, x, y } => {
                // The crosshair hid itself on the drop; this removes it.
                self.hunt_widget.close();
                let programs: Vec<_> = self.applications.all_programs().cloned().collect();
                crate::modal::hunt_lookup(generation, x, y, programs)
            }
            Effect::Restore => {
                self.hunt_widget.close();
                self.reveal()
            }
            Effect::End { generation, pid, exe } => crate::modal::end_process(generation, pid, exe),
            Effect::DisableStartup { generation, id } => crate::modal::hunt_startup_off(generation, id),
            Effect::Reveal(path) => crate::modal::reveal(path),
            Effect::Properties { generation, path } => crate::modal::properties(generation, path),
            Effect::Uninstall(id) => self.open_uninstall(&id),
            Effect::RestartAdmin => crate::modal::restart_admin(),
            Effect::Quit => {
                // The elevated copy is starting and waits for this process to end.
                crate::update_button::install_on_quit(None);
                self.save_window_state();
                iced::exit()
            }
            Effect::Forced { name, folder } => self.open_forced(&name, &folder),
            Effect::Close => self.close_modal(false),
        }
    }

    /// Other accounts: one question, then the list gains their programs.
    fn open_accounts(&mut self) -> Task<Message> {
        let generation = self.generation();
        let profiles = self.applications.table.profiles.clone();
        self.modal = Some(crate::modal::Modal::Accounts(Box::new(
            crate::uninstall::other_accounts::OtherAccounts::new(profiles, generation),
        )));
        Task::none()
    }

    fn accounts_effect(&mut self, e: crate::uninstall::other_accounts::Effect) -> Task<Message> {
        use crate::uninstall::other_accounts::Effect;
        match e {
            Effect::Scan { generation, profiles } => crate::modal::scan_accounts(generation, profiles),
            Effect::Publish(programs) => {
                self.applications.set_other_users(programs);
                Task::none()
            }
            Effect::Close => self.close_modal(false),
        }
    }

    /// Install with monitoring: the monitor lives here, so closing the dialog
    /// while an installer runs loses nothing.
    fn open_monitor(&mut self) -> Task<Message> {
        let generation = self.generation();
        let programs: Vec<_> = self.applications.all_programs().cloned().collect();
        let today = prune_core::monitor::tracefile::iso8601(prune_core::monitor::session::now_ms())[..10].to_owned();
        let (d, effects) = crate::uninstall::monitor::MonitorDialog::new(
            crate::uninstall::monitor::Installed::of(&programs),
            today,
            generation,
        );
        self.modal = Some(crate::modal::Modal::Monitor(Box::new(d)));
        Task::batch(effects.into_iter().map(|e| self.monitor_effect(e)))
    }

    fn monitor_effect(&mut self, e: crate::uninstall::monitor::Effect) -> Task<Message> {
        use crate::modal::ModalMsg;
        use crate::uninstall::monitor::{Effect, Msg, ToastTone};
        let monitor = self.install_monitor.clone();
        match e {
            Effect::Poll { generation } => crate::modal::monitor_poll(monitor, generation),
            Effect::PollAfter { generation } => {
                after(Duration::from_millis(1500), Message::Modal(ModalMsg::Monitor(Msg::Poll(generation))))
            }
            Effect::LoadTraces { generation } => crate::modal::monitor_traces(generation),
            Effect::ReadPrograms => self.applications.refresh().map(Message::Applications),
            Effect::PickInstaller { generation } => crate::modal::monitor_pick(generation),
            Effect::Start { generation, path } => crate::modal::monitor_start(monitor, generation, path),
            Effect::Finish { generation } => crate::modal::monitor_finish(monitor, generation),
            Effect::Cancel { generation } => crate::modal::monitor_cancel(monitor, generation),
            Effect::Delete { generation, id } => crate::modal::monitor_delete(generation, id),
            Effect::Export { generation, id, file_name } => crate::modal::monitor_export(generation, id, file_name),
            Effect::Import { generation } => {
                let programs: Vec<_> = self.applications.all_programs().cloned().collect();
                crate::modal::monitor_import(generation, programs)
            }
            Effect::Toast { tone, text } => {
                use prune_core::i18n::count;
                let words = self.catalog.t(
                    "uninstallerV3.monitor.traceFile.importedToast",
                    &[("i", count(text.imported)), ("s", count(text.skipped)), ("r", count(text.rejected))],
                );
                let tone = match tone {
                    ToastTone::Success => Tone::Success,
                    ToastTone::Warning => Tone::Warning,
                    ToastTone::Info => Tone::Info,
                };
                self.toast(NewToast { tone, ..NewToast::new(words) })
            }
            // Read again here: the read above does nothing while another runs.
            Effect::Close => {
                let changed = matches!(&self.modal, Some(crate::modal::Modal::Monitor(d)) if d.changed);
                self.close_modal(changed)
            }
        }
    }

    fn forced_effect(
        &mut self,
        e: crate::uninstall::forced::Effect,
        opts: &prune_core::uninstall::options::UninstallOptions,
    ) -> Task<Message> {
        use crate::uninstall::forced::Effect;
        match e {
            Effect::Browse { generation } => crate::modal::pick_folder(generation),
            Effect::Continue(program) => {
                let generation = self.generation();
                let d = crate::uninstall::dialog::Uninstall::standalone(*program, opts.clone(), generation);
                self.modal = Some(crate::modal::Modal::Uninstall(Box::new(d)));
                Task::none()
            }
            Effect::Close => self.close_modal(false),
        }
    }

    fn open_source(&mut self, id: &str) -> Task<Message> {
        let Some(program) = self.find_program(id) else { return Task::none() };
        let generation = self.generation();
        let d = crate::uninstall::source::SourceRemove::new(program, generation);
        self.modal = Some(crate::modal::Modal::Source(Box::new(d)));
        Task::none()
    }

    fn open_batch(&mut self) -> Task<Message> {
        let programs: Vec<prune_core::programs::model::Program> =
            self.applications.selected_rows().into_iter().cloned().collect();
        if programs.is_empty() {
            return Task::none();
        }
        let label =
            self.catalog.t("batchUninstallModal.historyLabel", &[("n", prune_core::i18n::count(programs.len()))]);
        let generation = self.generation();
        let b = crate::uninstall::batch::Batch::new(&programs, self.uninstall_options(), label, generation);
        self.modal = Some(crate::modal::Modal::Batch(Box::new(b)));
        Task::none()
    }

    fn keep_history(&self) -> bool {
        self.settings.rest.get("keepUninstallHistory") != Some(&Value::Bool(false))
    }

    /// A dialog message, and the work its effects start.
    fn modal_update(&mut self, msg: crate::modal::ModalMsg) -> Task<Message> {
        use crate::modal::{Modal, ModalMsg};
        let opts = self.uninstall_options();
        let effects = match (&mut self.modal, msg) {
            (Some(Modal::Uninstall(d)), ModalMsg::Uninstall(m)) => Effects::Single(d.update(m)),
            (Some(Modal::Batch(b)), ModalMsg::Batch(m)) => Effects::Batch(b.update(m)),
            (Some(Modal::Source(s)), ModalMsg::Source(m)) => Effects::Source(s.update(m)),
            (Some(Modal::Forced(f)), ModalMsg::Forced(m)) => Effects::Forced(f.update(m)),
            (Some(Modal::Hunter(h)), ModalMsg::Hunter(m)) => Effects::Hunter(h.update(m)),
            (Some(Modal::Monitor(d)), ModalMsg::Monitor(m)) => Effects::Monitor(d.update(m)),
            (Some(Modal::Accounts(a)), ModalMsg::Accounts(m)) => Effects::Accounts(a.update(m)),
            (Some(Modal::Find(f)), ModalMsg::Find(m)) => Effects::Find(f.update(m)),
            (Some(Modal::Junk(j)), ModalMsg::Junk(m)) => Effects::Junk(j.update(m)),
            (Some(Modal::Shred(s)), ModalMsg::Shred(m)) => Effects::Shred(s.update(m)),
            (Some(Modal::Wipe(w)), ModalMsg::Wipe(m)) => Effects::Wipe(w.update(m)),
            (Some(Modal::Disk(d)), ModalMsg::Disk(m)) => Effects::Disk(d.update(m, &self.catalog)),
            (Some(Modal::Duplicates(_)), ModalMsg::Duplicates(m)) => Effects::Duplicates(m),
            (Some(Modal::AddStartup(a)), ModalMsg::AddStartup(m)) => Effects::AddStartup(a.update(m)),
            (Some(Modal::Tools(d)), ModalMsg::Tools(m)) => Effects::Tools(d.update(m)),
            (Some(Modal::BugReport(d)), ModalMsg::BugReport(m)) => Effects::BugReport(d.update(m)),
            (Some(Modal::WhatsNew(d)), ModalMsg::WhatsNew(m)) => Effects::WhatsNew(d.unasked, m),
            (Some(Modal::ModeChoice(d)), ModalMsg::ModeChoice(m)) => match m {
                crate::mode_choice::Msg::Pick(mode) => {
                    d.picked = mode;
                    return Task::none();
                }
                crate::mode_choice::Msg::Updates(auto) => {
                    d.auto = auto;
                    return Task::none();
                }
                crate::mode_choice::Msg::Continue => {
                    let (picked, auto) = (d.picked, d.auto);
                    return self.answer_mode(picked, Some(auto));
                }
                crate::mode_choice::Msg::Close => {
                    let kept = interface::chosen(&self.settings);
                    let kept = kept.unwrap_or_else(|| interface::offered(&self.settings));
                    return self.answer_mode(kept, None);
                }
            },
            (Some(Modal::StartupPicks(d)), ModalMsg::StartupPicks(m)) => match m {
                crate::startup::picks::Msg::Tick(id) => {
                    d.tick(&id);
                    return Task::none();
                }
                crate::startup::picks::Msg::TurnOff => return self.turn_off_picks(),
                crate::startup::picks::Msg::Close => return self.close_modal(false),
            },
            (Some(Modal::StartupCareful(_)), ModalMsg::StartupCareful(m)) => match m {
                crate::startup::careful::Msg::TurnOff => return self.turn_off_asked(),
                crate::startup::careful::Msg::Close => return self.close_modal(false),
            },
            (Some(Modal::Offer(o)), ModalMsg::Offer(m)) => {
                let screen = o.screen;
                let closed = self.close_modal(false);
                return match m {
                    crate::offer::Msg::Add => {
                        let added = self.features_update(crate::features::Msg::Add(screen));
                        Task::batch([closed, added])
                    }
                    crate::offer::Msg::Close => closed,
                };
            }
            (Some(Modal::Shortcuts), ModalMsg::Shortcuts(crate::shortcuts::Msg::Close)) => {
                return self.close_modal(false);
            }
            // A dialog closed or replaced since: its late answers go nowhere.
            _ => return Task::none(),
        };
        let tasks: Vec<Task<Message>> = match effects {
            Effects::Single(list) => list.into_iter().map(|e| self.uninstall_effect(e, &opts)).collect(),
            Effects::Batch(list) => list.into_iter().map(|e| self.batch_effect(e, &opts)).collect(),
            Effects::Source(list) => list.into_iter().map(|e| self.source_effect(e)).collect(),
            Effects::Forced(list) => list.into_iter().map(|e| self.forced_effect(e, &opts)).collect(),
            Effects::Hunter(list) => list.into_iter().map(|e| self.hunter_effect(e)).collect(),
            Effects::Monitor(list) => list.into_iter().map(|e| self.monitor_effect(e)).collect(),
            Effects::Accounts(list) => list.into_iter().map(|e| self.accounts_effect(e)).collect(),
            Effects::Find(list) => list.into_iter().map(|e| self.find_effect(e)).collect(),
            Effects::Junk(list) => list.into_iter().map(|e| self.junk_effect(e)).collect(),
            Effects::Shred(list) => list.into_iter().map(|e| self.shred_effect(e)).collect(),
            Effects::Wipe(list) => list.into_iter().map(|e| self.wipe_effect(e)).collect(),
            Effects::Disk(list) => list.into_iter().map(|e| self.disk_dialog_effect(e)).collect(),
            Effects::Duplicates(m) => vec![self.duplicates_answer(m)],
            Effects::AddStartup(e) => e.into_iter().map(|e| self.add_startup_update(e)).collect(),
            Effects::Tools(e) => e.into_iter().map(|e| self.tools_effect(e)).collect(),
            Effects::BugReport(list) => list.into_iter().map(|e| self.bug_report_effect(e)).collect(),
            Effects::WhatsNew(unasked, m) => vec![self.whats_new_answer(unasked, m)],
        };
        Task::batch(tasks)
    }

    /// Closes the dialog; when it changed what is installed, the list is
    /// read again (sizes kept), as 3.x's `App.jsx` does after one closes.
    fn close_modal(&mut self, changed: bool) -> Task<Message> {
        self.modal = None;
        let read = if changed { self.applications.refresh().map(Message::Applications) } else { Task::none() };
        Task::batch([read, self.notices_soon()])
    }

    fn offer_undo(&mut self, program_name: &str, batch: PathBuf) -> Task<Message> {
        use prune_core::i18n::FluentValue;
        let words = self.catalog.t("dashboardQolV3.undo.movedLeftovers", &[("a", FluentValue::from(program_name))]);
        let undo = self.catalog.t("dashboardQolV3.undo.action", &[]);
        let toast = NewToast {
            tone: Tone::Success,
            action: Some((undo, ToastAction::Undo(vec![batch.display().to_string()]))),
            ..NewToast::new(words)
        };
        self.toast(toast)
    }

    fn save_scan_mode(&mut self, mode: prune_core::leftovers::model::ScanMode) -> Task<Message> {
        let word = crate::uninstall::dialog::scan_mode_word(mode);
        self.settings.set_rest("leftoverScanMode", Value::String(word.into()));
        self.save_settings()
    }

    fn uninstall_effect(
        &mut self,
        e: crate::uninstall::dialog::Effect,
        opts: &prune_core::uninstall::options::UninstallOptions,
    ) -> Task<Message> {
        use crate::modal::{ModalMsg, single_removed};
        use crate::uninstall::dialog::{Effect, Msg};
        use prune_core::uninstall::options::UninstallOptions;
        match e {
            Effect::Uninstall { program_id, restore_point, generation } => {
                let opts = UninstallOptions { restore_point_before_uninstall: restore_point, ..opts.clone() };
                crate::modal::run_uninstall(program_id, opts, generation)
            }
            Effect::Stall { generation } => {
                after(crate::uninstall::flow::STALL, Message::Modal(ModalMsg::Uninstall(Msg::Stall(generation))))
            }
            Effect::TurnOnProtection { generation } => crate::modal::turn_on_protection(move |a| {
                Message::Modal(ModalMsg::Uninstall(Msg::ProtectionAnswer(generation, a)))
            }),
            Effect::Scan { job, generation } => crate::modal::scan(job, opts.clone(), generation),
            Effect::ForcedScan { job, generation } => crate::modal::forced_scan(job, opts.clone(), generation),
            Effect::Remove { request, generation } => {
                crate::modal::remove(request, opts.clone(), single_removed, generation)
            }
            Effect::RecordHistory { fields, generation } => {
                crate::modal::record_history(fields, self.keep_history(), Some(generation))
            }
            Effect::PatchHistory { id, fields } => crate::modal::patch_history(id, fields),
            Effect::SaveScanMode(mode) => self.save_scan_mode(mode),
            Effect::OfferUndo { program_name, batch } => self.offer_undo(&program_name, batch),
            Effect::Close { uninstalled } => self.close_modal(uninstalled),
        }
    }

    fn batch_effect(
        &mut self,
        e: crate::uninstall::batch::Effect,
        opts: &prune_core::uninstall::options::UninstallOptions,
    ) -> Task<Message> {
        use crate::modal::{ModalMsg, batch_removed};
        use crate::uninstall::batch::{Effect, Msg};
        use prune_core::uninstall::options::UninstallOptions;
        match e {
            Effect::RunProgram { program, restore_point, generation } => {
                let opts = UninstallOptions { restore_point_before_uninstall: restore_point, ..opts.clone() };
                crate::modal::run_batch_program(*program, opts, generation)
            }
            Effect::Stall { id, generation } => {
                after(crate::uninstall::flow::STALL, Message::Modal(ModalMsg::Batch(Msg::Stall(generation, id))))
            }
            Effect::TurnOnProtection { generation } => crate::modal::turn_on_protection(move |a| {
                Message::Modal(ModalMsg::Batch(Msg::ProtectionAnswer(generation, a)))
            }),
            Effect::ScanAll { jobs, generation } => crate::modal::scan_all(jobs, opts.clone(), generation),
            Effect::Remove { request, generation } => {
                crate::modal::remove(request, opts.clone(), batch_removed, generation)
            }
            Effect::RecordHistory(fields) => crate::modal::record_history(fields, self.keep_history(), None),
            Effect::OfferUndo { program_name, batch } => self.offer_undo(&program_name, batch),
            Effect::Close { finished } => self.close_modal(finished),
        }
    }

    fn source_effect(&mut self, e: crate::uninstall::source::Effect) -> Task<Message> {
        use crate::uninstall::source::Effect;
        match e {
            Effect::Remove { program, allow_without_restore_point, generation } => {
                crate::modal::remove_source(*program, allow_without_restore_point, generation)
            }
            Effect::RecordHistory(fields) => crate::modal::record_history(fields, self.keep_history(), None),
            Effect::Close { removed } => self.close_modal(removed),
        }
    }

    fn now_ms(&self) -> u64 {
        self.epoch.elapsed().as_millis() as u64
    }

    /// Shows a toast, and wakes up for it when it needs to.
    pub fn toast(&mut self, toast: NewToast) -> Task<Message> {
        let now = self.now_ms();
        self.toasts.add(toast, now);
        self.schedule_toasts(now)
    }

    /// The toasts on screen, newest first.
    pub fn toasts(&self) -> &Toasts {
        &self.toasts
    }

    /// One wake-up for the next thing a toast does on its own; none while
    /// no toast is shown or the one already scheduled comes first.
    fn schedule_toasts(&mut self, now: u64) -> Task<Message> {
        let Some(wait) = self.toasts.next_wake(now) else { return Task::none() };
        let at = now + wait.as_millis() as u64;
        if self.toast_wake.is_some_and(|pending| pending <= at) {
            return Task::none();
        }
        self.toast_wake = Some(at);
        after(wait, Message::Toast(crate::toast::Msg::Wake))
    }

    fn toast_msg(&mut self, msg: crate::toast::Msg) -> Task<Message> {
        use crate::toast::Msg;
        let now = self.now_ms();
        match msg {
            Msg::Hover(id, on) => self.toasts.hover(&id, on, now),
            Msg::Dismiss(id) => {
                self.toasts.dismiss(&id);
            }
            Msg::Press(id) => {
                if let Some(action) = self.toasts.press(&id, now) {
                    let task = self.toast_action(action);
                    return Task::batch([task, self.schedule_toasts(now)]);
                }
            }
            Msg::Wake => {
                if self.toast_wake.is_some_and(|at| at <= now) {
                    self.toast_wake = None;
                }
                self.toasts.expire(now);
            }
        }
        self.schedule_toasts(now)
    }

    /// What a toast's button does.
    fn toast_action(&mut self, action: ToastAction) -> Task<Message> {
        match action {
            ToastAction::Unhide(id) => self.set_hidden(&id, false),
            ToastAction::Undo(dirs) => {
                let total = dirs.len();
                Task::future(async move {
                    let (tx, rx) = iced::futures::channel::oneshot::channel();
                    std::thread::spawn(move || {
                        let store = prune_core::removal::quarantine::Store::system();
                        let restore =
                            |dir: &str| store.restore(std::path::Path::new(dir)).map(|_| ()).map_err(|e| e.to_string());
                        let _ = tx.send(crate::uninstall::flow::restore_batches(&dirs, &restore));
                    });
                    let outcome = rx.await.unwrap_or_default();
                    Message::Undone(outcome, total)
                })
            }
        }
    }

    /// The toast that says how an Undo went (3.x `useQuarantineUndo`).
    fn undone(&mut self, outcome: &crate::uninstall::flow::Restored, total: usize) -> Task<Message> {
        use prune_core::i18n::FluentValue;
        let restored = outcome.restored.len();
        let toast = if restored == total {
            NewToast { tone: Tone::Success, ..NewToast::new(self.catalog.t("dashboardQolV3.undo.done", &[])) }
        } else if restored > 0 {
            let args = [("a", FluentValue::from(restored)), ("b", FluentValue::from(total))];
            NewToast { tone: Tone::Warning, ..NewToast::new(self.catalog.t("dashboardQolV3.undo.partial", &args)) }
        } else if let Some((_, error)) = outcome.failed.first() {
            let args = [("a", FluentValue::from(error.as_str()))];
            NewToast { tone: Tone::Danger, ..NewToast::new(self.catalog.t("dashboardQolV3.undo.failed", &args)) }
        } else {
            NewToast { tone: Tone::Warning, ..NewToast::new(self.catalog.t("dashboardQolV3.undo.gone", &[])) }
        };
        let said = self.toast(toast);
        if restored == 0 {
            return said;
        }
        let others = self.came_back(&outcome.restored);
        let kept = self.quarantine_changed();
        Task::batch([said, others, kept])
    }

    /// Tab / Shift+Tab move keyboard focus through the rail (the only
    /// focusable things in Phase 1) and wrap; Enter or Space opens the
    /// focused screen.
    fn focus_key(&mut self, k: &KeyInput) -> Task<Message> {
        match k.key.as_str() {
            "Tab" => {
                let stops = self.stops();
                let n = stops.len();
                let at = self.focus.and_then(|s| stops.iter().position(|o| *o == s));
                let next = match (at, k.shift) {
                    (None, false) => 0,
                    (None, true) => n - 1,
                    (Some(i), false) => (i + 1) % n,
                    (Some(i), true) => (i + n - 1) % n,
                };
                self.focus = Some(stops[next]);
                self.sync_rail();
                if let Stop::Screen(screen) = stops[next] {
                    return self.rail_in_sight(screen);
                }
            }
            // A space or Enter typed into the search box is text, not a press.
            "Enter" | " " if !self.typing => {
                if let Some(stop) = self.focus {
                    return self.press_stop(stop);
                }
            }
            _ => {}
        }
        Task::none()
    }

    /// The window moved, resized or zoomed: save once things have been
    /// still for `SAVE_DEBOUNCE` (3.x's 500 ms debounce).
    fn window_changed(&mut self, now: Instant) -> Task<Message> {
        self.last_change = Some(now);
        if self.save_pending || self.state_path.is_none() {
            return Task::none();
        }
        self.save_pending = true;
        after(window_state::SAVE_DEBOUNCE, Message::SaveTimer)
    }

    fn save_timer(&mut self, now: Instant) -> Task<Message> {
        let quiet = self.last_change.map_or(window_state::SAVE_DEBOUNCE, |t| now.saturating_duration_since(t));
        if quiet < window_state::SAVE_DEBOUNCE {
            return after(window_state::SAVE_DEBOUNCE - quiet, Message::SaveTimer);
        }
        self.save_pending = false;
        self.save_window_state();
        Task::none()
    }

    /// Writes window-state.json now. Best effort, like 3.x: a failed save
    /// never blocks closing.
    fn save_window_state(&mut self) {
        self.read_bounds();
        let (Some(path), Some(bounds)) = (&self.state_path, self.bounds) else { return };
        let state = WindowState { bounds, is_maximized: self.is_maximized, zoom_level: self.zoom_level };
        let _ = window_state::save(path, &state);
    }

    #[cfg(windows)]
    fn read_bounds(&mut self) {
        if let Some((bounds, maximized)) = self.hwnd.and_then(|h| window_state::win32::read(hwnd(h))) {
            self.bounds = Some(bounds);
            self.is_maximized = maximized;
        }
    }

    #[cfg(not(windows))]
    fn read_bounds(&mut self) {}

    fn prepare_window(&mut self, id: window::Id) -> Task<Message> {
        let saved = self.saved_window.take();
        let dark = self.dark;
        titlebar::set_zoom_level(self.zoom_level);
        window::run(id, move |w| platform::prepare(w, saved.as_ref(), dark))
            .map(|(hwnd, maximized)| Message::WindowPrepared(hwnd, maximized))
    }

    /// The theme follows Windows when set to System. Rechecked when the
    /// window gains focus (after the person changes it in Settings), which
    /// costs nothing while idle.
    fn recheck_os_theme(&mut self) {
        let dark = theme::is_dark(self.theme, theme::os_prefers_light());
        if dark != self.dark {
            self.dark = dark;
            // The bar repaints from the palette; DWM's border follows too.
            #[cfg(windows)]
            if let Some(h) = self.hwnd {
                titlebar::win32::set_dark_frame(hwnd(h), dark);
            }
        }
        // The taskbar's own setting may have changed with it, or alone.
        self.taskbar_light = theme::taskbar_is_light();
        self.follow_icon();
    }

    pub fn view(&self) -> Element<'_, Message> {
        let p = self.palette();
        let bar = titlebar::view(Bar {
            palette: p,
            dark: self.dark,
            zoom_level: self.zoom_level,
            hover: self.caption_hover,
            pressed: self.caption_pressed,
            maximized: self.maximized,
            logo: (!self.icon_as_shipped()).then(|| crate::appicon::picture(self.logo_look())),
        });
        let content: Element<'_, Message> = if self.update_is_open() {
            crate::update_page::view(&self.update_button, &self.catalog, p).map(Message::Update)
        } else if self.screen == Screen::Applications {
            let ctx = applications::view::Ctx {
                catalog: &self.catalog,
                palette: p,
                handles: &self.applications.handles,
                folded: self.folded(),
                columns: self.application_columns(),
            };
            applications::view::view(&self.applications, ctx).map(Message::Applications)
        } else if self.screen == Screen::DeepClean {
            let narrow = self.clean_split.value();
            crate::deep_clean::page::view(&self.deep_clean, self.deep_clean_ctx(), unix_ms(), narrow)
                .map(Message::DeepClean)
        } else if self.screen == Screen::DiskMap {
            crate::disk_map::page::view(&self.disk_map, self.disk_map_ctx(), self.disk_shape()).map(Message::DiskMap)
        } else if self.screen == Screen::Duplicates {
            let ctx = self.disk_map_ctx();
            crate::duplicates::page::view(&self.duplicates, self.recent_folders(), ctx).map(Message::Duplicates)
        } else if self.screen == Screen::Startup {
            let (columns, order) = (self.startup_columns(), self.startup_order());
            crate::startup::page::view(&self.startup, self.disk_map_ctx(), columns, order).map(Message::Startup)
        } else if self.screen == Screen::BrokenShortcuts {
            crate::broken_links::page::view(&self.broken, self.disk_map_ctx()).map(Message::BrokenLinks)
        } else if self.screen == Screen::Installer {
            crate::installer::page::view(&self.installer, self.disk_map_ctx()).map(Message::Installer)
        } else if self.screen == Screen::Updates {
            crate::installer::page::view(&self.updates, self.disk_map_ctx()).map(Message::Updates)
        } else if self.screen == Screen::Games {
            crate::games::page::view(&self.games, self.disk_map_ctx()).map(Message::Games)
        } else if self.screen == Screen::FreshSetup {
            crate::fresh::page::view(&self.fresh, self.disk_map_ctx()).map(Message::FreshSetup)
        } else if self.screen == Screen::GameAnalyzer {
            crate::analyzer::page::view(&self.analyzer, self.disk_map_ctx()).map(Message::GameAnalyzer)
        } else if self.screen == Screen::SimilarPhotos {
            crate::similar::page::view(&self.similar, self.disk_map_ctx()).map(Message::SimilarPhotos)
        } else if self.screen == Screen::StorageReport {
            crate::report::page::view(&self.report, self.disk_map_ctx()).map(Message::StorageReport)
        } else if self.screen == Screen::StorageWatch {
            crate::watch::page::view(&self.watch, self.disk_map_ctx()).map(Message::StorageWatch)
        } else if self.screen == Screen::ScheduledClean {
            crate::scheduled::page::view(&self.scheduled, self.disk_map_ctx()).map(Message::ScheduledClean)
        } else if self.screen == Screen::Organizer {
            crate::organizer::page::view(&self.organizer, self.disk_map_ctx()).map(Message::Organizer)
        } else if self.screen == Screen::RestorePoints {
            crate::restore::page::view(&self.restore, self.disk_map_ctx()).map(Message::RestorePoints)
        } else if self.screen == Screen::Dashboard {
            crate::dashboard::page::view(&self.dashboard, self.dashboard_data(), self.disk_map_ctx())
                .map(Message::Dashboard)
        } else if self.screen == Screen::Features {
            self.features_view()
        } else if self.screen == Screen::Quarantine {
            crate::quarantine::page::view(&self.quarantine, self.quarantine_rules(), self.disk_map_ctx())
                .map(Message::Quarantine)
        } else {
            self.settings_view()
        };
        let content: Element<'_, Message> = if self.update_is_open() {
            content
        } else {
            let (folds, groups) = (self.folds(), self.layout_groups());
            let strip = crate::guide::view(&self.guide, self.screen, folds, &self.catalog, p);
            let page = column![strip.map(Message::Guide), content].width(Length::Fill).height(Length::Fill);
            match crate::guide::editor(&self.guide, self.screen, folds, &self.settings, &groups, &self.catalog, p) {
                Some(editor) => {
                    stack![page, editor.map(Message::Guide)].width(Length::Fill).height(Length::Fill).into()
                }
                None => page.into(),
            }
        };
        let menu: Element<'_, Message> = match &self.applications.menu {
            Some(m) if self.screen == Screen::Applications => {
                applications::menu::view(m, |key| self.catalog.t(key, &[]), p).map(Message::Applications)
            }
            _ if self.screen == Screen::DiskMap => match &self.disk_map.menu {
                Some(m) => crate::disk_map::menu::view(m, &self.catalog, p).map(Message::DiskMap),
                None => space().into(),
            },
            _ if self.screen == Screen::Startup => match &self.startup.menu {
                Some(m) => crate::startup::menu::view(m, &self.catalog, p).map(Message::Startup),
                None => space().into(),
            },
            _ => space().into(),
        };
        let content: Element<'_, Message> = if self.drop_hover && self.screen == Screen::Applications {
            let overlay = crate::drop_zone::overlay(
                self.catalog.t("explorerV3.drop.overlay", &[]),
                self.catalog.t("explorerV3.drop.overlayHint", &[]),
                p,
            );
            stack![content, overlay].width(Length::Fill).height(Length::Fill).into()
        } else {
            content
        };
        let side = self.bar();
        let room = self.rail_room();
        let page = if side.right { row![content, space().width(room)] } else { row![space().width(room), content] };
        let page = page.width(Length::Fill).height(Length::Fill);
        let names = self.names_up();
        let rail = rail::view(
            Rail {
                active: self.screen,
                mode: self.mode(),
                bar: side,
                focus: self.focus,
                hover: self.item_hover,
                width: if names { EXPANDED_WIDTH } else { self.rail_width.value() },
                label_opacity: if names { 1.0 } else { self.label_opacity.value() },
                mark: (self.mark_top.value(), self.mark_share.value()),
                palette: p,
                catalog: &self.catalog,
                update: self.offered_update(),
                update_open: self.update_is_open(),
            },
            rail::Events {
                press: |stop| match stop {
                    Stop::Screen(screen) => Message::Navigate(screen),
                    Stop::Report => Message::ReportBug,
                    Stop::Update => Message::Update(crate::update_button::Msg::Show),
                },
                rail_hover: Message::RailHover,
                item_hover: Message::ItemHover,
            },
            self.dark,
        );
        // 3.x: the bar spans the window above everything, the rail too.
        let body = stack![page, rail].width(Length::Fill).height(Length::Fill);
        // 3.x's washes are fixed to the whole window, under the bar as well
        // (which is opaque, so they show below it only).
        let washes = aurora::aurora(p.bg_base, [p.aurora_1, p.aurora_2, p.aurora_3]);
        let toasts =
            crate::toast::view(&self.toasts, self.now_ms(), p, crate::rail::glass(p, self.dark)).map(Message::Toast);
        let dialog: Element<'_, Message> = match &self.modal {
            Some(modal) => {
                let opts = crate::dialog::Overlay {
                    label: modal.label(&self.catalog),
                    on_close: Some(Message::Modal(modal.close_msg())),
                    dismissible: !modal.busy(),
                    close_on_backdrop: modal.closes_beside(),
                };
                crate::dialog::overlay(modal.view(self.dialog_ctx()).map(Message::Modal), &opts, p)
            }
            None => match self.deep_clean.warning().filter(|_| self.warning_is_open()) {
                Some(row) => {
                    use crate::deep_clean::{Msg, warning};
                    let ctx = self.deep_clean_ctx();
                    let opts = crate::dialog::Overlay {
                        label: warning::words(row, &ctx).title,
                        on_close: Some(Message::DeepClean(Msg::WarningNo)),
                        dismissible: true,
                        close_on_backdrop: false,
                    };
                    let panel = warning::view(row, self.deep_clean.remember, ctx).map(Message::DeepClean);
                    crate::dialog::overlay(panel, &opts, p)
                }
                None => iced::widget::space().into(),
            },
        };
        let root = container(stack![
            washes,
            column![bar, body].width(Length::Fill).height(Length::Fill),
            menu,
            dialog,
            toasts
        ])
        .width(Length::Fill)
        .height(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.bg_base)),
            text_color: Some(p.text_primary),
            ..container::Style::default()
        });
        let wheel = match &self.modal {
            Some(crate::modal::Modal::BugReport(_)) => crate::glide::Wheel::Raw,
            _ if self.reduced_motion => crate::glide::Wheel::Jumps,
            _ => crate::glide::Wheel::Glides,
        };
        let root = crate::glide::glide(root, wheel);
        let first_frame_seen = self.first_frame_seen;
        listener(root, move |event, _captured, at| map_event(event, first_frame_seen, at)).into()
    }
}

/// What a screen reader wrote, in the field whose message this is; `None` when it
/// is no field.
fn written(field: &Message, text: &str) -> Option<Message> {
    use crate::deep_clean::{junk_dialog, shred_dialog};
    use crate::disk_map::dialogs;
    use crate::modal::ModalMsg;
    use crate::uninstall::{dialog, forced, monitor};
    let text = text.to_owned();
    Some(match field {
        Message::DeepClean(crate::deep_clean::Msg::Filter(_)) => {
            Message::DeepClean(crate::deep_clean::Msg::Filter(text))
        }
        Message::Duplicates(crate::duplicates::Msg::Folder(_)) => {
            Message::Duplicates(crate::duplicates::Msg::Folder(text))
        }
        Message::Startup(crate::startup::Msg::Search(_)) => Message::Startup(crate::startup::Msg::Search(text)),
        Message::Modal(ModalMsg::AddStartup(crate::startup::add::Msg::Name(_))) => {
            Message::Modal(ModalMsg::AddStartup(crate::startup::add::Msg::Name(text)))
        }
        Message::Modal(ModalMsg::AddStartup(crate::startup::add::Msg::Command(_))) => {
            Message::Modal(ModalMsg::AddStartup(crate::startup::add::Msg::Command(text)))
        }
        Message::Modal(ModalMsg::BugReport(crate::bug_report::Msg::Title(_))) => {
            Message::Modal(ModalMsg::BugReport(crate::bug_report::Msg::Title(text)))
        }
        Message::Modal(ModalMsg::BugReport(crate::bug_report::Msg::Details(_))) => {
            Message::Modal(ModalMsg::BugReport(crate::bug_report::Msg::Details(text)))
        }
        Message::Applications(applications::Msg::Query(_)) => Message::Applications(applications::Msg::Query(text)),
        Message::Installer(crate::installer::Msg::Query(_)) => Message::Installer(crate::installer::Msg::Query(text)),
        Message::Modal(ModalMsg::Junk(junk_dialog::Msg::Typed(_))) => {
            Message::Modal(ModalMsg::Junk(junk_dialog::Msg::Typed(text)))
        }
        Message::Modal(ModalMsg::Shred(shred_dialog::Msg::Write(_))) => {
            Message::Modal(ModalMsg::Shred(shred_dialog::Msg::Write(text)))
        }
        Message::Modal(ModalMsg::Uninstall(dialog::Msg::SearchTerm(_))) => {
            Message::Modal(ModalMsg::Uninstall(dialog::Msg::SearchTerm(text)))
        }
        Message::Modal(ModalMsg::Forced(forced::Msg::Name(_))) => {
            Message::Modal(ModalMsg::Forced(forced::Msg::Name(text)))
        }
        Message::Modal(ModalMsg::Forced(forced::Msg::Folder(_))) => {
            Message::Modal(ModalMsg::Forced(forced::Msg::Folder(text)))
        }
        Message::Modal(ModalMsg::Monitor(monitor::Msg::Path(_))) => {
            Message::Modal(ModalMsg::Monitor(monitor::Msg::Path(text)))
        }
        Message::DiskMap(crate::disk_map::Msg::Search(_)) => Message::DiskMap(crate::disk_map::Msg::Search(text)),
        Message::Modal(ModalMsg::Disk(dialogs::Msg::Name(_))) => {
            Message::Modal(ModalMsg::Disk(dialogs::Msg::Name(text)))
        }
        Message::Settings(crate::settings::Msg::Type(slot, _)) => {
            Message::Settings(crate::settings::Msg::Type(*slot, text))
        }
        _ => return None,
    })
}

/// Milliseconds since 1970.
pub(crate) fn unix_ms() -> u64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    since.map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// The runtime events the app acts on.
fn map_event(event: &Event, first_frame_seen: bool, at: Option<Point>) -> Option<Message> {
    match event {
        Event::Keyboard(keyboard::Event::ModifiersChanged(m)) => Some(Message::Modifiers(*m)),
        Event::Keyboard(k) => KeyInput::from_event(k).map(Message::Key),
        Event::Mouse(mouse::Event::WheelScrolled { delta }) => Some(Message::Wheel(match delta {
            mouse::ScrollDelta::Lines { y, .. } => Wheel::Lines(*y),
            mouse::ScrollDelta::Pixels { y, .. } => Wheel::Pixels(*y),
        })),
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)) => match at {
            Some(at) => Some(Message::RightPressed(at)),
            None => Some(Message::PointerPressed),
        },
        Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)) => {
            Some(at.map_or(Message::PointerPressed, Message::PressedAt))
        }
        Event::Mouse(mouse::Event::ButtonPressed(_)) => Some(Message::PointerPressed),
        Event::Window(window::Event::FileHovered(_)) => Some(Message::DropHover(true)),
        Event::Window(window::Event::FilesHoveredLeft) => Some(Message::DropHover(false)),
        Event::Window(window::Event::FileDropped(path)) => Some(Message::FileDropped(path.clone())),
        Event::Window(window::Event::Moved(_)) => Some(Message::WindowChanged),
        Event::Window(window::Event::Resized(size)) => Some(Message::WindowResized(size.width)),
        Event::Window(window::Event::Focused) => Some(Message::WindowFocused),
        Event::Window(window::Event::Unfocused) => Some(Message::WindowUnfocused),
        Event::Window(window::Event::CloseRequested) => Some(Message::CloseRequested),
        Event::Window(window::Event::RedrawRequested(_)) if !first_frame_seen => Some(Message::FirstFrame),
        _ => None,
    }
}

/// `message` after `delay`, without a timer subscription. The wait runs on
/// its own short-lived thread; the debounce schedules at most one at a time.
fn after(delay: Duration, message: Message) -> Task<Message> {
    Task::future(async move {
        let (tx, rx) = iced::futures::channel::oneshot::channel();
        std::thread::spawn(move || {
            std::thread::sleep(delay);
            let _ = tx.send(());
        });
        let _ = rx.await;
        message
    })
}

/// The window icon, decoded off the UI thread after the first frame so it
/// never delays it.
fn load_icon() -> Task<Message> {
    Task::future(async { decode_icon() }).and_then(|icon| Task::done(Message::IconReady(icon)))
}

fn decode_icon() -> Option<window::Icon> {
    static PNG: &[u8] = include_bytes!("../../../../electron/build/icon.png");
    let (rgba, width, height) = tray::decode_png_rgba(PNG)?;
    window::icon::from_rgba(rgba, width, height).ok()
}

#[cfg(windows)]
fn hwnd(h: isize) -> windows::Win32::Foundation::HWND {
    windows::Win32::Foundation::HWND(h as *mut core::ffi::c_void)
}

/// The window work that needs the real HWND, run on the UI thread.
mod platform {
    use serde_json::Value;

    /// Gives the hidden window Prune's own title bar, then places it where
    /// window-state.json says (or the 3.x default, centred). Gives back the
    /// HWND and whether to show it maximized.
    #[cfg(windows)]
    pub fn prepare(w: &dyn iced::window::Window, saved: Option<&Value>, dark: bool) -> (Option<isize>, bool) {
        use crate::window_state::{resolve_window_state, win32};
        use iced::window::raw_window_handle::RawWindowHandle;

        let Ok(handle) = w.window_handle() else { return (None, false) };
        let RawWindowHandle::Win32(h) = handle.as_raw() else { return (None, false) };
        let raw = h.hwnd.get();
        let hwnd = super::hwnd(raw);
        // Screen readers: before the window is first shown, as the adapter requires.
        crate::access::attach(hwnd);
        // Before placing: the frame changes the client area, not the
        // window's outer bounds, which are what is placed.
        crate::titlebar::win32::install(hwnd);
        crate::titlebar::win32::set_dark_frame(hwnd, dark);
        let displays = win32::displays();
        let areas: Vec<_> = displays.iter().map(win32::Display::work_dip).collect();
        let resolved = resolve_window_state(saved, &areas);
        win32::place(hwnd, &resolved, &displays);
        if resolved.is_maximized {
            maximize_hidden(hwnd);
        }
        (Some(raw), resolved.is_maximized)
    }

    /// Maximizes the still-hidden window and leaves it hidden, so showing
    /// it later shows it maximized at once instead of restored first (a
    /// visible jump). Windows only maximizes a window by showing it, so it
    /// is cloaked meanwhile: DWM draws nothing of a cloaked window. The
    /// restored bounds `place` set are kept as the restore position, and
    /// winit learns the maximized state from the WM_SIZE this sends.
    #[cfg(windows)]
    fn maximize_hidden(hwnd: windows::Win32::Foundation::HWND) {
        use windows::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmSetWindowAttribute};
        use windows::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_MAXIMIZE, ShowWindow};
        use windows::core::BOOL;
        let cloak = |on: bool| {
            let v = BOOL::from(on);
            // SAFETY: `hwnd` is this process's live window; `v` outlives the call.
            unsafe { DwmSetWindowAttribute(hwnd, DWMWA_CLOAK, (&raw const v).cast(), size_of::<BOOL>() as u32) }
        };
        // Without the cloak the maximize would be seen; do not risk it.
        if cloak(true).is_err() {
            return;
        }
        // SAFETY: as above.
        unsafe {
            let _ = ShowWindow(hwnd, SW_MAXIMIZE);
            let _ = ShowWindow(hwnd, SW_HIDE);
        }
        let _ = cloak(false);
    }

    #[cfg(not(windows))]
    pub fn prepare(_: &dyn iced::window::Window, _: Option<&Value>, _: bool) -> (Option<isize>, bool) {
        (None, false)
    }
}
