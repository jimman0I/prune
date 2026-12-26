//! What the screen says to a screen reader: the words the page draws, and the
//! same messages.
use accesskit::Toggled;
use prune_core::fresh_setup::TWEAKS;

use super::{Fresh, Msg, Step, words};
use crate::access::Item;
use crate::admin_restart;
use crate::disk_map::Ctx;

fn toggled(on: bool) -> Toggled {
    if on { Toggled::True } else { Toggled::False }
}

pub fn page(s: &Fresh, c: &Ctx) -> Vec<Item<Msg>> {
    let mut out = vec![Item::text(c.t("freshSetup.subtitle")), Item::text(c.t("freshSetup.later"))];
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
    out.push(Item::text(c.t("freshSetup.windows")));
    for tweak in &TWEAKS {
        let (note, undo) = words::standing(s, tweak.id, c);
        let free = !s.done.iter().any(|d| d == tweak.id);
        let ticked = s.ticked.iter().any(|t| t == tweak.id);
        let said = format!("{}. {}", words::name(tweak.id, c), words::what(tweak.id, c));
        out.push(Item::check(said, toggled(ticked), free.then_some(Msg::Tick(tweak.id))));
        out.extend(note.map(Item::text));
        if let Some((word, msg)) = undo {
            out.push(Item::button(format!("{word}: {}", words::name(tweak.id, c)), Some(msg)));
        }
    }
    out.push(Item::text(c.t("freshSetup.apps")));
    match &s.extras {
        None => out.push(Item::live(c.t("freshSetup.looking"))),
        Some(extras) if extras.is_empty() => out.push(Item::text(c.t("freshSetup.noApps"))),
        Some(extras) => {
            for extra in extras {
                let msg = Msg::TickApp(extra.full_name.clone());
                out.push(Item::check(extra.name.clone(), toggled(s.apps.contains(&extra.full_name)), Some(msg)));
            }
        }
    }
    out.push(Item::text(c.t("freshSetup.installer")));
    let count = s.ticked.len() + s.apps.len();
    let go = c.ta("freshSetup.review", &[("count", (count as i64).into())]);
    out.push(Item::button(go, (count > 0).then_some(Msg::Review)));
    out
}
