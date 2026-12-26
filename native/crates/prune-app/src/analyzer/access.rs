//! What the screen says to a screen reader: the words the page draws, and the
//! same messages.
use super::{Analyzer, Msg, words};
use crate::access::Item;
use crate::admin_restart;
use crate::disk_map::Ctx;

pub fn page(s: &Analyzer, c: &Ctx) -> Vec<Item<Msg>> {
    let mut out = vec![Item::text(c.t("gameAnalyzer.subtitle"))];
    if !c.elevated {
        out.push(Item::text(c.t("gameAnalyzer.needsAdmin")));
        out.extend(admin_restart::access(&s.restart, c.catalog, Msg::Restart));
    } else if s.busy {
        out.push(Item::live(words::counting(s, c)));
        out.push(Item::button(c.t("quarantine.cancel"), Some(Msg::Cancel)));
    } else {
        out.push(Item::button(c.t("gameAnalyzer.record"), Some(Msg::Record)));
    }
    if let Some(why) = &s.failed {
        out.push(Item::live(why.clone()));
    }
    let Some(capture) = &s.capture else { return out };
    let Some(program) = s.program() else {
        out.push(Item::live(c.t("gameAnalyzer.noFrames")));
        return out;
    };
    if capture.seen.len() > 1 {
        for (i, seen) in capture.seen.iter().enumerate().take(6) {
            out.push(Item::radio(seen.name.clone(), i == s.chosen, Some(Msg::Choose(i))));
        }
    }
    out.push(Item::text(program.name.clone()));
    out.extend(words::limiting(s, c).map(Item::live));
    out.extend(words::measured(s, c).into_iter().map(Item::text));
    out.push(Item::text(c.t("gameAnalyzer.tweaks")));
    for tweak in s.offered() {
        let (lines, button) = words::standing(s, tweak, c);
        out.push(Item::text(format!("{}. {}", c.t(words::name(tweak)), c.t(words::what(tweak)))));
        out.extend(lines.into_iter().map(Item::text));
        if let Some((word, msg)) = button {
            out.push(Item::button(format!("{word}: {}", c.t(words::name(tweak))), Some(msg)));
        }
    }
    out
}
