//! Forced uninstall of software that is not listed (3.x
//! `ForcedUninstallDialog.jsx`).
//!
//! For a program that was never registered, whose uninstaller is gone, or that
//! was removed by deleting its folder. The person gives a name, a folder or
//! both; this builds a stand-in program from that and hands it to the same
//! dialog every other uninstall uses, in its standalone mode: an Advanced
//! leftover scan with nothing assumed from the registry, a review of every
//! result by confidence, and the usual Quarantine and backup protections on
//! the way out. Hunter hands over what it identified; everything stays
//! editable.
use iced::widget::{Space, column, container, row, scrollable, text, text_input};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use prune_core::i18n::FluentValue;
use prune_core::programs::model::{Health, Program};

use super::view::{Ctx, label, primary};
use crate::applications::widgets::{ghost, plain};
use crate::screen::{geist, mono as mono_font};
use crate::theme::Palette;

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Name(String),
    Folder(String),
    Browse,
    /// The folder dialog closed (a worker's answer, tagged with the form's
    /// generation): the path, `None` if cancelled, or why it would not open.
    Picked(u64, Result<Option<String>, String>),
    Continue,
    Close,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Open the folder dialog (on a worker).
    Browse {
        generation: u64,
    },
    /// Hand this stand-in to the uninstall dialog.
    Continue(Box<Program>),
    Close,
}

#[derive(Debug, Clone)]
pub struct Forced {
    pub name: String,
    pub folder: String,
    /// The folder dialog is open: Browse is off, and so is Close.
    pub picking: bool,
    pub error: Option<String>,
    pub generation: u64,
}

/// The folder as 3.x trims it: no trailing separators.
fn trimmed_folder(folder: &str) -> &str {
    folder.trim().trim_end_matches(['\\', '/'])
}

/// The stand-in 3.x built (`start`): named, or named after its folder.
/// `None` until there is a name or a folder.
pub fn stand_in(name: &str, folder: &str) -> Option<Program> {
    let name = name.trim();
    let folder = trimmed_folder(folder);
    if name.is_empty() && folder.is_empty() {
        return None;
    }
    let shown = if name.is_empty() { folder.rsplit(['\\', '/']).next().unwrap_or(folder) } else { name };
    Some(Program {
        name: shown.to_owned(),
        publisher: String::new(),
        install_location: (!folder.is_empty()).then(|| folder.to_owned()),
        health: Some(Health { orphaned: true, reason: Some(String::new()), ..Health::default() }),
        ..Program::default()
    })
}

impl Forced {
    pub fn new(name: &str, folder: &str, generation: u64) -> Self {
        Forced { name: name.to_owned(), folder: folder.to_owned(), picking: false, error: None, generation }
    }

    /// Whether there is enough to go on (a name or a folder).
    pub fn ready(&self) -> bool {
        stand_in(&self.name, &self.folder).is_some()
    }

    /// The folder dialog is open: Escape and Close do nothing until it shuts.
    pub fn busy(&self) -> bool {
        self.picking
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Name(n) => {
                self.name = n;
                vec![]
            }
            Msg::Folder(f) => {
                self.folder = f;
                vec![]
            }
            Msg::Browse if !self.picking => {
                self.error = None;
                self.picking = true;
                vec![Effect::Browse { generation: self.generation }]
            }
            Msg::Picked(g, result) if g == self.generation && self.picking => {
                self.picking = false;
                match result {
                    Ok(Some(path)) => self.folder = path,
                    Ok(None) => {}
                    Err(e) => self.error = Some(e),
                }
                vec![]
            }
            Msg::Continue => match stand_in(&self.name, &self.folder) {
                Some(program) if !self.picking => vec![Effect::Continue(Box::new(program))],
                _ => vec![],
            },
            Msg::Close if !self.busy() => vec![Effect::Close],
            _ => vec![],
        }
    }
}

fn field<'a>(
    value: &str,
    placeholder: String,
    on_input: fn(String) -> Msg,
    mono: bool,
    p: &'static Palette,
) -> Element<'a, Msg> {
    text_input(&placeholder, value)
        .on_input(on_input)
        .on_submit(Msg::Continue)
        .padding([10.0, 14.0])
        .size(13.0)
        .font(if mono { mono_font(iced::font::Weight::Normal) } else { geist(iced::font::Weight::Normal) })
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

pub fn view<'a>(f: &'a Forced, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let t = |k: &str| ctx.catalog.t(k, &[]);
    let browse = ghost(t("uninstallerV3.forced.browse"), 12.5, true, (!f.picking).then_some(Msg::Browse), p);
    let mut body = column![
        label(t("uninstallerV3.forced.intro"), 13.0, p.text_secondary),
        column![
            label(t("uninstallerV3.forced.nameLabel"), 11.0, p.text_muted),
            field(&f.name, t("uninstallerV3.forced.namePlaceholder"), Msg::Name, false, p),
        ]
        .spacing(6),
        column![
            label(t("uninstallerV3.forced.folderLabel"), 11.0, p.text_muted),
            row![
                container(field(&f.folder, t("uninstallerV3.forced.folderPlaceholder"), Msg::Folder, true, p))
                    .width(Length::Fill),
                browse
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        ]
        .spacing(6),
    ]
    .spacing(20);
    if let Some(e) = &f.error {
        body = body.push(label(
            ctx.catalog.t("uninstallerV3.forced.pickFailed", &[("m", FluentValue::from(e.as_str()))]),
            12.5,
            p.danger,
        ));
    }
    let mut actions = row![primary(t("uninstallerV3.forced.continue"), f.ready().then_some(Msg::Continue), p)]
        .spacing(12)
        .align_y(Alignment::Center);
    if !f.ready() {
        actions = actions.push(label(t("uninstallerV3.forced.needOne"), 12.0, p.text_muted));
    }
    body = body.push(actions);

    let close = ghost(t("uninstallModal.close"), 12.0, true, (!f.busy()).then_some(Msg::Close), p);
    let header = container(
        row![
            plain(t("uninstallerV3.forced.title"), 15.0)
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
        scrollable(container(body).width(Length::Fill).padding(Padding::from([20.0, 24.0])))
    ])
    .max_width(560)
    .width(Length::Fill)
    .max_height(720)
    .style(move |_| container::Style { border: Border { radius: 16.0.into(), ..glass.border }, ..glass })
    .into()
}
