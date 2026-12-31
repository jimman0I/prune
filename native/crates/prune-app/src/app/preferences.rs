//! Settings in the app: each setting goes into the file, and to whatever part of
//! Prune goes by it.
use std::time::Duration;

use iced::Task;
use iced::widget::operation;
use prune_core::settings::effective_theme;
use serde_json::Value;

use super::{App, Message, after, unix_ms};
use crate::access::{Laid, lay};
use crate::settings::state::is_true;
use crate::settings::tabs::Ctx;
use crate::settings::{Effect, Msg, SettingsPage, access, effects, page};

/// 3.x's `refetchInterval` for the schedule.
const AGAIN: Duration = Duration::from_secs(30);

impl App {
    pub fn settings_page(&self) -> &SettingsPage {
        &self.settings_page
    }

    pub fn settings_ctx(&self) -> Ctx<'_> {
        Ctx {
            app: self.disk_map_ctx(),
            settings: &self.settings,
            language: &self.settings.language,
            now_ms: unix_ms(),
            taskbar_light: self.taskbar_light,
        }
    }

    pub(super) fn settings_view(&self) -> iced::Element<'_, Message> {
        page::view(&self.settings_page, self.settings_ctx()).map(Message::Settings)
    }

    pub(super) fn settings_access(&self) -> Laid<Message> {
        let items = access::page(&self.settings_page, &self.settings_ctx());
        lay(items.into_iter().map(|i| i.map(&Message::Settings)).collect(), self.screen.key())
    }

    pub(super) fn settings_opened(&mut self) -> Task<Message> {
        let effects = self.settings_page.opened(&self.settings);
        self.settings_effects(effects)
    }

    pub(super) fn settings_update(&mut self, msg: Msg) -> Task<Message> {
        if matches!(msg, Msg::Type(..)) {
            self.typing = true;
        }
        let checked = matches!(msg, Msg::Checked(_));
        let mode = self.mode();
        let effects = self.settings_page.update(msg, &self.settings);
        let work = self.settings_effects(effects);
        if self.mode() != mode {
            self.anchor_mark();
        }
        if checked { Task::batch([work, self.follow_update()]) } else { work }
    }

    fn settings_effects(&mut self, effects: Vec<Effect>) -> Task<Message> {
        Task::batch(effects.into_iter().map(|e| self.settings_effect(e)).collect::<Vec<_>>())
    }

    fn settings_effect(&mut self, effect: Effect) -> Task<Message> {
        let automation = |app: &App| app.settings.rest.get("automation").cloned().unwrap_or(Value::Null);
        let language = |app: &App| app.settings.language.clone();
        let work = match effect {
            Effect::Set(key, value) => {
                self.settings.set_rest(key, value);
                if matches!(key, crate::bar::ORDER_KEY | crate::bar::HIDDEN_KEY) || key.starts_with("module") {
                    self.anchor_mark();
                }
                if matches!(key, crate::appicon::KEY | prune_core::accent::KEY) {
                    self.follow_icon();
                }
                if key == crate::density::KEY {
                    crate::density::follow(&self.settings);
                }
                if key == "lowPowerMode" {
                    self.follow_low_power();
                }
                let saved = self.save_settings();
                if matches!(key, "updateCheck" | "autoInstallUpdates") {
                    return Task::batch([saved, self.follow_update()]);
                }
                return saved;
            }
            Effect::Theme(theme) => {
                self.settings.theme = theme;
                self.settings.theme_synced = true;
                self.theme = effective_theme(&self.settings);
                self.recheck_os_theme();
                return self.save_settings();
            }
            Effect::Language(code) => {
                if self.settings.language == code {
                    return Task::none();
                }
                self.settings.language = code.to_owned();
                self.catalog = prune_core::i18n::Catalog::load(code);
                let menu = effects::translate_menu(code.to_owned()).map(Message::Settings);
                return Task::batch([self.save_settings(), menu]);
            }
            Effect::Units(units) => {
                self.settings.size_units = units;
                self.applications.units = units;
                return self.save_settings();
            }
            Effect::Tray(on) => {
                self.settings.minimize_to_tray = on;
                self.set_minimize_to_tray(on);
                return self.save_settings();
            }
            Effect::Automation(value) => return self.set_automation(value),
            Effect::ToTop => {
                return operation::scroll_to(page::PAGE_ID, operation::AbsoluteOffset { x: None, y: Some(0.0) });
            }
            Effect::RulesChanged => return after(Duration::from_millis(200), Message::ReadRules),
            Effect::TickLater(turn) => return after(AGAIN, Message::Settings(Msg::Tick(turn))),
            Effect::RestartAdmin => {
                use prune_core::relaunch::{RestartOutcome, restart_elevated};
                let answer = |o| Message::Settings(Msg::Restarted(o));
                return crate::modal::worker_or(
                    move |send| send(answer(restart_elevated(std::process::id()))),
                    Some(answer(RestartOutcome::Failed(crate::modal::PANICKED.into()))),
                );
            }
            Effect::Quit => {
                // The elevated copy is starting and waits for this process to end.
                crate::update_button::install_on_quit(None);
                self.save_window_state();
                return iced::exit();
            }
            Effect::WhatsNew => {
                self.open_whats_new(false);
                return Task::none();
            }
            Effect::ReportBug => return self.open_bug_report(),
            Effect::ReadSignIn => effects::read_sign_in(),
            Effect::SetSignIn { enabled, minimized } => effects::set_sign_in(enabled, minimized),
            Effect::ReadMenu => effects::read_menu(language(self)),
            Effect::SetMenu(on) => effects::set_menu(on, language(self)),
            Effect::ReadAdmin => effects::read_admin(),
            Effect::SetAdmin(on) => effects::set_admin(on),
            Effect::ReadTask => effects::read_task(automation(self)),
            Effect::SetTask(on) => effects::set_task(on, automation(self)),
            Effect::ReadRan => effects::read_ran(),
            Effect::ReadScans => effects::read_scans(),
            Effect::DeleteScans => effects::delete_scans(),
            Effect::CheckUpdate => effects::check_update(),
            Effect::OpenDownload(found) => effects::open_download(found),
            Effect::ReadCleaners => effects::read_cleaners(),
            Effect::PickCleaner => effects::pick_cleaner(),
            Effect::RemoveCleaner(id) => effects::remove_cleaner(id),
            Effect::ScanCookies => effects::scan_cookies(),
            Effect::RunTest => effects::run_test(),
        };
        work.map(Message::Settings)
    }

    /// The daily check, for the button: at the start and when Prune is come back to.
    pub(super) fn check_for_update(&mut self) -> Task<Message> {
        if self.settings_path.is_none() {
            return Task::none();
        }
        let effects = self.settings_page.look_again(&self.settings);
        self.settings_effects(effects.into_iter().collect())
    }

    /// Low power mode stills what moves, as Windows' own setting does.
    fn follow_low_power(&mut self) {
        crate::motion::set_low_power(is_true(&self.settings, "lowPowerMode"));
        self.reduced_motion = crate::motion::reduced_motion();
        self.toasts.set_reduced_motion(self.reduced_motion);
    }
}
