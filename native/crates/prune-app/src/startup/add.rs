//! Adding an entry (3.x `AddStartupDialog.jsx`).
use iced::widget::{button, column, container, row, text_input};
use iced::{Alignment, Background, Border, Element, Length, font};
use prune_core::startup::change::Kind;
use prune_core::uninstall::elevate::Elevation;

use crate::applications::widgets::{ghost, mono_label, plain};
use crate::deep_clean::parts::{hairline, scroll, sheet};
use crate::screen::{geist, mono};
use crate::theme::Palette;
use crate::uninstall::view::{Ctx, label, primary};

pub const NAME_ID: &str = "startup-add-name";
const WIDTH: f32 = 560.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Name(String),
    Command(String),
    Browse,
    Picked(u64, Result<Option<String>, String>),
    Machine(bool),
    Kind(Kind),
    Submit,
    Added(u64, Result<(), Elevation>),
    Close,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    Browse(u64),
    Add {
        number: u64,
        name: String,
        command: String,
        machine: bool,
        kind: Kind,
    },
    /// It is in the list now.
    Added(String),
    Close,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Add {
    /// This opening of the dialog: an answer to an earlier one is not for it.
    pub number: u64,
    pub name: String,
    pub command: String,
    pub machine: bool,
    pub kind: Kind,
    pub busy: bool,
    pub picking: bool,
    pub error: Option<String>,
}

impl Add {
    pub fn new(number: u64) -> Add {
        Add {
            number,
            name: String::new(),
            command: String::new(),
            machine: false,
            kind: Kind::Run,
            busy: false,
            picking: false,
            error: None,
        }
    }

    pub fn ready(&self) -> bool {
        !self.busy && !self.name.trim().is_empty() && !self.command.trim().is_empty()
    }

    pub fn update(&mut self, msg: Msg) -> Option<Effect> {
        match msg {
            Msg::Name(name) if !self.busy => self.name = name,
            Msg::Command(command) if !self.busy => self.command = command,
            Msg::Machine(machine) if !self.busy => self.machine = machine,
            Msg::Kind(kind) if !self.busy => self.kind = kind,
            Msg::Browse if !self.busy && !self.picking => {
                (self.picking, self.error) = (true, None);
                return Some(Effect::Browse(self.number));
            }
            Msg::Picked(number, answer) if number == self.number => {
                self.picking = false;
                match answer {
                    Ok(Some(path)) => self.picked(&path),
                    Ok(None) => {}
                    Err(why) => self.error = Some(why),
                }
            }
            Msg::Submit if self.ready() => {
                (self.busy, self.error) = (true, None);
                return Some(Effect::Add {
                    number: self.number,
                    name: self.name.trim().to_owned(),
                    command: self.command.trim().to_owned(),
                    machine: self.machine,
                    kind: self.kind,
                });
            }
            Msg::Added(number, answer) if number == self.number => {
                self.busy = false;
                match answer {
                    Ok(()) => return Some(Effect::Added(self.name.trim().to_owned())),
                    Err(Elevation::Failed(why)) => self.error = Some(why),
                    Err(Elevation::Cancelled) => {}
                }
            }
            Msg::Close if !self.busy => return Some(Effect::Close),
            _ => {}
        }
        None
    }

    fn picked(&mut self, path: &str) {
        self.command = if path.contains(char::is_whitespace) { format!("\"{path}\"") } else { path.to_owned() };
        if self.name.trim().is_empty() {
            let file = path.rsplit(['\\', '/']).next().unwrap_or(path);
            let stem = file
                .rsplit_once('.')
                .filter(|(_, end)| ["exe", "bat", "cmd"].iter().any(|e| end.eq_ignore_ascii_case(e)));
            self.name = stem.map_or(file, |(stem, _)| stem).to_owned();
        }
    }
}

pub const SCOPES: [(bool, &str); 2] = [(false, "startup.add.user"), (true, "startup.add.machine")];
pub const KINDS: [(Kind, &str); 3] =
    [(Kind::Run, "startup.add.run"), (Kind::RunOnce, "startup.add.runOnce"), (Kind::Folder, "startup.add.folder")];

