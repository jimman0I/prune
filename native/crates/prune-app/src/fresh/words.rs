//! The sentences the screen and the reader share.
use super::{Fresh, Msg, Step};
use crate::disk_map::Ctx;

pub fn name(id: &str, c: &Ctx) -> String {
    c.t(&format!("freshSetup.tweak.{id}"))
}

pub fn what(id: &str, c: &Ctx) -> String {
    c.t(&format!("freshSetup.about.{id}"))
}

/// Why it cannot be ticked, if it cannot, and the button to take it back.
pub fn standing(s: &Fresh, id: &'static str, c: &Ctx) -> (Option<String>, Option<(String, Msg)>) {
    let done = s.done.iter().any(|d| d == id);
    if s.journal.applied(id) {
        return (Some(c.t("freshSetup.applied")), Some((c.t("freshSetup.undo"), Msg::Undo(id))));
    }
    (done.then(|| c.t("freshSetup.already")), None)
}

/// What the review lists, a line each.
pub fn listed(s: &Fresh, c: &Ctx) -> Vec<String> {
    let tweaks = prune_core::fresh_setup::TWEAKS.iter().filter(|t| s.ticked.iter().any(|i| i == t.id));
    let mut out: Vec<String> = tweaks.map(|t| name(t.id, c)).collect();
    let apps = s.extras.iter().flatten().filter(|e| s.apps.contains(&e.full_name));
    out.extend(apps.map(|e| c.ta("freshSetup.remove", &[("name", e.name.clone().into())])));
    out
}

/// The sentences under that list, and the buttons: words and message.
pub fn review(s: &Fresh, c: &Ctx) -> (Vec<String>, Vec<(String, Option<Msg>)>) {
    let back = (c.t("freshSetup.back"), Some(Msg::Back));
    let apply = |key: &str, msg: Msg| (c.t(key), Some(msg));
    let mut said = Vec::new();
    if !s.apps.is_empty() {
        said.push(c.t("freshSetup.appsNote"));
    }
    let buttons = match &s.step {
        Step::NoPoint(why) => {
            said.push(c.t("freshSetup.noPoint"));
            said.push(why.clone());
            vec![apply("freshSetup.applyAnyway", Msg::ApplyAnyway), back]
        }
        Step::Working => {
            said.push(c.t("freshSetup.working"));
            Vec::new()
        }
        _ if c.elevated => {
            said.push(c.t("freshSetup.pointFirst"));
            vec![apply("freshSetup.apply", Msg::Apply { elevated: true }), back]
        }
        _ => {
            said.push(c.t("freshSetup.needsAdmin"));
            vec![apply("freshSetup.applyAnyway", Msg::Apply { elevated: false }), back]
        }
    };
    (said, buttons)
}
