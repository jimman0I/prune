//! What the screen says to a screen reader: the words the page draws, and the
//! same messages.
use accesskit::Toggled;

use super::{Msg, Similar, words};
use crate::access::Item;
use crate::disk_map::Ctx;

pub fn page(s: &Similar, c: &Ctx) -> Vec<Item<Msg>> {
    let mut out = vec![
        Item::text(c.t("similarPhotos.subtitle")),
        Item::text(s.folder.clone().unwrap_or_else(|| c.t("similarPhotos.noFolder"))),
        Item::button(c.t("storageReport.choose"), Some(Msg::Browse)),
    ];
    if s.busy {
        out.push(Item::live(words::reading(s, c)));
        out.push(Item::button(c.t("quarantine.cancel"), Some(Msg::Cancel)));
    } else {
        out.push(Item::button(c.t("similarPhotos.find"), s.folder.is_some().then_some(Msg::Find)));
    }
    if let Some(why) = &s.failed {
        out.push(Item::live(why.clone()));
    }
    let Some(found) = &s.found else { return out };
    out.extend(words::summary(s, c).into_iter().map(Item::live));
    if found.pairs.is_empty() {
        return out;
    }
    out.push(Item::text(c.t("similarPhotos.hint")));
    if s.asking {
        out.push(Item::text(words::counted("similarPhotos.ask", s, c)));
        out.push(Item::button(c.t("quarantine.cancel"), Some(Msg::Keep)));
        out.push(Item::button(c.t("similarPhotos.moveNow"), Some(Msg::Move)));
    } else {
        let said = words::counted("similarPhotos.move", s, c);
        out.push(Item::button(said, (!s.ticked.is_empty()).then_some(Msg::AskMove)));
    }
    for pair in s.shown() {
        out.push(Item::text(words::alike(pair.score, c)));
        for index in [pair.a, pair.b] {
            let photo = &found.photos[index];
            let about = format!("{}, {}, {}", words::name(photo), words::measure(photo, c), words::folder(photo));
            out.push(Item::text(about));
            let ticked = if s.ticked.contains(&index) { Toggled::True } else { Toggled::False };
            let said = format!("{}: {}", c.t("similarPhotos.pick"), words::name(photo));
            out.push(Item::check(said, ticked, Some(Msg::Choose(index))));
            let show = format!("{}: {}", c.t("storageReport.show"), words::name(photo));
            out.push(Item::button(show, Some(Msg::Show(index))));
        }
    }
    if s.pages() > 1 {
        let back = (s.page > 0).then(|| Msg::Page(s.page - 1));
        let on = (s.page + 1 < s.pages()).then(|| Msg::Page(s.page + 1));
        out.push(Item::button(c.t("similarPhotos.previous"), back));
        out.push(Item::text(words::page_of(s, c)));
        out.push(Item::button(c.t("similarPhotos.next"), on));
    }
    out
}
