//! Install with monitoring (3.x `InstallMonitorDialog.jsx`).
//!
//! The dialog is a window onto a monitor that lives in the app, so it can be
//! closed while an installer runs and reopened to find it where it was: on
//! open it asks where the monitor is rather than assuming it is idle. While
//! the installer runs the dialog polls; it never blocks on it.
//!
//! "Done installing" is always there. A bootstrapper that hands off to another
//! process closes within seconds while the real installation carries on, so a
//! quick exit waits for the person instead of snapshotting too early.
//!
//! The recorded installs can be exported, one or all, to a `.prunetraces` file
//! and imported back: after reinstalling Windows, or on another PC with the
//! same programs. `programs` is the Applications list, so a record whose
//! program is not on this PC says so.
use iced::widget::{Space, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use prune_core::i18n::{FluentValue, count};
use prune_core::monitor::session::{State, Status};
use prune_core::monitor::tracefile::{FileError, Imported, canonical_key};
use prune_core::monitor::traces::Summary;
use prune_core::programs::model::Program;

use super::view::{Ctx, label, primary};
use crate::applications::widgets::{ghost, mono_label, plain};
use crate::screen::mono as mono_font;
use crate::theme::Palette;

/// What the dialog needs to know about an installed program to say whether a
/// record's program is here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    pub name: String,
    pub registry_key: Option<String>,
}

impl Installed {
    pub fn of(programs: &[Program]) -> Vec<Installed> {
        programs.iter().map(|p| Installed { name: p.name.clone(), registry_key: p.registry_key.clone() }).collect()
    }
}

/// Whether a recorded install's program is on this PC: some installed program
/// links to it by its own Add/Remove key first, and by name only when the
/// program has no key (a name alone can collide). `None` when it cannot be
/// said: the record names no program (a portable install), or the list has not
/// arrived (3.x `traceInstalledHere`).
pub fn installed_here(trace: &Summary, programs: &[Installed]) -> Option<bool> {
    let name = trace.program_name.as_deref().filter(|n| !n.is_empty())?;
    if programs.is_empty() {
        return None;
    }
    Some(programs.iter().any(|p| match &p.registry_key {
        Some(key) => trace.registry_key.as_deref().is_some_and(|k| canonical_key(k) == canonical_key(key)),
        None => p.name.trim().to_lowercase() == name.trim().to_lowercase(),
    }))
}

/// The file name an export is saved under: the program's name for one trace,
/// the date for all of them. Only letters, digits, spaces, dots, dashes and
/// underscores survive, so a program name can never make a path.
pub fn trace_file_name(program_name: Option<&str>, today: &str) -> String {
    let ext = prune_core::monitor::tracefile::EXTENSION;
    let Some(name) = program_name else { return format!("prune-install-traces-{today}{ext}") };
    let kept: String = name.chars().map(|c| if c.is_alphanumeric() || " ._-".contains(c) { c } else { ' ' }).collect();
    let squashed = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    let trimmed: String = squashed.trim_matches(|c: char| c.is_whitespace() || c == '.').chars().take(80).collect();
    let trimmed = trimmed.trim();
    format!("prune-install-trace-{}{ext}", if trimmed.is_empty() { today } else { trimmed })
}

/// A toast the dialog asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastTone {
    Success,
    Warning,
    Info,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Path(String),
    Browse,
    Picked(u64, Result<Option<String>, String>),
    Start,
    Started(u64, Result<(), String>),
    /// The poll timer fired.
    Poll(u64),
    Polled(u64, Status),
    Finish,
    Cancel,
    /// What the monitor says after Finish or Cancel.
    Acted(u64, Status),
    Traces(u64, Vec<Summary>),
    Delete(String),
    Export(Option<String>),
    Exported(u64, Result<bool, String>),
    Import,
    Imported(u64, Result<Option<Imported>, FileError>),
    Close,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Ask the monitor where it is.
    Poll {
        generation: u64,
    },
    PollAfter {
        generation: u64,
    },
    LoadTraces {
        generation: u64,
    },
    /// The records changed: the program list shows them too.
    ReadPrograms,
    PickInstaller {
        generation: u64,
    },
    Start {
        generation: u64,
        path: String,
    },
    Finish {
        generation: u64,
    },
    Cancel {
        generation: u64,
    },
    Delete {
        generation: u64,
        id: String,
    },
    /// Save one record (`Some(id)`) or all of them.
    Export {
        generation: u64,
        id: Option<String>,
        file_name: String,
    },
    Import {
        generation: u64,
    },
    Toast {
        tone: ToastTone,
        text: ImportToast,
    },
    Close,
}

