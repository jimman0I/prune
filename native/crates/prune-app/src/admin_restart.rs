//! "Restart Prune as administrator", and how it went (3.x
//! `AdminRestartButton.jsx` and `useAdminAccess.js`).
//!
//! One piece shared by every screen that can make use of it: Hunter's
//! "unreadable window" result now, the Disk Map's drive chooser and Deep Clean
//! later. A screen keeps one [`AdminRestart`], shows [`view`] only while Prune
//! is known not to be elevated, and turns [`AdminRestart::finished`]'s answer
//! into a quit.
//!
//! A declined prompt is an answer, not an error: nothing changed, and it says
//! so. The words are the Disk Map's, which asks the same question.
use iced::Element;
use iced::widget::column;
use prune_core::i18n::{Catalog, FluentValue};
use prune_core::relaunch::RestartOutcome;

use crate::applications::widgets::ghost;
use crate::theme::Palette;
use crate::uninstall::view::label;

/// Why a restart did not happen.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Failure {
    /// The Windows prompt was declined.
    Declined,
    Failed(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AdminRestart {
    /// The request is out: the button is off and the dialog cannot be closed
    /// while the Windows prompt is open.
    pub restarting: bool,
    pub failure: Option<Failure>,
}

impl AdminRestart {
    /// A press. `false` when one is already running: two clicks must not raise
    /// two prompts or start two elevated copies.
    pub fn begin(&mut self) -> bool {
        if self.restarting {
            return false;
        }
        self.failure = None;
        self.restarting = true;
        true
    }

    /// The request's answer. `true` means the elevated copy is starting and
    /// the app should quit; the button then stays on "Restarting…".
    pub fn finished(&mut self, outcome: RestartOutcome) -> bool {
        match outcome {
            RestartOutcome::Started => true,
            RestartOutcome::Declined => {
                self.restarting = false;
                self.failure = Some(Failure::Declined);
                false
            }
            RestartOutcome::Failed(why) => {
                self.restarting = false;
                self.failure = Some(Failure::Failed(why));
                false
            }
        }
    }
}

/// The button and, under it, how the last try went. Shown by the caller only
/// once Prune is known not to be running as administrator already.
pub fn view<'a, M: Clone + 'a>(
    state: &'a AdminRestart,
    catalog: &'a Catalog,
    p: &'static Palette,
    on_press: M,
) -> Element<'a, M> {
    let press = (!state.restarting).then_some(on_press);
    column![ghost(word(state, catalog), 12.0, true, press, p)]
        .push(said(state, catalog).map(|words| label(words, 12.5, p.warning)))
        .spacing(8)
        .into()
}

/// What the button says.
pub fn word(state: &AdminRestart, catalog: &Catalog) -> String {
    catalog
        .t(if state.restarting { "diskMapV3.elevation.restarting" } else { "diskMapV3.elevation.restartButton" }, &[])
}

/// Why the last try came to nothing.
pub fn said(state: &AdminRestart, catalog: &Catalog) -> Option<String> {
    Some(match state.failure.as_ref()? {
        Failure::Declined => catalog.t("diskMapV3.elevation.restartDeclined", &[]),
        Failure::Failed(why) => {
            catalog.t("diskMapV3.elevation.restartFailed", &[("a", FluentValue::from(why.as_str()))])
        }
    })
}

/// The same for a screen reader: how the last try went, then the button.
pub fn access<M: Clone>(state: &AdminRestart, catalog: &Catalog, on_press: M) -> Vec<crate::access::Item<M>> {
    use crate::access::Item;
    let press = (!state.restarting).then_some(on_press);
    vec![Item::live(said(state, catalog).unwrap_or_default()), Item::button(word(state, catalog), press)]
}
