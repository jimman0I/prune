//! Hunter: drag a crosshair onto any window and Prune says which program it
//! belongs to (3.x `HunterDialog.jsx`).
//!
//! Starting a hunt minimises Prune and opens a small always-on-top crosshair
//! (`hunter_widget.rs`). The person drags it onto a window and lets go; Prune
//! comes back with the answer: the process, the installed program it belongs
//! to if there is one, and what can be done with it. Escape or the
//! crosshair's cross cancels. Nothing is clicked in the window underneath, so
//! hunting for a program cannot press that program's buttons. The dialog only
//! starts, waits and shows; the crosshair and the lookup are the app's.
use iced::widget::{Space, button, column, container, row, scrollable, text};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use prune_core::i18n::FluentValue;
use prune_core::programs::hunter::{Hunt, Picked, SelfInfo, StartupEntry, end_process_refusal, match_hunted};
use prune_core::programs::model::Program;
use prune_core::programs::protection::Env;
use prune_core::relaunch::RestartOutcome;

use super::view::{Ctx, label, primary};
use crate::admin_restart::{self, AdminRestart};
use crate::applications::widgets::{ghost, mono_label, plain};
use crate::theme::Palette;

/// The installed program a window belongs to.
#[derive(Debug, Clone, PartialEq)]
pub struct Owner {
    pub id: String,
    pub name: String,
    pub install_location: Option<String>,
}

/// A window the lookup named.
#[derive(Debug, Clone, PartialEq)]
pub struct Found {
    pub pid: u32,
    pub exe_path: String,
    pub name: Option<String>,
    pub title: String,
    pub owner: Option<Owner>,
    /// The window was Prune's own.
    pub is_prune: bool,
    /// Why it cannot be ended, or `None`.
    pub end_refusal: Option<&'static str>,
    pub startup: Vec<StartupEntry>,
}

impl Found {
    /// The folder the executable sits in.
    pub fn folder(&self) -> &str {
        self.exe_path.rsplit_once(['\\', '/']).map_or("", |(dir, _)| dir)
    }
}

/// What a hunt ended with.
#[derive(Debug, Clone, PartialEq)]
pub enum Outcome {
    Picked(Box<Found>),
    /// The desktop, the taskbar, no window.
    Nothing,
    /// A window whose program Windows would not describe.
    Unreadable,
    Cancelled,
    /// Anything else: "Couldn't tell which window that was."
    NoWindow,
}