/// The three counts an import toast says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImportToast {
    pub imported: usize,
    pub skipped: usize,
    pub rejected: usize,
}

#[derive(Debug, Clone)]
pub struct MonitorDialog {
    pub installer_path: String,
    pub status: Status,
    pub starting: bool,
    pub error: Option<String>,
    pub file_error: Option<String>,
    pub transferring: bool,
    pub traces: Vec<Summary>,
    pub programs: Vec<Installed>,
    pub generation: u64,
    /// A record was made, deleted or imported since this opened.
    pub changed: bool,
    /// The records that were there on opening have arrived.
    listed: bool,
    /// A poll is waiting on its timer; there is never more than one.
    polling: bool,
    today: String,
}

impl MonitorDialog {
    /// Opens by asking where the monitor is, and what has been recorded.
    pub fn new(programs: Vec<Installed>, today: String, generation: u64) -> (Self, Vec<Effect>) {
        let d = MonitorDialog {
            installer_path: String::new(),
            status: Status::default(),
            starting: false,
            error: None,
            file_error: None,
            transferring: false,
            traces: vec![],
            programs,
            generation,
            changed: false,
            listed: false,
            polling: false,
            today,
        };
        (d, vec![Effect::Poll { generation }, Effect::LoadTraces { generation }])
    }

    /// While the first snapshot is being taken Escape does not close the
    /// dialog: the request is in flight and the monitor is about to start.
    pub fn busy(&self) -> bool {
        self.starting
    }

    pub fn running(&self) -> bool {
        matches!(self.status.state, Some(State::Installing | State::Exited | State::Analyzing))
    }

    /// Takes a status, and keeps polling while something runs.
    fn took(&mut self, status: Status) -> Vec<Effect> {
        let was_done = self.status.state == Some(State::Done);
        self.status = status;
        let mut effects = Vec::new();
        if self.running() && !self.polling {
            self.polling = true;
            effects.push(Effect::PollAfter { generation: self.generation });
        }
        if self.status.state == Some(State::Done) && !was_done {
            effects.push(Effect::LoadTraces { generation: self.generation });
        }
        effects
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        let g = self.generation;
        match msg {
            Msg::Path(p) => {
                self.installer_path = p;
                vec![]
            }
            Msg::Browse => {
                self.error = None;
                vec![Effect::PickInstaller { generation: g }]
            }
            Msg::Picked(gen_, result) if gen_ == g => {
                match result {
                    Ok(Some(path)) => self.installer_path = path,
                    Ok(None) => {}
                    Err(e) => self.error = Some(format!("pick:{e}")),
                }
                vec![]
            }
            Msg::Start if !self.starting && !self.running() && !self.installer_path.trim().is_empty() => {
                self.error = None;
                self.starting = true;
                vec![Effect::Start { generation: g, path: self.installer_path.trim().to_owned() }]
            }
            Msg::Started(gen_, result) if gen_ == g && self.starting => {
                self.starting = false;
                match result {
                    Ok(()) => vec![Effect::Poll { generation: g }],
                    Err(e) => {
                        self.error = Some(format!("start:{e}"));
                        vec![]
                    }
                }
            }
            Msg::Poll(gen_) if gen_ == g => {
                self.polling = false;
                vec![Effect::Poll { generation: g }]
            }
            Msg::Polled(gen_, status) | Msg::Acted(gen_, status) if gen_ == g => self.took(status),
            Msg::Finish if self.running() && self.status.state != Some(State::Analyzing) => {
                self.error = None;
                vec![Effect::Finish { generation: g }, Effect::Poll { generation: g }]
            }
            Msg::Cancel if self.running() && self.status.state != Some(State::Analyzing) => {
                self.error = None;
                vec![Effect::Cancel { generation: g }]
            }
            Msg::Traces(gen_, traces) if gen_ == g => {
                let news = self.listed && self.traces != traces;
                self.listed = true;
                self.changed |= news;
                self.traces = traces;
                if news { vec![Effect::ReadPrograms] } else { vec![] }
            }
            Msg::Delete(id) => vec![Effect::Delete { generation: g, id }],
            Msg::Export(id) if !self.transferring => {
                self.file_error = None;
                self.transferring = true;
                let name = id
                    .as_deref()
                    .map(|id| self.traces.iter().find(|t| t.id == id).and_then(|t| t.program_name.clone()))
                    .map(|n| trace_file_name(Some(n.as_deref().unwrap_or("")), &self.today))
                    .unwrap_or_else(|| trace_file_name(None, &self.today));
                vec![Effect::Export { generation: g, id, file_name: name }]
            }
            Msg::Exported(gen_, result) if gen_ == g => {
                self.transferring = false;
                if let Err(e) = result {
                    self.file_error = Some(format!("export:{e}"));
                }
                vec![]
            }
            Msg::Import if !self.transferring => {
                self.file_error = None;
                self.transferring = true;
                vec![Effect::Import { generation: g }]
            }
            Msg::Imported(gen_, result) if gen_ == g => {
                self.transferring = false;
                let mut effects = vec![Effect::LoadTraces { generation: g }];
                match result {
                    // Cancelled in the file dialog.
                    Ok(None) => {}
                    Ok(Some(s)) => {
                        let tone = if s.rejected > 0 {
                            ToastTone::Warning
                        } else if s.imported > 0 {
                            ToastTone::Success
                        } else {
                            ToastTone::Info
                        };
                        effects.push(Effect::Toast {
                            tone,
                            text: ImportToast { imported: s.imported, skipped: s.skipped, rejected: s.rejected },
                        });
                    }
                    Err(e) => self.file_error = Some(format!("{}:{}", e.code, e.message)),
                }
                effects
            }
            Msg::Close if !self.busy() => vec![Effect::Close],
            _ => vec![],
        }
    }
}

