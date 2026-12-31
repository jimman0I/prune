//! The Startup screen in every state worth looking at, for the rendered screens
//! and the tests, reached through the app's own messages. The entries are made
//! up; the work the messages would start is dropped.
use std::sync::Arc;

use iced::Point;
use prune_core::startup::approved;
use prune_core::startup::model::{Item, Source};
use prune_core::uninstall::elevate::Elevation;

use super::state::{Msg, Which};
use super::{Startup, add};
use crate::app::{App, Message};
use crate::modal::{Modal, ModalMsg};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shot {
    Loading,
    Failed,
    Empty,
    Listed,
    /// Nothing answers to what is written in the search.
    NoMatch,
    /// One is being switched, one could not be, one shows its whole path.
    Busy,
    /// Asked about before it is turned off.
    Careful,
    Menu,
    Export,
    Add,
    AddFailed,
}

pub const SHOTS: [Shot; 11] = [
    Shot::Loading,
    Shot::Failed,
    Shot::Empty,
    Shot::Listed,
    Shot::NoMatch,
    Shot::Busy,
    Shot::Careful,
    Shot::Menu,
    Shot::Export,
    Shot::Add,
    Shot::AddFailed,
];

impl Shot {
    pub fn name(self) -> &'static str {
        match self {
            Shot::Loading => "loading",
            Shot::Failed => "failed",
            Shot::Empty => "empty",
            Shot::Listed => "listed",
            Shot::NoMatch => "no-match",
            Shot::Busy => "busy",
            Shot::Careful => "careful",
            Shot::Menu => "menu",
            Shot::Export => "export",
            Shot::Add => "add",
            Shot::AddFailed => "add-failed",
        }
    }
}

const RUN: &str = r"SOFTWARE\Microsoft\Windows\CurrentVersion\Run";

struct Made {
    name: &'static str,
    command: &'static str,
    location: &'static str,
    machine: bool,
    source: Source,
    key: Option<String>,
    about: Option<(&'static str, &'static str)>,
    exists: Option<bool>,
    enabled: bool,
    running: bool,
}

impl Made {
    fn item(self) -> Item {
        let scope = if self.machine { "machine" } else { "user" };
        let mut item = Item {
            id: format!("{:?}:{scope}:{}:{}", self.source, self.location, self.name),
            name: self.name.into(),
            approved_name: self.name.into(),
            command: self.command.into(),
            executable: Some(self.command.trim_matches('"').into()),
            machine: self.machine,
            location: self.location.into(),
            source: self.source,
            key: Some(self.name.into()),
            registry_key: self.key,
            is_shortcut: self.command.ends_with(".lnk"),
            exists: self.exists,
            enabled: self.enabled,
            note: None,
            description: self.about.map(|(d, _)| d.into()),
            publisher: self.about.map(|(_, p)| p.into()),
            running: self.running,
        };
        item.note = approved::refusal(&item);
        item
    }
}

