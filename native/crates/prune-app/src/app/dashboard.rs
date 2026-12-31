//! The Dashboard in the app: its messages and the work it asks for.
use std::time::Duration;

use iced::Task;
use prune_core::i18n::Catalog;
use prune_core::windows_tools;

use super::{App, Message, after, unix_ms};
use crate::access::{Laid, lay};
use crate::dashboard::state::Want;
use crate::dashboard::tools::{self, Tools};
use crate::dashboard::words::Data;
use crate::dashboard::{Dashboard, Effect, Msg, access, effects};
use crate::deep_clean;
use crate::deep_clean::state::saved_mode;
use crate::disk_map::effects::answered;
use crate::modal::{Modal, ModalMsg, PANICKED};
use crate::screen::Screen;
use crate::startup::picks;
use crate::toast::{NewToast, Tone};
use prune_core::interface;
use prune_core::programs::model::Source;
use prune_core::uninstall::elevate::Elevation;

/// How often what is on the page is looked at again.
const MINUTE: Duration = Duration::from_secs(60);
/// The rules are read once the window has settled (3.x `arm`).
const ARM: Duration = Duration::from_millis(1200);

impl App {
    pub fn dashboard(&self) -> &Dashboard {
        &self.dashboard
    }

    pub(super) fn dashboard_data(&self) -> Data<'_> {
        Data {
            cards: crate::layout::arranged(&self.settings, Screen::Dashboard, crate::layout::Part::Cards),
            programs: self.applications.programs(),
            measured: self.applications.sizes_settled(),
            clean: &self.deep_clean,
            mode: saved_mode(&self.settings),
            now_ms: unix_ms(),
            waiting: match interface::mode(&self.settings) {
                prune_core::interface::Mode::Simple => picks::lines(self.startup.list()).len(),
                prune_core::interface::Mode::Full => 0,
            },
        }
    }

    pub(super) fn dashboard_access(&self) -> Laid<Message> {
        let items = access::page(&self.dashboard, &self.dashboard_data(), &self.disk_map_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::Dashboard)).collect(), self.screen.key())
    }

    /// The first screen reads what it shows once its first frame is there. Not
    /// for a window that saves nothing (the renders, the tests).
    pub(super) fn start_screen(&mut self) -> Task<Message> {
        if self.settings_path.is_none() {
            return Task::none();
        }
        self.opened(self.screen)
    }

    pub(super) fn dashboard_opened(&mut self) -> Task<Message> {
        let programs = self.applications.preload().map(Message::Applications);
        let effects = self.dashboard.opened();
        let read = self.dashboard_effects(effects);
        let startup = self.startup_for_dashboard();
        Task::batch([read, programs, startup, after(ARM, Message::ReadRules)])
    }

    /// Deep Clean's rules and what it remembers of its last scan.
    pub(super) fn read_rules(&mut self) -> Task<Message> {
        let effects = self.deep_clean.preload();
        Task::batch(effects.into_iter().map(|e| self.deep_clean_effect(e)).collect::<Vec<_>>())
    }

    pub(super) fn dashboard_update(&mut self, msg: Msg) -> Task<Message> {
        // In the tray nobody looks: the clock runs on, and nothing is read.
        if msg == Msg::Tick && self.hidden_to_tray {
            return after(MINUTE, Message::Dashboard(Msg::Tick));
        }
        let effects = self.dashboard.update(msg, &self.deep_clean, unix_ms());
        self.dashboard_effects(effects)
    }

    /// Deep Clean's state has changed, and `cleaning` was on before it did.
    pub(super) fn dashboard_follows(&mut self, was_cleaning: bool) -> Task<Message> {
        self.dashboard.cleaner_changed(&self.deep_clean);
        if was_cleaning && !self.deep_clean.cleaning && self.screen == Screen::Dashboard {
            return self.dashboard_effects(vec![Effect::Look]);
        }
        Task::none()
    }

    fn dashboard_effects(&mut self, effects: Vec<Effect>) -> Task<Message> {
        Task::batch(effects.into_iter().map(|e| self.dashboard_effect(e)).collect::<Vec<_>>())
    }

    fn dashboard_effect(&mut self, effect: Effect) -> Task<Message> {
        match effect {
            Effect::Look => effects::look(&self.settings, unix_ms()).map(Message::Dashboard),
            Effect::Wait => after(MINUTE, Message::Dashboard(Msg::Tick)),
            Effect::ReadHealth => effects::read_health().map(Message::Dashboard),
            Effect::ReadWear => effects::read_wear().map(Message::Dashboard),
            Effect::Clean(msg) => self.deep_clean_update(msg),
            Effect::Go(screen) => self.go(screen),
            Effect::Map(letter) => {
                let opened = self.go(crate::screen::Screen::DiskMap);
                // Where Disk Map is already on that drive, the folder stays.
                if self.disk_map.letter() == Some(letter) {
                    return opened;
                }
                Task::batch([opened, self.disk_map_update(crate::disk_map::Msg::Drive(letter))])
            }
            Effect::ReviewStartup => {
                self.open_picks();
                Task::none()
            }
            Effect::Do(want) => {
                self.first_step = Some(want);
                self.go(want.screen())
            }
            Effect::Uninstall(id) => self.uninstall_from_dashboard(&id),
            Effect::OpenHistory => self.open_kept(crate::quarantine::Tab::History),
            Effect::OpenTools => {
                let number = self.generation();
                self.modal = Some(Modal::Tools(Box::new(Tools::new(number))));
                answered(
                    move || tools::Msg::Listed(number, Ok(windows_tools::list())),
                    move || tools::Msg::Listed(number, Err(PANICKED.into())),
                )
                .map(|m| Message::Modal(ModalMsg::Tools(m)))
            }
        }
    }

    /// The same question the program's own row in Applications asks.
    fn uninstall_from_dashboard(&mut self, id: &str) -> Task<Message> {
        let program = self.applications.programs().iter().find(|p| p.id == id);
        match program.map(|p| (p.source, p.non_removable)) {
            Some((Source::Registry, _)) => self.open_uninstall(id),
            Some((Source::Store, Some(false) | None) | (Source::Update | Source::Chocolatey, _)) => {
                self.open_source(id)
            }
            // Windows' own, or nothing to run: Applications says what can be done.
            _ => self.go(crate::screen::Screen::Applications),
        }
    }

    /// Does what a Dashboard button came for, once its screen can.
    pub(super) fn take_first_step(&mut self) -> Task<Message> {
        let Some(want) = self.first_step else { return Task::none() };
        if self.screen != want.screen() {
            self.first_step = None;
            return Task::none();
        }
        match want {
            Want::Uninstall => {
                self.first_step = None;
                Task::none()
            }
            Want::FreeSpace if self.deep_clean.groups.is_some() => {
                self.first_step = None;
                let ticked = self.deep_clean_update(deep_clean::Msg::SelectRecommended);
                Task::batch([ticked, self.deep_clean_update(deep_clean::Msg::Preview)])
            }
            Want::StartFaster if self.startup.items.is_some() => {
                self.first_step = None;
                self.open_picks();
                Task::none()
            }
            Want::SeeSpace if self.disk_map.drives.is_some() => {
                self.first_step = None;
                let map = &self.disk_map;
                let read = map.letter().is_some_and(|l| map.has_fast(l));
                if read || map.scanning.is_some() || map.walking().is_some() {
                    return Task::none();
                }
                // The fast scan asks Windows for administrator, as its own button does.
                let quick = map.drive().is_some_and(|d| d.ntfs);
                let msg = if quick { crate::disk_map::Msg::Fast } else { crate::disk_map::Msg::Crawl };
                self.disk_map_update(msg)
            }
            _ => Task::none(),
        }
    }

    pub(super) fn tools_effect(&mut self, effect: tools::Effect) -> Task<Message> {
        match effect {
            tools::Effect::Start(number, id) => answered(
                move || tools::Msg::Started(number, id, windows_tools::start(id)),
                move || tools::Msg::Started(number, id, Err(Elevation::Failed(PANICKED.into()))),
            )
            .map(|m| Message::Modal(ModalMsg::Tools(m))),
            tools::Effect::Flushed => {
                let words = Catalog::t(&self.catalog, "windowsToolsV1.flushed", &[]);
                self.toast(NewToast { tone: Tone::Success, ..NewToast::new(words) })
            }
            tools::Effect::Close => self.close_modal(false),
        }
    }
}