/// A lookup's answer as the dialog shows it: the program it belongs to, the
/// startup entries that launch it, and whether it can be ended
/// (3.x `describeHunt`). `programs` is what Prune lists as installed now.
pub fn describe(hunt: Hunt, programs: &[Program], startup: &[StartupEntry], me: &SelfInfo, env: &Env) -> Outcome {
    match hunt {
        Hunt::Picked(Picked { pid, exe_path, name, title }) => {
            let matched = match_hunted(&exe_path, programs, startup, env);
            let owner = matched.program.map(|i| Owner {
                id: programs[i].id.clone(),
                name: programs[i].name.clone(),
                install_location: programs[i].install_location.clone(),
            });
            let end_refusal = end_process_refusal(pid, &exe_path, me, env);
            Outcome::Picked(Box::new(Found {
                pid,
                is_prune: end_refusal == Some("That is Prune itself."),
                exe_path,
                name,
                title,
                owner,
                end_refusal,
                startup: matched.startup,
            }))
        }
        Hunt::Nothing => Outcome::Nothing,
        Hunt::Unreadable { .. } => Outcome::Unreadable,
        Hunt::Failed(_) => Outcome::NoWindow,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Intro,
    Hunting,
    Result,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Start,
    CancelHunt,
    /// The crosshair was dropped here (screen pixels), tagged with the hunt.
    Dropped(u64, i32, i32),
    /// Escape, the cross, or the crosshair's window closed.
    WidgetCancelled(u64),
    /// The crosshair could not open.
    WidgetFailed(u64),
    /// The lookup's answer.
    Looked(u64, Outcome),
    AskEnd,
    KeepRunning,
    EndNow,
    Ended(u64, Result<(), String>),
    OpenFolder,
    Properties,
    PropertiesDone(u64, Result<(), String>),
    Uninstall,
    Forced,
    /// "Restart Prune as administrator", offered when a window could not be read.
    RestartAdmin,
    AdminRestarted(RestartOutcome),
    Close,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Ask Windows to start Prune again as administrator (on a worker).
    RestartAdmin,
    /// The elevated copy is starting: quit.
    Quit,
    /// Minimise Prune and open the crosshair.
    StartWidget {
        generation: u64,
    },
    /// Close the crosshair and bring Prune back; nothing is announced.
    CancelWidget,
    /// Read what is at this point (after the crosshair has left the screen).
    Lookup {
        generation: u64,
        x: i32,
        y: i32,
    },
    /// Bring Prune's window back.
    Restore,
    End {
        generation: u64,
        pid: u32,
        exe: String,
    },
    Reveal(String),
    Properties {
        generation: u64,
        path: String,
    },
    /// Open the uninstall dialog for an installed program.
    Uninstall(String),
    /// Open the Forced uninstall tool with these.
    Forced {
        name: String,
        folder: String,
    },
    Close,
}

#[derive(Debug, Clone)]
pub struct Hunter {
    pub phase: Phase,
    pub outcome: Option<Outcome>,
    pub notice: Option<String>,
    pub error: Option<String>,
    pub confirm_end: bool,
    pub opening_properties: bool,
    /// Whether Prune already runs as administrator: the restart is offered only
    /// when it does not.
    pub elevated: bool,
    pub admin: AdminRestart,
    pub generation: u64,
    /// The hunt in flight: a late answer from an earlier one is dropped.
    hunt: u64,
}

impl Hunter {
    pub fn new(generation: u64) -> Self {
        Hunter {
            phase: Phase::Intro,
            outcome: None,
            notice: None,
            error: None,
            confirm_end: false,
            opening_properties: false,
            elevated: prune_core::uninstall::elevate::is_elevated(),
            admin: AdminRestart::default(),
            generation,
            hunt: 0,
        }
    }

    /// Hunting, or waiting on the Windows prompt: Close does nothing until it ends.
    pub fn busy(&self) -> bool {
        self.phase == Phase::Hunting || self.admin.restarting
    }

    pub fn found(&self) -> Option<&Found> {
        match &self.outcome {
            Some(Outcome::Picked(f)) => Some(f),
            _ => None,
        }
    }

    fn finish(&mut self, outcome: Outcome) {
        self.outcome = Some(outcome);
        self.phase = Phase::Result;
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Start if self.phase != Phase::Hunting => {
                self.error = None;
                self.notice = None;
                self.confirm_end = false;
                self.outcome = None;
                self.phase = Phase::Hunting;
                self.hunt += 1;
                vec![Effect::StartWidget { generation: self.hunt }]
            }
            Msg::CancelHunt if self.phase == Phase::Hunting => {
                self.hunt += 1;
                self.finish(Outcome::Cancelled);
                vec![Effect::CancelWidget, Effect::Restore]
            }
            Msg::Dropped(g, x, y) if g == self.hunt && self.phase == Phase::Hunting => {
                vec![Effect::Lookup { generation: g, x, y }]
            }
            Msg::WidgetCancelled(g) if g == self.hunt && self.phase == Phase::Hunting => {
                self.finish(Outcome::Cancelled);
                vec![Effect::Restore]
            }
            Msg::WidgetFailed(g) if g == self.hunt && self.phase == Phase::Hunting => {
                self.phase = Phase::Intro;
                self.error = Some("The crosshair could not open.".into());
                vec![Effect::Restore]
            }
            Msg::Looked(g, outcome) if g == self.hunt && self.phase == Phase::Hunting => {
                self.finish(outcome);
                vec![Effect::Restore]
            }
            Msg::AskEnd if self.found().is_some_and(|f| f.end_refusal.is_none()) => {
                self.confirm_end = true;
                vec![]
            }
            Msg::KeepRunning => {
                self.confirm_end = false;
                vec![]
            }
            Msg::EndNow if self.confirm_end => {
                let Some((pid, exe)) =
                    self.found().filter(|f| f.end_refusal.is_none()).map(|f| (f.pid, f.exe_path.clone()))
                else {
                    return vec![];
                };
                self.error = None;
                self.notice = None;
                self.confirm_end = false;
                vec![Effect::End { generation: self.hunt, pid, exe }]
            }
            Msg::Ended(g, result) if g == self.hunt => {
                let name = self.found().and_then(|f| f.name.clone()).unwrap_or_default();
                match result {
                    Ok(()) => self.notice = Some(name),
                    Err(e) => self.error = Some(e),
                }
                vec![]
            }
            Msg::OpenFolder => match self.found() {
                Some(f) if !f.exe_path.is_empty() => vec![Effect::Reveal(f.exe_path.clone())],
                _ => vec![],
            },
            Msg::Properties if !self.opening_properties => match self.found() {
                Some(f) if !f.exe_path.is_empty() => {
                    let path = f.exe_path.clone();
                    self.error = None;
                    self.opening_properties = true;
                    vec![Effect::Properties { generation: self.hunt, path }]
                }
                _ => vec![],
            },
            Msg::PropertiesDone(g, result) if g == self.hunt && self.opening_properties => {
                self.opening_properties = false;
                if let Err(e) = result {
                    self.error = Some(e);
                }
                vec![]
            }
            Msg::Uninstall => match self.found().and_then(|f| f.owner.as_ref()) {
                Some(owner) => vec![Effect::Uninstall(owner.id.clone())],
                None => vec![],
            },
            Msg::Forced => match self.found() {
                Some(f) if !f.folder().is_empty() => {
                    let name = f.owner.as_ref().map(|o| o.name.clone()).unwrap_or_default();
                    let folder = f
                        .owner
                        .as_ref()
                        .and_then(|o| o.install_location.clone())
                        .unwrap_or_else(|| f.folder().to_owned());
                    vec![Effect::Forced { name, folder }]
                }
                _ => vec![],
            },
            Msg::RestartAdmin if !self.elevated && self.admin.begin() => vec![Effect::RestartAdmin],
            Msg::AdminRestarted(outcome) if self.admin.restarting => {
                if self.admin.finished(outcome) {
                    vec![Effect::Quit]
                } else {
                    vec![]
                }
            }
            Msg::Close if !self.busy() => vec![Effect::Close],
            _ => vec![],
        }
    }
}

