//! What the screen says to a screen reader: the words the page draws, and the
//! same messages.
use accesskit::Toggled;
use prune_core::fresh_setup::{Group, TWEAKS, Tweak, recommended_app};

use super::{Fresh, Msg, Step, words};
use crate::access::Item;
use crate::admin_restart;
use crate::disk_map::Ctx;

fn toggled(on: bool) -> Toggled {
    if on { Toggled::True } else { Toggled::False }
}

pub fn page(s: &Fresh, c: &Ctx) -> Vec<Item<Msg>> {
    let about = (!c.folded).then(|| Item::text(c.t("freshSetup.subtitle")));
    let mut out: Vec<_> = about.into_iter().collect();
    out.push(Item::text(c.t("freshSetup.later")));
    if s.step != Step::Choose {
        out.push(Item::text(c.t("freshSetup.check")));
        out.extend(words::listed(s, c).into_iter().map(Item::text));
        let (said, buttons) = words::review(s, c);
        out.extend(said.into_iter().map(Item::live));
        out.extend(buttons.into_iter().map(|(word, msg)| Item::button(word, msg)));
        if !c.elevated && s.step == Step::Review {
            out.extend(admin_restart::access(&s.restart, c.catalog, Msg::Restart));
        }
        return out;
    }
    out.extend(s.failed.iter().cloned().map(Item::live));
    if c.folded {
        let done = s.extras.is_some() && !words::offers(s);
        out.push(Item::text(c.t(if done { "freshSetup.simpleDone" } else { "freshSetup.simple" })));
        if words::offers(s) {
            out.push(Item::button(c.t("guide.recommended"), Some(Msg::Quick)));
        }
        for tweak in TWEAKS.iter().filter(|t| s.journal.applied(t.id)) {
            setting(s, c, tweak, &mut out);
        }
        return out;
    }
    let count = s.ticked.len() + s.apps.len();
    let go = c.ta("freshSetup.review", &[("count", (count as i64).into())]);
    out.push(Item::field(c.t("freshSetup.filter"), s.filter.clone(), Some(Msg::Filter(String::new()))));
    if words::offers(s) {
        out.push(Item::button(c.t("guide.recommended"), Some(Msg::Recommended)));
    }
    out.push(Item::button(c.t("applications.clearSelection"), (count > 0).then_some(Msg::Clear)));
    out.push(Item::button(go, (count > 0).then_some(Msg::Review)));
    for group in Group::ALL {
        let tweaks: Vec<_> = words::in_group(s, group, c).collect();
        if tweaks.is_empty() {
            continue;
        }
        out.push(Item::text(words::group(group, c)));
        if group == Group::Deep {
            out.push(Item::text(c.t("freshSetup.deepNote")));
            if !words::filtering(s) {
                out.push(Item::button(words::deep(s, c), Some(Msg::Deep)));
            }
        }
        if words::open(s, group) {
            for tweak in tweaks {
                setting(s, c, tweak, &mut out);
            }
        }
    }
    if !words::filtering(s) || s.extras.iter().flatten().any(|e| s.matches(&[&e.name])) {
        out.push(Item::text(c.t("freshSetup.apps")));
    }
    match &s.extras {
        None => out.push(Item::live(c.t("freshSetup.looking"))),
        Some(extras) if extras.is_empty() => out.push(Item::text(c.t("freshSetup.noApps"))),
        Some(extras) => {
            for extra in extras.iter().filter(|e| s.matches(&[&e.name])) {
                let msg = Msg::TickApp(extra.full_name.clone());
                let mut said = extra.name.clone();
                if recommended_app(&extra.full_name) {
                    said = format!("{said}, {}", c.t("guide.recommended"));
                }
                out.push(Item::check(said, toggled(s.apps.contains(&extra.full_name)), Some(msg)));
            }
        }
    }
    out.push(Item::text(c.t("freshSetup.installer")));
    if words::undo_waits(s, c) {
        out.extend(admin_restart::access(&s.restart, c.catalog, Msg::Restart));
    }
    out
}

fn setting(s: &Fresh, c: &Ctx, tweak: &'static Tweak, out: &mut Vec<Item<Msg>>) {
    let (note, undo) = words::standing(s, tweak.id, c);
    let free = !s.done.iter().any(|d| d == tweak.id);
    let ticked = s.ticked.iter().any(|t| t == tweak.id);
    let mut said = format!("{}. {}", words::name(tweak.id, c), words::what(tweak.id, c));
    if tweak.recommended {
        said = format!("{said} {}", c.t("guide.recommended"));
    }
    if tweak.group == Group::Deep {
        said = format!("{}: {said}", c.t("freshSetup.careful"));
    }
    out.push(Item::check(said, toggled(ticked), free.then_some(Msg::Tick(tweak.id))));
    out.extend(note.map(Item::text));
    if let Some((word, msg)) = undo {
        out.push(Item::button(format!("{word}: {}", words::name(tweak.id, c)), Some(msg)));
    }
}