// ----------------------------------------------------------------------- view

fn field<'a>(value: &str, placeholder: String, p: &'static Palette) -> Element<'a, Msg> {
    text_input(&placeholder, value)
        .on_input(Msg::Path)
        .on_submit(Msg::Start)
        .padding([10.0, 14.0])
        .size(13.0)
        .font(mono_font(iced::font::Weight::Normal))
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
        .into()
}

fn small<'a>(word: String, on_press: Option<Msg>, p: &'static Palette) -> Element<'a, Msg> {
    ghost(word, 11.5, true, on_press, p)
}

/// The sentence for a file problem: the code picks the wording, a free-form
/// one is shown as it came.
pub(super) fn file_error_words(raw: &str, ctx: Ctx) -> String {
    let t = |k: &str, args: &[(&str, FluentValue)]| ctx.catalog.t(k, args);
    match raw.split_once(':') {
        Some((code @ ("tooLarge" | "notJson" | "notTraceFile" | "newerVersion" | "tooMany"), _)) => {
            t(&format!("uninstallerV3.monitor.traceFile.error.{code}"), &[])
        }
        Some(("export", why)) => t("uninstallerV3.monitor.traceFile.exportFailed", &[("m", FluentValue::from(why))]),
        Some(("import", why)) => t("uninstallerV3.monitor.traceFile.importFailed", &[("m", FluentValue::from(why))]),
        _ => t("uninstallerV3.monitor.traceFile.importFailed", &[("m", FluentValue::from(raw))]),
    }
}

/// A start or file-dialog problem in words.
pub(super) fn error_words(raw: &str, ctx: Ctx) -> String {
    match raw.split_once(':') {
        Some(("pick", why)) => ctx.catalog.t("uninstallerV3.monitor.pickFailed", &[("m", FluentValue::from(why))]),
        Some(("start", why)) => ctx.catalog.t("uninstallerV3.monitor.startFailed", &[("m", FluentValue::from(why))]),
        _ => raw.to_owned(),
    }
}

