//! What the screen says to a screen reader: the words the page draws, and the
//! same messages.
use prune_core::i18n::FluentValue;

use super::state::{Installer, Kind, Msg, Row, Status};
use super::words;
use accesskit::Toggled;

use crate::access::{Item, MAX_ROWS};
use crate::disk_map::Ctx;

fn entry(s: &Installer, one: &Row, c: &Ctx) -> Item<Msg> {
    let free = !s.installing() && one.tickable();
    let toggled = if one.ticked { Toggled::True } else { Toggled::False };
    let parts = [
        Some(one.package.name.clone()),
        Some(words::facts(one, c)),
        Some(one.package.source.name().to_owned()),
        (!c.folded && one.package.name != one.package.id).then(|| one.package.id.clone()),
        words::status(one, c),
    ];
    let said = parts.into_iter().flatten().collect::<Vec<_>>().join(", ");
    Item::check(said, toggled, free.then(|| Msg::Tick(one.package.clone())))
}

pub fn page(s: &Installer, c: &Ctx) -> Vec<Item<Msg>> {
    let ready = s.ready();
    let line = match s.kind {
        Kind::Install => "installer.subtitle",
        Kind::Update => "updates.subtitle",
    };
    let mut out = vec![Item::text(c.t(line))];
    let problem = s.problem.clone().map(|why| c.ta("installer.error", &[("error", FluentValue::from(why))]));
    out.push(Item::live(problem.unwrap_or_default()));
    if s.kind == Kind::Update {
        out.push(Item::button(c.t("updates.check"), (ready && !s.searching).then_some(Msg::Check)));
    } else {
        let written = ready.then(|| Msg::Query(String::new()));
        out.push(Item::field(c.t("installer.search"), s.query.clone(), written));
        let find = (ready && !s.query.trim().is_empty()).then_some(Msg::Search);
        out.push(Item::button(c.t("installer.find"), find));
        let file = ready && !s.filing;
        out.push(Item::button(c.t("installer.open"), file.then_some(Msg::Open)));
        if !c.folded {
            out.push(Item::button(c.t("installer.save"), file.then_some(Msg::Save)));
        }
    }
    // Always there, so that a change in it is read as one.
    out.push(Item::live(words::news(s, c)));
    if s.rows.is_empty() {
        return out;
    }
    if s.installing() {
        let waiting = s.rows.iter().any(|r| r.status == Status::Waiting);
        out.push(Item::button(c.t("installer.stop"), waiting.then_some(Msg::Stop)));
    } else if s.asking {
        out.push(Item::live(words::ask(s, c)));
        out.push(Item::button(c.t("installer.cancel"), Some(Msg::Cancel)));
        out.push(Item::button(words::install(s, c), Some(Msg::Install)));
    } else {
        let free = s.rows.iter().any(|r| r.tickable() && !r.ticked);
        out.push(Item::button(c.t("installer.tickAll"), free.then_some(Msg::TickAll)));
        out.push(Item::button(words::install(s, c), (ready && s.chosen() > 0).then_some(Msg::Ask)));
    }
    out.extend(s.rows.iter().take(MAX_ROWS).map(|r| entry(s, r, c)));
    out
}
