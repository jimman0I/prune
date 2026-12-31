//! How Prune is started and asked for from outside its window: at sign-in, out
//! of the way; from File Explorer's menu; from the tray (3.x `electron/main.cjs`,
//! `startMinimized.cjs`, `explorerRequests.cjs`, `trayManager.js`).
use std::time::Instant;

use iced::{Task, window};
use prune_core::open_request::{OpenRequest, StartMode};

use super::{App, Message};
use crate::screen::Screen;
use crate::tray::{self, Tray};

/// More than this many waiting, and the oldest are forgotten.
const MOST_WAITING: usize = 8;
/// What Quick Clean cleans.
const TEMP_FILES: &str = "user_temp";

impl App {
    /// The tray icon, what a launch owes the schedule, and the low-disk watcher:
    /// once, when the window is up or known to stay away.
    pub(super) fn launch_chores(&mut self) -> Task<Message> {
        if std::mem::replace(&mut self.chores_done, true) {
            return Task::none();
        }
        self.tray = Tray::create(&tray::tooltip_now(self.settings.size_units));
        self.tray_present = self.tray.is_some();
        // Here, so a start straight to the tray gets the chosen icon too.
        self.follow_icon();
        if let Some(path) = &self.settings_path {
            crate::low_disk_watch::start(path.clone(), self.in_front.clone(), tray::ask_to_open);
            crate::watch_run::start(path.clone(), tray::ask_to_open);
        }
        self.update_button.installed = prune_core::update_install::this_copy_is_installed();
        Task::batch([self.start_schedule(), self.check_for_update()])
    }

    /// A start at sign-in: in the tray, or minimized when closing does not hide
    /// Prune there. A window in neither could not be brought back, so without a
    /// tray icon it is minimized as well.
    pub(super) fn start_out_of_the_way(&mut self, id: window::Id) -> Task<Message> {
        let chores = self.launch_chores();
        self.window_away_at(Instant::now());
        self.hidden_to_tray = self.start == StartMode::Tray && self.tray_present;
        if self.hidden_to_tray {
            return chores;
        }
        let minimized = window::minimize(id, true).chain(window::set_mode(id, window::Mode::Windowed));
        Task::batch([minimized, chores])
    }

    /// Whether this is the window being used now.
    pub fn is_in_front(&self) -> bool {
        self.shown && !self.hidden_to_tray && self.away_since.is_none()
    }

    /// Keeps what File Explorer asks for until it can be shown.
    pub(super) fn ask(&mut self, request: Option<OpenRequest>) {
        self.requests.extend(request);
        while self.requests.len() > MOST_WAITING {
            self.requests.pop_front();
        }
    }

    /// The request to show now, if one can be. It never takes the place of a
    /// dialog somebody is in the middle of, and a program is looked up in the
    /// list, which has to be there.
    pub(super) fn next_request(&mut self) -> Option<OpenRequest> {
        use crate::modal::Modal;
        let next = self.requests.front()?;
        let free = match (&self.modal, next) {
            (None, _) => true,
            (Some(Modal::Shred(shred)), OpenRequest::Shred(_)) => !shred.busy(),
            (Some(open), _) => open.closes_beside(),
        };
        let listed = self.applications.list_arrived() || matches!(next, OpenRequest::Shred(_));
        if !self.shown || !free {
            return None;
        }
        if listed {
            return self.requests.pop_front();
        }
        if self.applications.load_running() {
            return None;
        }
        if self.screen == Screen::Applications {
            // The list could not be read, and the screen says so.
            self.requests.pop_front();
            return None;
        }
        // Opening the screen reads the list; the request waits for it.
        Some(next.clone())
    }

    /// Shows the dialog it asks for. Nothing is shredded or uninstalled without
    /// that dialog's own questions.
    pub(super) fn show_request(&mut self, request: OpenRequest) -> Task<Message> {
        match request {
            OpenRequest::Shred(path) => Task::batch([self.go(Screen::DeepClean), self.open_shred(vec![path])]),
            OpenRequest::Find(_) if !self.applications.list_arrived() => self.go(Screen::Applications),
            OpenRequest::Find(path) => Task::batch([self.go(Screen::Applications), self.open_find(&path)]),
        }
    }

    /// Cleans the temporary files with nothing to see, as 3.x does. What is
    /// freed is added to the total.
    pub(super) fn quick_clean(&mut self) -> Task<Message> {
        if self.settings_path.is_none() {
            return Task::none();
        }
        let guards = prune_core::clean::guards::CleanGuards::from_settings(&self.settings, None);
        crate::modal::worker(move |_| {
            prune_core::clean::jobs::start_clean(vec![TEMP_FILES.into()], guards, |_| {}).join();
        })
    }
}