fn field<'a>(
    value: &str,
    written: Option<fn(String) -> Msg>,
    monospace: bool,
    p: &'static Palette,
) -> text_input::TextInput<'a, Msg> {
    text_input("", value)
        .on_input_maybe(written)
        .on_submit(Msg::Submit)
        .padding([10.0, 14.0])
        .size(13)
        .font(if monospace { mono(font::Weight::Normal) } else { geist(font::Weight::Normal) })
        .style(move |_, status| {
            let focused = matches!(status, text_input::Status::Focused { .. });
            text_input::Style {
                background: Background::Color(p.bg_panel),
                border: Border {
                    color: if focused { p.accent_primary } else { p.border_subtle },
                    width: 1.0,
                    radius: 12.0.into(),
                },
                icon: p.text_muted,
                placeholder: p.text_muted,
                value: p.text_primary,
                selection: p.accent_primary_soft,
            }
        })
}

/// One of a few, in a tray.
fn segmented<'a>(choices: Vec<(bool, String, Option<Msg>)>, p: &'static Palette) -> Element<'a, Msg> {
    let pills = choices.into_iter().map(|(on, word, press)| {
        let ink = if on { p.text_primary } else { p.text_muted };
        let ink = if press.is_some() { ink } else { ink.scale_alpha(0.5) };
        button(plain(word, 12.5).color(ink).font(geist(font::Weight::Medium)))
            .padding([6.0, 12.0])
            .on_press_maybe(press)
            .style(move |_, status| button::Style {
                background: (on || matches!(status, button::Status::Hovered))
                    .then_some(Background::Color(p.surface_hover)),
                border: Border { radius: 8.0.into(), ..Border::default() },
                ..button::Style::default()
            })
            .into()
    });
    container(row(pills).spacing(4).wrap().vertical_spacing(4))
        .padding(5)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.bg_panel)),
            border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .into()
}

pub fn view<'a>(d: &'a Add, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(key, &[]);
    let free = !d.busy;
    let over = |key: &str| mono_label(t(key), 11.0, p.text_muted);
    let title = plain(t("startup.add.title"), 15.0).color(p.text_primary).font(geist(font::Weight::Semibold));
    let cancel = ghost(t("startup.add.cancel"), 12.0, true, free.then_some(Msg::Close), p);
    let head = row![container(title).width(Length::Fill), cancel].spacing(16).align_y(Alignment::Center);
    let browse = (free && !d.picking).then_some(Msg::Browse);
    let command = row![
        field(&d.command, free.then_some(Msg::Command as fn(String) -> Msg), true, p),
        ghost(t("startup.add.browse"), 12.5, true, browse, p),
    ]
    .spacing(8)
    .align_y(Alignment::Center);
    let scopes = SCOPES.map(|(machine, key)| (d.machine == machine, t(key), free.then_some(Msg::Machine(machine))));
    let kinds = KINDS.map(|(kind, key)| (d.kind == kind, t(key), free.then_some(Msg::Kind(kind))));
    let mut body = column![
        column![
            over("startup.add.name"),
            field(&d.name, free.then_some(Msg::Name as fn(String) -> Msg), false, p).id(NAME_ID)
        ]
        .spacing(6),
        column![over("startup.add.command"), command, label(t("startup.add.commandHint"), 12.0, p.text_muted)]
            .spacing(6),
        column![over("startup.add.scope"), segmented(scopes.to_vec(), p)].spacing(6),
        column![over("startup.add.kind"), segmented(kinds.to_vec(), p)].spacing(6),
    ]
    .spacing(20);
    if let Some(error) = &d.error {
        body = body.push(label(error.clone(), 12.5, p.danger_ink));
    }
    let word = t(if d.busy { "startup.add.adding" } else { "startup.add.confirm" });
    let mut last = row![primary(word, d.ready().then_some(Msg::Submit), p)].spacing(12).align_y(Alignment::Center);
    if d.machine {
        last = last.push(label(t("startup.add.machineNote"), 12.0, p.text_muted));
    }
    let body = container(body.push(last)).padding([20.0, 24.0]);
    let all = column![container(head).padding([20.0, 24.0]), hairline(p.border_subtle), scroll(body, p)];
    sheet(all, WIDTH, 680.0, c.glass)
}
