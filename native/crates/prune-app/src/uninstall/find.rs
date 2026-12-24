//! "Find in Prune": from a program file or shortcut to the installed program
//! it belongs to (3.x `FindProgramDialog.jsx`).
//!
//! Reached by dropping a `.exe` or `.lnk` on the Applications screen (and, in
//! Phase 5, from File Explorer's right-click entry). It only LOOKS, then:
//!
//! - **a match** hands the program to the ordinary uninstall dialog at once.
//!   That dialog is where anything is confirmed; this one never removes
//!   anything and has no uninstall button of its own;
//! - **no match** says so by the file's name and offers Forced uninstall,
//!   seeded with the name and the folder (the dialog it opens scans, then asks);
//! - **Windows, a missing file, a shortcut whose program cannot be told**: it
//!   says so and offers nothing.
//!
//! It is busy while the lookup runs (the installed lists take a moment), and
//! an answer that arrives after the dialog was closed is dropped.
use iced::widget::{Space, column, container, row};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use prune_core::i18n::FluentValue;
use prune_core::programs::find::{Found, Unresolved};
use prune_core::programs::model::Program;

use super::view::{Ctx, label, primary};
use crate::applications::widgets::{ghost, mono_label, plain};

/// What the lookup found, with the matched program named by its id (the
/// dialog holds no copy of the list).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Matched {
        program_id: String,
    },
    Unmatched {
        name: String,
        folder: String,
    },
    Windows,
    Missing,
    /// A shortcut that points at nothing readable, a folder, a document, a
    /// URL or a network path: 3.x says the same thing for all of them.
    NoTarget,
    /// The path was not one the lookup accepts, or the lookup itself failed.
    Failed(String),
}

/// The lookup's answer as the dialog's [`Outcome`]; the index it carries is
/// turned into the program's id here, against the list that was searched.
pub fn outcome_of(answer: Result<Found, &'static str>, programs: &[Program]) -> Outcome {
    match answer {
        Err(problem) => Outcome::Failed(problem.to_owned()),
        Ok(Found::Matched { program, .. }) => match programs.get(program) {
            Some(p) => Outcome::Matched { program_id: p.id.clone() },
            None => Outcome::Failed("The program list changed while looking. Try again.".to_owned()),
        },
        Ok(Found::Unmatched { name, folder, .. }) => Outcome::Unmatched { name, folder },
        Ok(Found::Windows { .. }) => Outcome::Windows,
        Ok(Found::Unresolved(Unresolved::Missing)) => Outcome::Missing,
        Ok(Found::Unresolved(Unresolved::NoTarget | Unresolved::NotProgram)) => Outcome::NoTarget,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Phase {
    Looking,
    Answered(Outcome),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Msg {
    /// The lookup finished (tagged with the dialog's generation).
    Found(u64, Outcome),
    /// Forced uninstall, for a file nothing installed owns.
    Forced,
    Close,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    /// Hand this program to the ordinary uninstall dialog.
    Remove {
        program_id: String,
    },
    Forced {
        name: String,
        folder: String,
    },
    Close,
}

#[derive(Debug, Clone)]
pub struct Find {
    pub path: String,
    pub phase: Phase,
    pub generation: u64,
}

fn file_name(path: &str) -> &str {
    path.rsplit(['\\', '/']).next().unwrap_or(path)
}

/// The name Forced uninstall is seeded with when the lookup gave none.
fn name_without_extension(path: &str) -> String {
    let leaf = file_name(path);
    leaf.rsplit_once('.').map_or(leaf, |(stem, _)| stem).to_owned()
}

impl Find {
    pub fn new(path: &str, generation: u64) -> Self {
        Find { path: path.to_owned(), phase: Phase::Looking, generation }
    }

    /// Looking: Escape and Close do nothing.
    pub fn busy(&self) -> bool {
        self.phase == Phase::Looking
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Found(g, outcome) if g == self.generation && self.busy() => match outcome {
                // Prefer the list's own copy: the app looks the program up by id.
                Outcome::Matched { program_id } => vec![Effect::Remove { program_id }],
                other => {
                    self.phase = Phase::Answered(other);
                    vec![]
                }
            },
            Msg::Forced => match &self.phase {
                Phase::Answered(Outcome::Unmatched { name, folder }) => {
                    let name = if name.trim().is_empty() { name_without_extension(&self.path) } else { name.clone() };
                    vec![Effect::Forced { name, folder: folder.clone() }]
                }
                _ => vec![],
            },
            Msg::Close if !self.busy() => vec![Effect::Close],
            _ => vec![],
        }
    }
}

/// Nothing installed owns the file: Forced uninstall is offered for it.
pub(super) fn offers_forced(d: &Find) -> bool {
    matches!(&d.phase, Phase::Answered(Outcome::Unmatched { .. }))
}

/// The answer, and whether it is a failure.
pub(super) fn words(d: &Find, ctx: &Ctx) -> (String, bool) {
    let t = |k: &str| ctx.catalog.t(k, &[]);
    let ta = |k: &str, a: &str| ctx.catalog.t(k, &[("a", FluentValue::from(a))]);
    let Phase::Answered(outcome) = &d.phase else { return (t("explorerV3.find.looking"), false) };
    match outcome {
        Outcome::Unmatched { name, .. } => {
            let shown = if name.trim().is_empty() { name_without_extension(&d.path) } else { name.clone() };
            (ta("explorerV3.find.unmatched", &shown), false)
        }
        Outcome::Windows => (t("explorerV3.find.windows"), false),
        Outcome::Missing => (t("explorerV3.find.missing"), false),
        Outcome::NoTarget => (t("explorerV3.find.noTarget"), false),
        Outcome::Failed(why) => (ta("explorerV3.find.failed", why), true),
        // Handled before the dialog changes phase.
        Outcome::Matched { .. } => (String::new(), false),
    }
}

pub fn view<'a>(d: &'a Find, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let t = |k: &str| ctx.catalog.t(k, &[]);

    let file_card = container(
        column![
            plain(file_name(&d.path).to_owned(), 13.0).color(p.text_primary),
            mono_label(d.path.clone(), 11.5, p.text_muted)
        ]
        .spacing(3),
    )
    .padding([10.0, 14.0])
    .width(Length::Fill)
    .style(move |_| container::Style {
        background: Some(Background::Color(p.bg_panel)),
        border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
        ..container::Style::default()
    });

    let (said, failed) = words(d, &ctx);
    let ink = match d.phase {
        Phase::Looking => p.text_secondary,
        _ if failed => p.danger,
        _ => p.text_primary,
    };
    let forced = offers_forced(d);
    let mut body = column![file_card, label(said, 13.0, ink)].spacing(14);
    if forced {
        body = body.push(label(t("explorerV3.find.unmatchedHint"), 12.5, p.text_secondary));
    }

    let mut actions = row![Space::new().width(Length::Fill)].spacing(8).align_y(Alignment::Center);
    actions = actions.push(ghost(t("uninstallModal.close"), 12.5, false, (!d.busy()).then_some(Msg::Close), p));
    if forced {
        actions = actions.push(primary(t("uninstallerV3.forced.button"), Some(Msg::Forced), p));
    }

    let glass = ctx.glass;
    container(
        container(column![
            plain(t("explorerV3.find.title"), 19.0).color(p.text_primary),
            Space::new().height(14),
            body,
            Space::new().height(20),
            actions,
        ])
        .padding(Padding::from(24.0))
        .width(Length::Fill),
    )
    .max_width(560)
    .width(Length::Fill)
    .style(move |_| container::Style { border: Border { radius: 12.0.into(), ..glass.border }, ..glass })
    .into()
}
