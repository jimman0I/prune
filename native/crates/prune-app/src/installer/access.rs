//! What the screen says to a screen reader: the words the page draws, and the
//! same messages.
use prune_core::i18n::FluentValue;

use prune_core::popular::Category;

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
    let item = Item::check(said, toggled, free.then(|| Msg::Tick(one.package.clone())));
    item.recommended(one.recommended().then(|| c.t("guide.recommended")))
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
        let written = (!s.installing()).then(|| Msg::Query(String::new()));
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
    if s.browsing() && !s.ran() {
        return popular(s, c, out);
    }
    if s.kind == Kind::Install {
        out.push(Item::button(c.t("features.back"), (!s.installing()).then_some(Msg::Back)));
    }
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
        if let Some(on) = s.advice() {
            out.push(Item::button(c.t("guide.recommended"), on.then_some(Msg::Recommended)));
        }
        out.push(Item::button(c.t("installer.tickAll"), free.then_some(Msg::TickAll)));
        out.push(Item::button(words::install(s, c), (ready && s.chosen() > 0).then_some(Msg::Ask)));
    }
    out.extend(s.rows.iter().take(MAX_ROWS).map(|r| entry(s, r, c)));
    out
}

/// What is chosen, the categories and each app as a box to tick.
fn popular(s: &Installer, c: &Ctx, mut out: Vec<Item<Msg>>) -> Vec<Item<Msg>> {
    if s.asking {
        out.push(Item::live(words::ask(s, c)));
        out.push(Item::button(c.t("installer.cancel"), Some(Msg::Cancel)));
        out.push(Item::button(words::install(s, c), Some(Msg::Install)));
        out.extend(s.rows.iter().take(MAX_ROWS).map(|r| entry(s, r, c)));
        return out;
    }
    let chosen = s.rows.iter().any(|r| r.picked).then_some(Msg::Clear);
    out.push(Item::button(c.t("applications.clearSelection"), chosen));
    out.push(Item::button(words::install(s, c), (s.ready() && s.chosen() > 0).then_some(Msg::Ask)));
    out.push(Item::radio(c.t("applications.filters.all"), s.category.is_none(), Some(Msg::Category(None))));
    for one in Category::ALL {
        out.push(Item::radio(c.t(one.key()), s.category == Some(one), Some(Msg::Category(Some(one)))));
    }
    let mut any = false;
    for category in Category::ALL {
        let (apps, fold) = s.shown(category);
        if !apps.is_empty() {
            any = true;
            out.push(Item::text(c.t(category.key())));
        }
        for app in apps {
            let chosen = s.rows.iter().find(|r| r.package.id == app.id && r.picked);
            let said = match chosen {
                Some(one) => {
                    format!("{}, {}", app.name, words::status(one, c).unwrap_or_else(|| words::facts(one, c)))
                }
                None => app.name.to_owned(),
            };
            let toggled = if chosen.is_some() { Toggled::True } else { Toggled::False };
            out.push(Item::check(said, toggled, s.ready().then(|| Msg::Pick(app.package()))));
        }
        if let Some(fold) = fold {
            out.push(Item::button(words::fold(fold, c), Some(Msg::Unfold(category))));
        }
    }
    if !any {
        out.push(Item::text(c.t("installer.none")));
    }
    out
}