/// What the monitor is doing, or how the last install went.
fn state_lines(d: &MonitorDialog, ctx: Ctx) -> Vec<String> {
    let t = |k: &str| ctx.catalog.t(k, &[]);
    if d.starting {
        return vec![t("uninstallerV3.monitor.starting")];
    }
    match d.status.state {
        Some(State::Analyzing) => vec![t("uninstallerV3.monitor.analyzing")],
        Some(State::Installing) => vec![t("uninstallerV3.monitor.installing")],
        Some(State::Exited) => vec![t("uninstallerV3.monitor.exited")],
        Some(State::Failed) => {
            let why = FluentValue::from(d.status.error.clone().unwrap_or_default());
            vec![ctx.catalog.t("uninstallerV3.monitor.failed", &[("m", why)])]
        }
        Some(State::Done) => {
            let Some(info) = &d.status.trace else { return Vec::new() };
            let linked = info.program_name.as_deref().map(|n| [("n", FluentValue::from(n.to_owned()))]);
            let counts = [
                ("f", count(info.file_count)),
                ("k", count(info.registry_count)),
                ("t", count(info.task_count)),
                ("s", count(info.service_count)),
            ];
            let mut out = vec![
                match linked {
                    Some(name) => ctx.catalog.t("uninstallerV3.monitor.doneLinked", &name),
                    None => t("uninstallerV3.monitor.doneUnlinked"),
                },
                ctx.catalog.t("uninstallerV3.monitor.doneCounts", &counts),
            ];
            if info.partial {
                out.push(t("uninstallerV3.monitor.partialNote"));
            }
            out
        }
        _ => Vec::new(),
    }
}

pub(super) fn state_words(d: &MonitorDialog, ctx: Ctx) -> String {
    state_lines(d, ctx).join(" ")
}

pub(super) fn trace_counts(trace: &Summary, ctx: Ctx) -> String {
    let counts = [("f", count(trace.file_count)), ("k", count(trace.registry_count))];
    ctx.catalog.t("uninstallerV3.monitor.traceCounts", &counts)
}