// ----------------------------------------------------------------------- view

fn danger_button<'a>(word: String, on_press: Msg, p: &'static Palette) -> Element<'a, Msg> {
    button(plain(word, 12.0).color(p.danger_ink))
        .padding([6.0, 12.0])
        .on_press(on_press)
        .style(move |_, status| button::Style {
            background: Some(Background::Color(match status {
                button::Status::Hovered | button::Status::Pressed => p.danger_soft_hover,
                _ => p.danger_soft,
            })),
            border: Border { color: p.danger_edge, width: 1.0, radius: 8.0.into() },
            text_color: p.danger_ink,
            ..button::Style::default()
        })
        .into()
}

fn small<'a>(word: String, on_press: Option<Msg>, p: &'static Palette) -> Element<'a, Msg> {
    ghost(word, 12.0, true, on_press, p)
}

fn result_body<'a>(h: &'a Hunter, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let t = |k: &str| ctx.catalog.t(k, &[]);
    let mut c = column![].spacing(16);
    match &h.outcome {
        Some(Outcome::Picked(f)) => {
            let shown =
                if f.title.is_empty() { f.name.clone().unwrap_or_else(|| "\u{2014}".into()) } else { f.title.clone() };
            let path = if f.exe_path.is_empty() { f.name.clone().unwrap_or_default() } else { f.exe_path.clone() };
            c = c.push(
                container(
                    column![
                        plain(shown, 13.0).color(p.text_primary),
                        mono_label(path, 11.5, p.text_muted).wrapping(text::Wrapping::WordOrGlyph),
                    ]
                    .spacing(3),
                )
                .padding([12.0, 16.0])
                .width(Length::Fill)
                .style(move |_| container::Style {
                    background: Some(Background::Color(p.bg_panel)),
                    border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
                    ..container::Style::default()
                }),
            );
            let words = if f.is_prune {
                t("uninstallerV3.hunter.isPrune")
            } else if let Some(o) = &f.owner {
                ctx.catalog.t("uninstallerV3.hunter.belongsTo", &[("n", FluentValue::from(o.name.as_str()))])
            } else {
                t("uninstallerV3.hunter.notInstalled")
            };
            c = c.push(label(words, 13.0, p.text_primary));
            if let Some(n) = &h.notice {
                c = c.push(label(
                    ctx.catalog.t("uninstallerV3.hunter.ended", &[("n", FluentValue::from(n.as_str()))]),
                    12.5,
                    p.success,
                ));
            }
            if let Some(e) = &h.error {
                c = c.push(label(
                    ctx.catalog.t("uninstallerV3.hunter.endFailed", &[("m", FluentValue::from(e.as_str()))]),
                    12.5,
                    p.danger,
                ));
            }
            if !f.is_prune {
                let mut actions = row![].spacing(8).align_y(Alignment::Center);
                if f.owner.is_some() {
                    actions = actions.push(crate::applications::widgets::remove(
                        t("applications.uninstall"),
                        Msg::Uninstall,
                        p,
                    ));
                }
                if !f.folder().is_empty() {
                    actions = actions.push(small(t("uninstallerV3.forced.button"), Some(Msg::Forced), p));
                }
                if !f.exe_path.is_empty() {
                    actions = actions.push(small(t("applications.openFolder"), Some(Msg::OpenFolder), p));
                    let word = if h.opening_properties { t("propertiesV1.opening") } else { t("propertiesV1.button") };
                    actions = actions.push(small(word, (!h.opening_properties).then_some(Msg::Properties), p));
                }
                if f.end_refusal.is_none() {
                    if h.confirm_end {
                        actions = actions.push(label(t("uninstallerV3.hunter.endConfirm"), 12.0, p.danger));
                        actions = actions.push(danger_button(t("uninstallerV3.hunter.endNow"), Msg::EndNow, p));
                        actions = actions.push(small(t("uninstallerV3.hunter.keep"), Some(Msg::KeepRunning), p));
                    } else {
                        actions = actions.push(small(t("uninstallerV3.hunter.endProcess"), Some(Msg::AskEnd), p));
                    }
                }
                c = c.push(actions.wrap());
            }
        }
        Some(Outcome::Unreadable) => {
            c = c.push(label(t("uninstallerV3.hunter.unreadable"), 13.0, p.text_secondary));
            // Only a Prune that is not already elevated can be restarted as administrator.
            if !h.elevated {
                c = c.push(admin_restart::view(&h.admin, ctx.catalog, p, Msg::RestartAdmin));
            }
        }
        Some(Outcome::Nothing) => c = c.push(label(t("uninstallerV3.hunter.nothing"), 13.0, p.text_secondary)),
        Some(Outcome::Cancelled) => c = c.push(label(t("uninstallerV3.hunter.cancelled"), 13.0, p.text_secondary)),
        Some(Outcome::NoWindow) | None => c = c.push(label(t("uninstallerV3.hunter.noWindow"), 13.0, p.text_secondary)),
    }
    c.push(small(t("uninstallerV3.hunter.again"), Some(Msg::Start), p)).into()
}