pub fn items() -> Vec<Item> {
    let run = |name, command, about, exists, enabled, running| Made {
        name,
        command,
        location: "Run",
        machine: false,
        source: Source::Registry,
        key: Some(format!(r"HKCU:\{RUN}")),
        about,
        exists,
        enabled,
        running,
    };
    let system = |name, command, location, source, about, enabled, running| Made {
        name,
        command,
        location,
        machine: true,
        source,
        key: None,
        about,
        exists: Some(true),
        enabled,
        running,
    };
    let there = Some(true);
    vec![
        run(
            "Old Printer Monitor",
            r#""C:\Program Files (x86)\Old Printer\monitor.exe" /tray"#,
            None,
            Some(false),
            true,
            false,
        ),
        run(
            "Cloud Drive",
            r#""C:\Users\you\AppData\Local\CloudDrive\CloudDrive.exe" /background"#,
            Some(("Cloud Drive", "Example Cloud Ltd")),
            there,
            true,
            true,
        ),
        run(
            "Game Launcher",
            r#""C:\Program Files (x86)\Launcher\launcher.exe" -silent"#,
            Some(("Launcher", "Example Games")),
            there,
            false,
            false,
        ),
        run(
            "Notes",
            r"C:\Program Files\Notes\notes.exe",
            Some(("Notes that stay on this PC, with a name that is far too long for its column", "Quiet Software")),
            there,
            true,
            false,
        ),
        run("Shell helper", "rundll32.exe shell32.dll,Control_RunDLL", None, None, true, false),
        Made {
            location: "RunOnce",
            key: Some(format!(r"HKCU:\{RUN}Once")),
            ..run(
                "Finish update",
                r"C:\Program Files\Notes\update.exe",
                Some(("Notes updater", "Quiet Software")),
                there,
                true,
                false,
            )
        },
        Made {
            machine: true,
            key: Some(format!(r"HKLM:\{RUN}")),
            ..run(
                "SecurityHealth",
                r"%windir%\system32\SecurityHealthSystray.exe",
                Some(("Windows Security notification icon", "Microsoft Corporation")),
                there,
                true,
                true,
            )
        },
        system(
            "Sound panel.lnk",
            r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\StartUp\Sound panel.lnk",
            "Startup folder",
            Source::Folder,
            Some(("Sound panel", "Example Audio")),
            true,
            false,
        ),
        system(
            "Browser updater",
            r#""C:\Program Files\Browser\updater.exe" --check"#,
            "Scheduled task",
            Source::Task,
            Some(("Browser updater", "Example Browser")),
            true,
            false,
        ),
        system(
            "Print service",
            r"C:\Program Files\Printing\service.exe",
            "Service",
            Source::Service,
            Some(("Print service", "Example Printing")),
            true,
            true,
        ),
        system(
            "Licence check",
            r"C:\Program Files\Drawing\licence.exe",
            "Service",
            Source::Service,
            Some(("Licence check", "Example Drawing")),
            false,
            false,
        ),
    ]
    .into_iter()
    .map(Made::item)
    .collect()
}

pub fn id_of(name: &str) -> String {
    items().into_iter().find(|i| i.name == name).expect("one of the made-up entries").id
}

fn send(app: &mut App, msg: Msg) {
    let _ = app.update(Message::Startup(msg));
}

fn loaded(app: &mut App, answer: Result<Vec<Item>, String>) {
    let number = app.startup().reading();
    send(app, Msg::Loaded(number, answer.map(Arc::new)));
}

pub fn show(app: &mut App, shot: Shot) {
    match shot {
        Shot::Loading => return,
        Shot::Failed => return loaded(app, Err("Access is denied.".into())),
        Shot::Empty => return loaded(app, Ok(Vec::new())),
        _ => loaded(app, Ok(items())),
    }
    let _ = app.update(Message::PressedAt(Point::new(900.0, 420.0)));
    match shot {
        Shot::NoMatch => send(app, Msg::Search("toaster".into())),
        Shot::Busy => {
            send(app, Msg::TurnOff(id_of("SecurityHealth")));
            let refused = Elevation::Failed("Windows still has this entry on after the change.".into());
            send(app, Msg::Toggled(id_of("SecurityHealth"), Err(refused)));
            send(app, Msg::Toggle(id_of("Notes")));
            send(app, Msg::Path(id_of("Cloud Drive")));
            send(app, Msg::Remove(id_of("Old Printer Monitor")));
            send(app, Msg::RemoveAll(Which::Disabled));
        }
        Shot::Careful => send(app, Msg::Toggle(id_of("SecurityHealth"))),
        Shot::Menu => send(app, Msg::Menu(id_of("Cloud Drive"))),
        Shot::Export => send(app, Msg::ExportMenu),
        Shot::Add | Shot::AddFailed => {
            send(app, Msg::Add);
            if shot == Shot::AddFailed {
                let Some(Modal::AddStartup(dialog)) = app.modal() else { return };
                let number = dialog.number;
                for msg in [
                    add::Msg::Picked(number, Ok(Some(r"C:\Program Files\Notes\notes.exe".into()))),
                    add::Msg::Machine(true),
                    add::Msg::Submit,
                    add::Msg::Added(number, Err(Elevation::Failed("An entry with that name is already there.".into()))),
                ] {
                    let _ = app.update(Message::Modal(ModalMsg::AddStartup(msg)));
                }
            }
        }
        _ => {}
    }
}

/// The screen's state with the made-up entries read.
pub fn listed() -> Startup {
    let mut s = Startup::default();
    s.opened();
    s.update(Msg::Loaded(s.reading(), Ok(Arc::new(items()))), String::new);
    s
}
