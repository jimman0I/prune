//! What the screen says to a screen reader: the words the page draws, and the
//! same messages.
use accesskit::Toggled;

use super::state::{Msg, Restore};
use super::words;
use crate::access::{Item, MAX_ROWS};
use crate::disk_map::Ctx;

pub fn page(s: &Restore, c: &Ctx) -> Vec<Item<Msg>> {
    let mut out = vec![Item::text(c.t("restore.subtitle"))];
    // Always there, so that a change in it is read as one.
    out.push(Item::live(words::news(s, c)));
    let free = !s.busy;
    if s.found.is_none() {
        out.push(Item::text(c.t("restore.needsAdmin")));
        out.push(Item::button(c.t("restore.show"), free.then_some(Msg::Show)));
        return out;
    }
    out.push(Item::button(c.t("brokenShortcuts.refresh"), free.then_some(Msg::Show)));
    out.extend(s.found.iter().flat_map(|a| &a.storage).map(|one| Item::text(words::space(one, c))));
    if s.points().is_empty() {
        return out;
    }
    if s.asking {
        out.push(Item::text(words::ask(s, c)));
        out.push(Item::button(c.t("quarantine.cancel"), Some(Msg::Cancel)));
        out.push(Item::button(words::delete(s, c), Some(Msg::Delete)));
    } else {
        let go = (free && !s.ticked.is_empty()).then_some(Msg::Ask);
        out.push(Item::button(words::delete(s, c), go));
    }
    out.extend(s.points().iter().take(MAX_ROWS / 2).map(|point| {
        let said = format!("{}, {}", point.description, words::made(point));
        let toggled = if s.ticked.contains(&point.sequence) { Toggled::True } else { Toggled::False };
        Item::check(said, toggled, free.then_some(Msg::Tick(point.sequence)))
    }));
    out
}