fn body<'a>(h: &'a Hunter, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let t = |k: &str| ctx.catalog.t(k, &[]);
    match h.phase {
        Phase::Intro => {
            let mut c = column![label(t("uninstallerV3.hunter.intro"), 13.0, p.text_secondary)].spacing(20);
            if let Some(e) = &h.error {
                c = c.push(label(
                    ctx.catalog.t("uninstallerV3.hunter.failed", &[("m", FluentValue::from(e.as_str()))]),
                    12.5,
                    p.danger,
                ));
            }
            c.push(primary(t("uninstallerV3.hunter.start"), Some(Msg::Start), p)).into()
        }
        Phase::Hunting => container(
            column![
                label(t("uninstallerV3.hunter.hunting"), 13.0, p.text_secondary),
                small(t("uninstallerV3.hunter.cancel"), Some(Msg::CancelHunt), p),
            ]
            .spacing(16)
            .align_x(Alignment::Center),
        )
        .padding([32.0, 0.0])
        .width(Length::Fill)
        .center_x(Length::Fill)
        .into(),
        Phase::Result => result_body(h, ctx),
    }
}

pub fn view<'a>(h: &'a Hunter, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let close = ghost(ctx.catalog.t("uninstallModal.close", &[]), 12.0, true, (!h.busy()).then_some(Msg::Close), p);
    let header = container(
        row![
            plain(ctx.catalog.t("uninstallerV3.hunter.title", &[]), 15.0)
                .color(p.text_primary)
                .wrapping(text::Wrapping::None)
                .width(Length::Fill),
            close
        ]
        .spacing(16)
        .align_y(Alignment::Center),
    )
    .padding([20.0, 24.0]);
    let rule = container(Space::new()).width(Length::Fill).height(1).style(move |_| container::Style {
        background: Some(Background::Color(p.border_subtle)),
        ..container::Style::default()
    });
    let glass = ctx.glass;
    container(column![
        header,
        rule,
        scrollable(container(body(h, ctx)).width(Length::Fill).padding(Padding::from([20.0, 24.0])))
    ])
    .max_width(560)
    .width(Length::Fill)
    .max_height(720)
    .style(move |_| container::Style { border: Border { radius: 16.0.into(), ..glass.border }, ..glass })
    .into()
}
