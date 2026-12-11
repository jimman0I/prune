//! Removing what has no uninstaller of its own: a Store app (3.x
//! `StoreRemoveDialog.jsx`), and a Chocolatey package, a Windows feature or
//! an update (3.x `SourceRemovalDialog.jsx`, with its second question when
//! no restore point could be made).
use iced::widget::{column, container, row, text};
use iced::{Border, Element, Length};
use prune_core::i18n::FluentValue;
use prune_core::programs::model::{Program, Source};
use prune_core::uninstall::sources::SourceOutcome;
use serde_json::{Value, json};

use super::view::label;
use super::view::{Ctx, primary};
use crate::applications::widgets::{ghost, mono_label, plain};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Store,
    Chocolatey,
    Feature,
    Update,
}

impl Kind {
    pub fn of(p: &Program) -> Kind {
        match p.source {
            Source::Store => Kind::Store,
            Source::Feature => Kind::Feature,
            Source::Update => Kind::Update,
            _ => Kind::Chocolatey,
        }
    }

    fn word(self) -> &'static str {
        match self {
            Kind::Store => "store",
            Kind::Chocolatey => "chocolatey",
            Kind::Feature => "feature",
            Kind::Update => "update",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Asking,
    /// No restore point could be made: go ahead without one?
    Consent,
    Working,
    Done,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Effect {
    /// Remove it; `allow_without_restore_point` after the person said so.
    Remove {
        program: Box<Program>,
        allow_without_restore_point: bool,
        generation: u64,
    },
    RecordHistory(Value),
    /// `removed`: the list to read again.
    Close {
        removed: bool,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Confirm,
    Removed(u64, SourceOutcome),
    Close,
}

#[derive(Debug, Clone)]
pub struct SourceRemove {
    pub program: Program,
    pub kind: Kind,
    pub generation: u64,
    pub state: State,
    pub error: Option<String>,
    /// "Nothing changed: permission was not given."
    pub note: Option<&'static str>,
    pub consent_reason: String,
    pub restart_needed: bool,
    /// Where a cancelled or failed attempt goes back to.
    back_to: State,
}

impl SourceRemove {
    pub fn new(program: Program, generation: u64) -> Self {
        SourceRemove {
            kind: Kind::of(&program),
            program,
            generation,
            state: State::Asking,
            error: None,
            note: None,
            consent_reason: String::new(),
            restart_needed: false,
            back_to: State::Asking,
        }
    }

    pub fn busy(&self) -> bool {
        self.state == State::Working
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Confirm if matches!(self.state, State::Asking | State::Consent) => {
                let allow = self.state == State::Consent;
                self.back_to = self.state;
                self.state = State::Working;
                self.error = None;
                self.note = None;
                vec![Effect::Remove {
                    program: Box::new(self.program.clone()),
                    allow_without_restore_point: allow,
                    generation: self.generation,
                }]
            }
            Msg::Removed(g, outcome) if g == self.generation && self.state == State::Working => {
                if outcome.needs_consent {
                    self.consent_reason = outcome.reason.unwrap_or_default();
                    self.state = State::Consent;
                    return vec![];
                }
                if outcome.cancelled {
                    self.note = Some("sourcesV4.dialog.cancelledByUser");
                    self.state = self.back_to;
                    return vec![];
                }
                if !outcome.ok {
                    // Windows' own words: which ordinary reason it was is the
                    // only useful thing to show.
                    self.error = Some(outcome.error.unwrap_or_default());
                    self.state = self.back_to;
                    return vec![];
                }
                self.restart_needed = outcome.restart_needed;
                self.state = State::Done;
                let p = &self.program;
                let mut fields = json!({
                    "kind": self.kind.word(),
                    "programName": p.name,
                    "publisher": p.publisher,
                    "version": p.version,
                    "outcome": "uninstalled",
                });
                if let Some(size) = p.size_bytes {
                    fields["sizeBytes"] = size.into();
                }
                if let Some(rp) = &outcome.restore_point {
                    fields["restorePoint"] = json!({ "created": rp.created });
                }
                vec![Effect::RecordHistory(fields)]
            }
            Msg::Close if !self.busy() => vec![Effect::Close { removed: self.state == State::Done }],
            _ => vec![],
        }
    }
}

pub fn view<'a>(d: &'a SourceRemove, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let t = |k: &str| ctx.catalog.t(k, &[]);
    let name = [("name", FluentValue::from(d.program.name.as_str()))];
    let mut c = column![].spacing(12);
    let (cancel, close, confirm) = if d.kind == Kind::Store {
        c = c.push(plain(ctx.catalog.t("applications.storeRemoveDialog.heading", &name), 15.0).color(p.text_primary));
        c = c.push(label(t("applications.storeRemoveDialog.body"), 13.0, p.text_secondary));
        if let Some(full) = &d.program.package_full_name {
            c = c.push(mono_label(full.as_str(), 11.5, p.text_muted).wrapping(text::Wrapping::WordOrGlyph));
        }
        let confirm = if d.busy() {
            t("applications.storeRemoveDialog.removing")
        } else {
            t("applications.storeRemoveDialog.removeApp")
        };
        (t("applications.storeRemoveDialog.cancel"), t("applications.storeRemoveDialog.close"), confirm)
    } else {
        let (heading, body, confirm) = match d.kind {
            Kind::Feature => {
                ("sourcesV4.dialog.featureHeading", "sourcesV4.dialog.featureBody", "sourcesV4.dialog.confirmFeature")
            }
            Kind::Update => {
                ("sourcesV4.dialog.updateHeading", "sourcesV4.dialog.updateBody", "sourcesV4.dialog.confirmUpdate")
            }
            _ => ("sourcesV4.dialog.chocoHeading", "sourcesV4.dialog.chocoBody", "sourcesV4.dialog.confirmChoco"),
        };
        c = c.push(plain(ctx.catalog.t(heading, &name), 15.0).color(p.text_primary));
        match d.state {
            State::Done => {
                let done =
                    if d.restart_needed { t("sourcesV4.dialog.doneRestart") } else { t("sourcesV4.dialog.done") };
                c = c.push(label(done, 13.0, p.success));
            }
            State::Consent => {
                let reason = ctx
                    .catalog
                    .t("sourcesV4.dialog.noRestorePoint", &[("reason", FluentValue::from(d.consent_reason.as_str()))]);
                c = c.push(super::view::warning(format!("{reason} {}", t("sourcesV4.dialog.noRestorePointAsk")), p));
            }
            _ => {
                c = c.push(label(t(body), 13.0, p.text_secondary));
                c = c.push(label(t("sourcesV4.dialog.adminNote"), 12.0, p.text_muted));
            }
        }
        let confirm = if d.busy() {
            t("sourcesV4.dialog.working")
        } else if d.state == State::Consent {
            t("sourcesV4.dialog.continueWithout")
        } else {
            t(confirm)
        };
        (t("sourcesV4.dialog.cancel"), t("sourcesV4.dialog.close"), confirm)
    };
    if let Some(note) = d.note {
        c = c.push(label(t(note), 12.0, p.text_secondary));
    }
    if let Some(e) = &d.error {
        c = c.push(label(e.as_str(), 12.0, p.danger));
    }
    let mut buttons = row![ghost(
        if d.state == State::Done { close } else { cancel },
        13.0,
        true,
        (!d.busy()).then_some(Msg::Close),
        p
    )]
    .spacing(10);
    if d.state != State::Done {
        let action = (!d.busy()).then_some(Msg::Confirm);
        buttons = buttons.push(if d.kind == Kind::Store || d.state == State::Consent {
            crate::applications::widgets::remove(confirm, Msg::Confirm, p)
        } else {
            primary(confirm, action, p)
        });
    }
    c = c.push(container(buttons).align_right(Length::Fill));
    let glass = ctx.glass;
    container(c)
        .padding(24)
        .max_width(460)
        .width(Length::Fill)
        .style(move |_| container::Style { border: Border { radius: 16.0.into(), ..glass.border }, ..glass })
        .into()
}
