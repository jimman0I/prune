//! The Disk Map in the app: its messages, its keys and the work it asks for.
use iced::Task;
use iced::widget::operation;
use prune_core::data_dirs::disk_ui_file;

use super::{App, KeyInput, Message, after, unix_ms};
use crate::access::{Item, Laid, lay};
use crate::applications::RowMove;
use crate::disk_map::dialogs::{self, Dialog, Saved};
use crate::disk_map::state::{SETTLE_MS, Said, View};
use crate::disk_map::table::Shape;
use crate::disk_map::{Ctx, DiskMap, Effect, Env, Msg, access, effects, map, page, table};
use crate::modal::{Modal, ModalMsg};
use crate::toast::{NewToast, ToastAction};
use std::time::Duration;

/// How wide the map is drawn for a picture of it.
const PICTURE_WIDTH: f32 = 1200.0;

fn arrow(key: &str) -> Option<RowMove> {
    Some(match key {
        "ArrowUp" => RowMove::Up,
        "ArrowDown" => RowMove::Down,
        "Home" => RowMove::Home,
        "End" => RowMove::End,
        _ => return None,
    })
}

fn dialog(msg: dialogs::Msg) -> Message {
    Message::Modal(ModalMsg::Disk(msg))
}

impl App {
    pub fn disk_map(&self) -> &DiskMap {
        &self.disk_map
    }

    /// How Edit layout has the page.
    pub(super) fn disk_shape(&self) -> Shape {
        Shape::of(&self.settings)
    }

