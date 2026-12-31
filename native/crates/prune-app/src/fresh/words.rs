//! The sentences the screen and the reader share.
use prune_core::fresh_setup::{Group, TWEAKS, Tweak, needs_admin};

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
        if !c.elevated && needs_admin(id) {
            return (Some(c.t("freshSetup.undoAdmin")), None);
        }
        return (Some(c.t("freshSetup.applied")), Some((c.t("freshSetup.undo"), Msg::Undo(id))));
    }
    (done.then(|| c.t("freshSetup.already")), None)
}

/// What the review lists, a line each.
pub fn listed(s: &Fresh, c: &Ctx) -> Vec<String> {
    let tweaks = TWEAKS.iter().filter(|t| s.ticked.iter().any(|i| i == t.id));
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
        _ if !c.elevated && s.wants_admin() => {
            said.push(c.t("freshSetup.adminSome"));
            vec![back]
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

/// Whether something Prune applied can only be taken back as administrator.
pub fn undo_waits(s: &Fresh, c: &Ctx) -> bool {
    !c.elevated && s.journal.0.iter().any(|e| needs_admin(&e.id))
}

/// The settings of one group that the filter keeps, each with its words.
pub fn in_group<'a>(s: &'a Fresh, group: Group, c: &'a Ctx) -> impl Iterator<Item = &'static Tweak> + 'a {
    let kept = move |t: &&Tweak| t.group == group && s.offered(t) && s.matches(&[&name(t.id, c), &what(t.id, c)]);
    TWEAKS.iter().filter(kept)
}

/// Whether there is something for Recommended to tick: not before this PC has
/// been looked at.
pub fn offers(s: &Fresh) -> bool {
    let (tweaks, apps) = s.advice();
    s.extras.is_some() && !(tweaks.is_empty() && apps.is_empty())
}

/// Whether something is being looked for.
pub fn filtering(s: &Fresh) -> bool {
    !s.filter.trim().is_empty()
}

/// The deep changes are folded away until asked for, or looked for.
pub fn open(s: &Fresh, group: Group) -> bool {
    group != Group::Deep || s.deep || filtering(s)
}

pub fn group(group: Group, c: &Ctx) -> String {
    c.t(&format!("freshSetup.group.{}", group.key()))
}

/// The word on the button that shows or hides the deep changes.
pub fn deep(s: &Fresh, c: &Ctx) -> String {
    c.t(if s.deep { "freshSetup.hideDeep" } else { "freshSetup.showDeep" })
}
