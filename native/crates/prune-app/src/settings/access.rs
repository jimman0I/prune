//! What Settings says to a screen reader: the same blocks the page draws.

use super::blocks::IconChoice;
use super::blocks::{Block, Check, Choice, Control, Entry, Pick, Press, Row, Swatch};
use super::state::{Msg, SettingsPage, Tab};
use super::tabs::{Ctx, panels};
use crate::access::Item;
use crate::admin_restart;

/// A list this short is read as it stands; a longer one is unfolded first.
const SHORT: usize = 7;

pub fn page(s: &SettingsPage, c: &Ctx) -> Vec<Item<Msg>> {
    let tabs = Tab::ALL
        .into_iter()
        .map(|t| Item::radio(c.t(&format!("settings.tabs.{}", t.key())), t == s.tab, Some(Msg::Show(t))));
    let mut out = vec![Item::group(c.t("settings.title"), tabs.collect())];
    let error = s.save_error.as_ref().map(|why| c.with("settings.saveError", why));
    out.push(Item::live(error.unwrap_or_default()));
    for panel in panels(s, c) {
        panel.0.iter().for_each(|(_, block)| said(block, s, c, &mut out));
    }
    out
}

fn button(b: &Press) -> Item<Msg> {
    Item::button(b.word.clone(), b.press.clone())
}

fn radio(o: &Choice) -> Item<Msg> {
    Item::radio(o.word.clone(), o.on, Some(o.msg.clone())).about(o.about.clone()).recommended(o.mark.clone())
}

fn pick(p: &Pick, s: &SettingsPage, name: &str) -> Vec<Item<Msg>> {
    let all = || Item::group(name, p.choices.iter().map(radio).collect());
    if p.choices.len() <= SHORT {
        return vec![all()];
    }
    let open = s.unfolded == Some(p.id);
    let now = p.choices.iter().find(|o| o.on).map(|o| o.word.as_str()).unwrap_or_default();
    let mut out = vec![Item::button(name, Some(Msg::Unfold(p.id))).about(now).open(open)];
    out.extend(open.then(all));
    out
}

fn row(r: &Row, s: &SettingsPage, out: &mut Vec<Item<Msg>>) {
    let about = r.about.iter().map(|(words, _)| words.as_str()).collect::<Vec<_>>().join(" ");
    let texts = |out: &mut Vec<Item<Msg>>| {
        out.extend([r.title.as_str(), about.as_str()].into_iter().filter(|w| !w.is_empty()).map(Item::text));
    };
    match &r.control {
        None => texts(out),
        Some(Control::Switch { on, press, .. }) => {
            out.push(Item::check(r.title.clone(), (*on).into(), press.clone()).about(about));
        }
        Some(Control::Pick(p)) => {
            texts(out);
            out.extend(pick(p, s, &p.name));
        }
        Some(Control::Number { slot, name, value, unit, .. }) => {
            texts(out);
            let field = Item::field(name.clone(), value.clone(), Some(Msg::Type(*slot, value.clone())));
            out.push(field.about(unit.clone()));
        }
        Some(Control::Buttons(all)) => {
            texts(out);
            out.extend(all.iter().map(button));
        }
        Some(Control::With(before, then)) => {
            out.push(button(before).about(r.title.clone()));
            if let Control::Switch { on, press, .. } = then.as_ref() {
                out.push(Item::check(r.title.clone(), (*on).into(), press.clone()).about(about));
            }
        }
        Some(Control::Chips(all) | Control::Radios(all)) => {
            out.push(Item::group(r.title.clone(), all.iter().map(radio).collect()).about(about));
        }
    }
}

fn entry(e: &Entry) -> [Item<Msg>; 2] {
    let words = [&e.badge, &e.words, &e.about].into_iter().filter(|w| !w.is_empty()).cloned();
    [Item::text(words.collect::<Vec<_>>().join(", ")), Item::button(e.remove.0.clone(), Some(e.remove.1.clone()))]
}

fn check(k: &Check) -> Vec<Item<Msg>> {
    let about = [&k.about, &k.badge, &k.end].into_iter().filter(|w| !w.is_empty()).cloned().collect::<Vec<_>>();
    let mut out = vec![Item::check(k.name.clone(), k.on.into(), Some(k.press.clone())).about(about.join(", "))];
    out.extend(k.remove.as_ref().map(|(word, msg)| Item::button(word.clone(), Some(msg.clone()))));
    out
}

fn said(block: &Block, s: &SettingsPage, c: &Ctx, out: &mut Vec<Item<Msg>>) {
    match block {
        Block::Heading(words) | Block::Name(words) | Block::Warn(words) => out.push(Item::text(words.clone())),
        Block::Swatches { name, all } => {
            let one = |s: &Swatch| Item::radio(s.word.clone(), s.on, Some(s.msg.clone()));
            out.push(Item::group(name.clone(), all.iter().map(one).collect()));
        }
        Block::Icons { name, all } => {
            let one = |i: &IconChoice| Item::radio(i.word.clone(), i.on, Some(i.msg.clone()));
            out.push(Item::group(name.clone(), all.iter().map(one).collect()));
        }
        // Dragging is for a pointer; the two buttons do the same.
        Block::Tabs(lines) => {
            for line in lines {
                out.push(Item::check(line.name.clone(), line.on.into(), Some(line.flip.clone())));
                for (said, msg) in line.moves.iter().flatten() {
                    out.push(Item::button(said.clone(), msg.clone()));
                }
            }
        }
        // The box above takes any colour; the sliders are for a pointer.
        Block::Channels { .. } => {}
        Block::Rule => {}
        Block::Text { words, live, .. } => {
            out.push(if *live { Item::live(words.clone()) } else { Item::text(words.clone()) });
        }
        Block::Row(r) => row(r, s, out),
        Block::Bullets(all) => out.extend(all.iter().map(|w| Item::text(w.clone()))),
        Block::Radios { name, choices } => {
            out.push(Item::group(name.clone(), choices.iter().map(radio).collect()));
        }
        Block::Field { slot, name, placeholder, value, button: add, .. } => {
            let field = Item::field(name.clone(), value.clone(), Some(Msg::Type(*slot, value.clone())));
            out.push(if placeholder == name { field } else { field.about(placeholder.clone()) });
            out.extend(add.as_ref().map(button));
        }
        Block::Picks(fields) => {
            for (name, picks) in fields {
                picks.iter().for_each(|p| out.extend(pick(p, s, name)));
            }
        }
        Block::Buttons(all) => out.extend(all.iter().map(button)),
        Block::Boxes(all) | Block::Frame(all) => out.extend(all.iter().flat_map(entry)),
        Block::CheckFrame(all) | Block::CheckBoxes(all) => {
            out.extend(all.iter().take(crate::access::MAX_ROWS).flat_map(check));
        }
        Block::Step { name, detail, passed } => {
            let how = c.t(if *passed { "settings.sandboxTest.allPassed" } else { "settings.sandboxTest.failed" });
            // One step is not "all": only a failure is worth the words.
            let how = if *passed { String::new() } else { format!("{how}: ") };
            out.push(Item::text(format!("{how}{name}. {detail}")));
        }
        Block::Restart => {
            let word = admin_restart::word(&s.restart, c.app.catalog);
            out.push(Item::button(word, (!s.restart.restarting).then_some(Msg::RestartAdmin)));
            out.push(Item::live(admin_restart::said(&s.restart, c.app.catalog).unwrap_or_default()));
        }
    }
}