fn traces_section<'a>(d: &'a MonitorDialog, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let t = |k: &str| ctx.catalog.t(k, &[]);
    let mut buttons =
        row![small(t("uninstallerV3.monitor.traceFile.import"), (!d.transferring).then_some(Msg::Import), p)]
            .spacing(6)
            .align_y(Alignment::Center);
    if !d.traces.is_empty() {
        buttons = buttons.push(small(
            t("uninstallerV3.monitor.traceFile.exportAll"),
            (!d.transferring).then_some(Msg::Export(None)),
            p,
        ));
    }
    let mut c = column![
        row![mono_label(t("uninstallerV3.monitor.tracesHeading"), 11.0, p.text_muted).width(Length::Fill), buttons]
            .align_y(Alignment::Center),
        label(t("uninstallerV3.monitor.traceFile.hint"), 11.5, p.text_muted),
    ]
    .spacing(8);
    if let Some(e) = &d.file_error {
        c = c.push(label(file_error_words(e, ctx), 12.5, p.danger));
    }
    if d.traces.is_empty() {
        return c.push(label(t("uninstallerV3.monitor.traceFile.empty"), 12.5, p.text_muted)).into();
    }
    let mut list = column![].spacing(0);
    for trace in &d.traces {
        let name = trace.program_name.clone().unwrap_or_else(|| t("uninstallerV3.monitor.unlinked"));
        let not_here = installed_here(trace, &d.programs) == Some(false);
        let mut title = row![plain(name, 13.0).color(p.text_primary)].spacing(8).align_y(Alignment::Center);
        if not_here {
            title = title.push(
                container(mono_label(t("uninstallerV3.monitor.traceFile.notInstalled"), 11.0, p.text_muted))
                    .padding([1.0, 5.0])
                    .style(move |_| container::Style {
                        background: Some(Background::Color(p.surface_hover)),
                        border: Border { color: p.border_subtle, width: 1.0, radius: 4.0.into() },
                        ..container::Style::default()
                    }),
            );
        }
        let counts = trace_counts(trace, ctx);
        list = list.push(
            container(
                row![
                    column![title, label(counts, 11.5, p.text_muted)].spacing(2).width(Length::Fill),
                    small(
                        t("uninstallerV3.monitor.traceFile.export"),
                        (!d.transferring).then(|| Msg::Export(Some(trace.id.clone()))),
                        p
                    ),
                    small(t("uninstallerV3.monitor.deleteTrace"), Some(Msg::Delete(trace.id.clone())), p),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .padding([10.0, 16.0])
            .width(Length::Fill)
            .style(move |_| container::Style {
                border: Border { color: p.border_subtle, width: 0.0, radius: 0.0.into() },
                ..container::Style::default()
            }),
        );
    }
    c.push(container(list).width(Length::Fill).style(move |_| container::Style {
        background: Some(Background::Color(p.bg_panel)),
        border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    }))
    .into()
}

fn body<'a>(d: &'a MonitorDialog, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let t = |k: &str| ctx.catalog.t(k, &[]);
    if d.starting {
        return container(label(t("uninstallerV3.monitor.starting"), 13.0, p.text_secondary))
            .padding([40.0, 0.0])
            .width(Length::Fill)
            .center_x(Length::Fill)
            .into();
    }
    if d.running() {
        let state = d.status.state;
        let mut c = column![
            plain(
                if state == Some(State::Analyzing) {
                    t("uninstallerV3.monitor.analyzing")
                } else {
                    t("uninstallerV3.monitor.title")
                },
                13.0
            )
            .color(p.text_primary)
        ]
        .spacing(8);
        if let Some(path) = &d.status.installer_path {
            c = c.push(mono_label(path.clone(), 11.5, p.text_muted).wrapping(text::Wrapping::WordOrGlyph));
        }
        if state != Some(State::Analyzing) {
            c = c.extend(state_lines(d, ctx).into_iter().map(|w| label(w, 13.0, p.text_secondary).into()));
        }
        if let Some(e) = &d.error {
            c = c.push(label(error_words(e, ctx), 12.5, p.danger));
        }
        let idle = state != Some(State::Analyzing);
        return c
            .push(
                row![
                    primary(t("uninstallerV3.monitor.doneInstalling"), idle.then_some(Msg::Finish), p),
                    small(t("uninstallerV3.monitor.cancel"), idle.then_some(Msg::Cancel), p),
                ]
                .spacing(10)
                .align_y(Alignment::Center),
            )
            .spacing(16)
            .into();
    }

    let mut c = column![label(t("uninstallerV3.monitor.intro"), 13.0, p.text_secondary)].spacing(20);
    let ended = state_lines(d, ctx);
    if d.status.state == Some(State::Failed) {
        c = c.extend(ended.into_iter().map(|w| label(w, 12.5, p.danger).into()));
    } else if !ended.is_empty() {
        let words = column(ended.into_iter().map(|w| label(w, 12.5, p.success).into())).spacing(4);
        c = c.push(container(words).padding([12.0, 14.0]).width(Length::Fill).style(move |_| container::Style {
            background: Some(Background::Color(p.success_soft)),
            border: Border { color: iced::Color { a: 0.25, ..p.success }, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        }));
    }
    c = c.push(
        column![
            label(t("uninstallerV3.monitor.installerLabel"), 11.0, p.text_muted),
            row![
                container(field(&d.installer_path, t("uninstallerV3.monitor.installerPlaceholder"), p))
                    .width(Length::Fill),
                ghost(t("uninstallerV3.forced.browse"), 12.5, true, Some(Msg::Browse), p),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(6),
    );
    if let Some(e) = &d.error {
        c = c.push(label(error_words(e, ctx), 12.5, p.danger));
    }
    let go = (!d.installer_path.trim().is_empty()).then_some(Msg::Start);
    c = c.push(primary(t("uninstallerV3.monitor.start"), go, p));
    c.push(traces_section(d, ctx)).into()
}

pub fn view<'a>(d: &'a MonitorDialog, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let close = ghost(ctx.catalog.t("uninstallModal.close", &[]), 12.0, true, (!d.busy()).then_some(Msg::Close), p);
    let header = container(
        row![
            plain(ctx.catalog.t("uninstallerV3.monitor.title", &[]), 15.0)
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
        scrollable(container(body(d, ctx)).width(Length::Fill).padding(Padding::from([20.0, 24.0])))
    ])
    .max_width(600)
    .width(Length::Fill)
    .max_height(720)
    .style(move |_| container::Style { border: Border { radius: 16.0.into(), ..glass.border }, ..glass })
    .into()
}
