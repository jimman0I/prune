//! Removing what has no uninstaller of its own: a Store app (3.x
//! `StoreRemoveDialog.jsx`), and a Chocolatey package, a Windows feature or
//! an update (3.x `SourceRemovalDialog.jsx`, with its second question when
//! no restore point could be made).
use iced::widget::{column, container, row, text};
use iced::{Alignment, Border, Element, Length};
use prune_core::i18n::{Catalog, FluentValue};
use prune_core::programs::model::{Program, Source};
use prune_core::uninstall::sources::SourceOutcome;
use serde_json::{Value, json};

use super::view::label;
use super::view::{Ctx, primary};
use crate::applications::widgets::{ghost, mono_label, plain};
use crate::deep_clean::motion::slide;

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

impl Kind {
    /// The question's heading, what it means, and the button that says yes.
    fn keys(self) -> [&'static str; 3] {
        match self {
            Kind::Store => [
                "applications.storeRemoveDialog.heading",
                "applications.storeRemoveDialog.body",
                "applications.storeRemoveDialog.removeApp",
            ],
            Kind::Feature => {
                ["sourcesV4.dialog.featureHeading", "sourcesV4.dialog.featureBody", "sourcesV4.dialog.confirmFeature"]
            }
            Kind::Update => {
                ["sourcesV4.dialog.updateHeading", "sourcesV4.dialog.updateBody", "sourcesV4.dialog.confirmUpdate"]
            }
            Kind::Chocolatey => {
                ["sourcesV4.dialog.chocoHeading", "sourcesV4.dialog.chocoBody", "sourcesV4.dialog.confirmChoco"]
            }
        }
    }
}

/// The dialog's name, as its heading reads.
pub fn title(d: &SourceRemove, catalog: &Catalog) -> String {
    catalog.t(d.kind.keys()[0], &[("name", FluentValue::from(d.program.name.as_str()))])
}

/// What it means to go on, while that is still the question.
pub(super) fn body(d: &SourceRemove, ctx: &Ctx) -> Vec<String> {
    let mut out = vec![ctx.catalog.t(d.kind.keys()[1], &[])];
    if d.kind != Kind::Store {
        out.push(ctx.catalog.t("sourcesV4.dialog.adminNote", &[]));
    }
    out
}

/// What takes the body's place: that it is done, or that no restore point could
/// be made (`true`). A Store app's dialog keeps its body.
pub(super) fn news(d: &SourceRemove, ctx: &Ctx) -> Option<(String, bool)> {
    let t = |k: &str| ctx.catalog.t(k, &[]);
    match d.state {
        _ if d.kind == Kind::Store => None,
        State::Done if d.restart_needed => Some((t("sourcesV4.dialog.doneRestart"), false)),
        State::Done => Some((t("sourcesV4.dialog.done"), false)),
        State::Consent => {
            let why = FluentValue::from(d.consent_reason.as_str());
            let reason = ctx.catalog.t("sourcesV4.dialog.noRestorePoint", &[("reason", why)]);
            Some((format!("{reason} {}", t("sourcesV4.dialog.noRestorePointAsk")), true))
        }
        _ => None,
    }
}

pub(super) fn confirm_words(d: &SourceRemove, ctx: &Ctx) -> String {
    let key = match (d.busy(), d.kind, d.state) {
        (true, Kind::Store, _) => "applications.storeRemoveDialog.removing",
        (true, ..) => "sourcesV4.dialog.working",
        (_, _, State::Consent) => "sourcesV4.dialog.continueWithout",
        _ => d.kind.keys()[2],
    };
    ctx.catalog.t(key, &[])
}

pub(super) fn close_words(d: &SourceRemove, ctx: &Ctx) -> String {
    let key = match (d.kind == Kind::Store, d.state == State::Done) {
        (true, true) => "applications.storeRemoveDialog.close",
        (true, false) => "applications.storeRemoveDialog.cancel",
        (false, true) => "sourcesV4.dialog.close",
        (false, false) => "sourcesV4.dialog.cancel",
    };
    ctx.catalog.t(key, &[])
}

pub fn view<'a>(d: &'a SourceRemove, ctx: Ctx<'a>) -> Element<'a, Msg> {
    let p = ctx.palette;
    let t = |k: &str| ctx.catalog.t(k, &[]);
    let mut c = column![plain(title(d, ctx.catalog), 15.0).color(p.text_primary)].spacing(12);
    match news(d, &ctx) {
        Some((words, true)) => c = c.push(super::view::warning(words, p)),
        Some((words, false)) => c = c.push(label(words, 13.0, p.success)),
        None => {
            for (i, words) in body(d, &ctx).into_iter().enumerate() {
                let (size, ink) = if i == 0 { (13.0, p.text_secondary) } else { (12.0, p.text_muted) };
                c = c.push(label(words, size, ink));
            }
        }
    }
    if let Some(full) = d.program.package_full_name.as_deref().filter(|_| d.kind == Kind::Store) {
        c = c.push(mono_label(full, 11.5, p.text_muted).wrapping(text::Wrapping::WordOrGlyph));
    }
    if let Some(note) = d.note {
        c = c.push(label(t(note), 12.0, p.text_secondary));
    }
    if let Some(e) = &d.error {
        c = c.push(label(e.as_str(), 12.0, p.danger));
    }
    if d.busy() {
        c = c.push(slide(4.0, p.surface_hover, p.accent_primary));
    }
    let confirm = confirm_words(d, &ctx);
    let mut buttons = row![ghost(close_words(d, &ctx), 13.0, true, (!d.busy()).then_some(Msg::Close), p)]
        .spacing(10)
        .align_y(Alignment::Center);
    if d.state != State::Done {
        let action = (!d.busy()).then_some(Msg::Confirm);
        buttons = buttons.push(if d.kind == Kind::Store || d.state == State::Consent {
            super::view::danger(confirm, 13.0, [9.0, 17.0], action, p)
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