    pub(super) fn disk_map_ctx(&self) -> Ctx<'_> {
        Ctx {
            catalog: &self.catalog,
            palette: self.palette(),
            units: self.applications.units,
            elevated: self.elevated,
            folded: self.folded(),
        }
    }

    pub(super) fn disk_map_access(&self) -> (Option<String>, Laid<Message>) {
        let ctx = self.disk_map_ctx();
        let map = |items: Vec<Item<Msg>>| items.into_iter().map(|i| i.map(&Message::DiskMap)).collect();
        if let (Some(menu), Some(items)) = (&self.disk_map.menu, access::menu(&self.disk_map, &ctx)) {
            let name = menu.subject.name.clone();
            let laid = lay(map(items), &name);
            return (Some(name), laid);
        }
        (None, lay(map(access::page(&self.disk_map, &ctx, self.disk_shape())), self.screen.key()))
    }

    pub(super) fn disk_map_opened(&mut self) -> Task<Message> {
        let effects = self.disk_map.opened();
        self.disk_map_effects(effects)
    }

    pub(super) fn disk_map_update(&mut self, msg: Msg) -> Task<Message> {
        if let Msg::Search(_) = &msg {
            self.typing = true;
        }
        let env =
            Env { settings: &self.settings, catalog: self.catalog, units: self.applications.units, now_ms: unix_ms() };
        let effects = self.disk_map.update(msg, &env);
        self.disk_map_effects(effects)
    }

    fn disk_map_effects(&mut self, effects: Vec<Effect>) -> Task<Message> {
        Task::batch(effects.into_iter().map(|e| self.disk_map_effect(e)).collect::<Vec<_>>())
    }

    /// The Disk Map's own keys; `None` for one that is not. An open menu has
    /// the keyboard to itself.
    pub(super) fn disk_map_key(&mut self, k: &KeyInput) -> Option<Task<Message>> {
        let plain = !(k.ctrl || k.alt || k.meta);
        if self.disk_map.menu.is_some() {
            let msg = match k.key.as_str() {
                "Escape" | "Tab" => Msg::CloseMenu,
                "Enter" => Msg::MenuEnter,
                key => Msg::MenuKey(arrow(key)?),
            };
            return Some(self.disk_map_update(msg));
        }
        if self.typing {
            // The first Escape clears the search and stays in it.
            if k.key == "Escape" && !self.disk_map.search.is_empty() {
                let cleared = self.disk_map_update(Msg::Search(String::new()));
                return Some(Task::batch([cleared, operation::focus(page::SEARCH_ID)]));
            }
            return None;
        }
        if !plain {
            return None;
        }
        let msg = match k.key.as_str() {
            "Enter" if self.focus.is_none() && self.disk_map.selected.is_some() => Msg::Enter,
            "Backspace" if self.disk_map.shown().is_some() => Msg::Up,
            "Escape" if self.disk_map.selected.is_some() => Msg::Select(None),
            "ContextMenu" => Msg::Menu(self.disk_map.selected.clone()?),
            "F10" if k.shift => Msg::Menu(self.disk_map.selected.clone()?),
            key => {
                let to = arrow(key)?;
                self.focus = None;
                self.sync_rail();
                Msg::Move(to)
            }
        };
        Some(self.disk_map_update(msg))
    }

    fn disk_map_effect(&mut self, effect: Effect) -> Task<Message> {
        match effect {
            Effect::LoadDrives => effects::drives().map(Message::DiskMap),
            Effect::LoadMemory => self.load_disk_memory(),
            Effect::LoadLast(letter) => effects::last(letter).map(Message::DiskMap),
            Effect::LoadGrowth(letter) => effects::grown(letter).map(Message::DiskMap),
            Effect::StartWalk { number, path, cancel } => {
                effects::walk(number, path, cancel, &self.settings).map(Message::DiskMap)
            }
            Effect::StartFast { number, letters } => {
                effects::fast(number, letters, &self.settings).map(Message::DiskMap)
            }
            Effect::SecondLater(number) => after(Duration::from_secs(1), Message::DiskMap(Msg::Second(number))),
            Effect::SettleLater(number) => {
                after(Duration::from_millis(SETTLE_MS), Message::DiskMap(Msg::Settled(number)))
            }
            Effect::CountFiles { number, tree, root, path, search } => {
                effects::count(number, tree, root, path, search).map(Message::DiskMap)
            }
            Effect::LoadIcons(extensions) => effects::icons(extensions).map(Message::DiskMap),
            Effect::SaveAuto { letter, tree, source, capacity, label } => {
                effects::save_auto(letter, tree, source, capacity, label).map(Message::DiskMap)
            }
            // The file is written from what the screen knows now.
            Effect::Remember(_) => self.save_disk_memory(),
            Effect::Exclude { folders, path } => {
                self.settings.set_rest("excludeFolders", folders.into());
                self.save_settings().then(move |saved| {
                    let said = match &saved {
                        Message::Settings(crate::settings::Msg::Saved(error)) => {
                            Task::done(Message::DiskMap(Msg::Excluded(path.clone(), error.is_none())))
                        }
                        _ => Task::none(),
                    };
                    Task::batch([Task::done(saved), said])
                })
            }
            Effect::Set(key, value) => {
                self.settings.set_rest(key, value);
                self.save_settings()
            }
            Effect::Reveal(subject) => crate::modal::worker(move |send| {
                if let Err(why) = prune_core::programs::hunter::reveal_in_explorer(&subject.path) {
                    send(Message::RevealFailed(why));
                }
            }),
            Effect::Copy(path) => iced::clipboard::write(path),
            Effect::Properties(subject) => self.open_disk_dialog(Dialog::Properties(*subject)),
            Effect::AskToMove(subject) => self.open_disk_dialog(Dialog::Move(subject)),
            Effect::ReviewTicks(list, why) => self.open_disk_dialog(Dialog::Ticked(list, why)),
            Effect::MoveMany(list) => effects::move_many(list).map(Message::DiskMap),
            Effect::MoveIt(subject) => effects::move_it(subject).map(Message::DiskMap),
            Effect::OpenSavedScans(current) => {
                let number = self.generation();
                let opened = self.open_disk_dialog(Dialog::Saved(Saved::new(number, current, unix_ms())));
                Task::batch([opened, effects::list_saved(number).map(dialog)])
            }
            Effect::ExportCsv { name, text } => effects::export_csv(name, text).map(Message::DiskMap),
            Effect::ExportPng { name } => {
                let cells = map::cells(&self.disk_map, &self.catalog);
                effects::export_png(name, cells, PICTURE_WIDTH, self.palette(), self.dark).map(Message::DiskMap)
            }
            Effect::ScrollTable(y) => {
                operation::scroll_to(table::TABLE_ID, operation::AbsoluteOffset { x: None, y: Some(y) })
            }
            Effect::IntoView { top, height } => {
                let inside = if self.disk_map.view == View::Files { table::FILES_ID } else { table::TABLE_ID };
                crate::into_view::show(page::PAGE_ID, inside, top, height)
            }
            Effect::Say(said) => self.disk_map_says(said),
            Effect::RestartAdmin => {
                use prune_core::relaunch::{RestartOutcome, restart_elevated};
                let answer = |o| Message::DiskMap(Msg::Restarted(o));
                crate::modal::worker_or(
                    move |send| send(answer(restart_elevated(std::process::id()))),
                    Some(answer(RestartOutcome::Failed(crate::modal::PANICKED.into()))),
                )
            }
            Effect::Quit => {
                // The elevated copy is starting and waits for this process to end.
                crate::update_button::install_on_quit(None);
                self.save_window_state();
                iced::exit()
            }
        }
    }

    /// Read once: from then on what is in memory is the newer.
    pub(super) fn load_disk_memory(&mut self) -> Task<Message> {
        if std::mem::replace(&mut self.disk_memory_asked, true) {
            return Task::none();
        }
        effects::memory().map(Message::DiskMap)
    }

    pub(super) fn save_disk_memory(&mut self) -> Task<Message> {
        let memory = self.disk_map.memory.clone();
        let save = self.disk_saver.save(move || {
            let _ = memory.save(&disk_ui_file());
        });
        crate::modal::worker(move |_| save())
    }

    fn open_disk_dialog(&mut self, dialog: Dialog) -> Task<Message> {
        self.modal = Some(Modal::Disk(Box::new(dialog)));
        Task::none()
    }

    fn disk_map_says(&mut self, said: Said) -> Task<Message> {
        let label = self.catalog.t("dashboardQolV3.undo.action", &[]);
        let action = (!said.undo.is_empty()).then_some((label, ToastAction::Undo(said.undo)));
        self.toast(NewToast { tone: said.tone, detail: said.detail, action, ..NewToast::new(said.words) })
    }

    pub(super) fn disk_dialog_effect(&mut self, effect: dialogs::Effect) -> Task<Message> {
        use dialogs::Effect;
        match effect {
            Effect::Close => self.close_modal(false),
            Effect::Move(subject) => self.disk_map_update(Msg::MoveIt(subject)),
            Effect::Untick(path) => self.disk_map_update(Msg::Untick(path)),
            Effect::MoveTicked => self.disk_map_update(Msg::MoveTicked),
            Effect::Save { number, current, name } => {
                let kept = effects::keep(number, current, name).map(dialog);
                // The list shows it once it is written.
                kept.chain(effects::list_saved(number).map(dialog))
            }
            Effect::Delete { number, id } => effects::delete_saved(number, id).map(dialog),
            Effect::Compare { number, ids } => effects::compare_saved(number, ids).map(dialog),
            Effect::Open { number, id } => effects::open_saved(number, id).map(dialog),
            Effect::Show(found) => self.disk_map_update(Msg::ShowSaved(found)),
            Effect::Say(said) => self.disk_map_says(said),
        }
    }
}
