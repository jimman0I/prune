//! What the screen says to a screen reader: the words the page draws, and the
//! same messages.
use accesskit::Toggled;

use super::{Msg, Sheet, page, words};
use crate::access::Item;
use crate::disk_map::Ctx;

pub fn page(s: &Sheet, c: &Ctx) -> Vec<Item<Msg>> {
    let mut out = vec![Item::text(c.t("storageReport.subtitle")), Item::text(c.t("storageReport.look"))];
    for (name, root) in page::targets(s) {
        let picked = root == s.root;
        out.push(Item::radio(name, picked, Some(Msg::Target(root))));
    }
    out.push(Item::button(c.t("storageReport.choose"), Some(Msg::Browse)));
    if s.busy {
        out.push(Item::live(c.t("storageReport.reading")));
        out.push(Item::button(c.t("quarantine.cancel"), Some(Msg::Cancel)));
    } else {
        out.push(Item::button(c.t("storageReport.make"), Some(Msg::Make)));
    }
    if let Some(why) = &s.failed {
        out.push(Item::live(c.ta("storageReport.failed", &[("error", why.clone().into())])));
    }
    let Some(report) = words::page(s, c) else { return out };
    out.push(Item::text(report.title));
    for (at, section) in report.sections.into_iter().enumerate() {
        out.push(Item::text(section.title));
        out.extend(section.rows.into_iter().map(Item::text));
        if at == 3 && s.report.as_ref().is_some_and(|r| r.safe_places > 0) {
            out.push(Item::button(c.t("storageReport.openDeepClean"), Some(Msg::DeepClean)));
        }
    }
    let ticked = if s.hide { Toggled::True } else { Toggled::False };
    out.push(Item::check(c.t("storageReport.hide"), ticked, Some(Msg::Hide(!s.hide))));
    out.push(Item::text(c.t("storageReport.hideHint")));
    out.push(Item::button(c.t("storageReport.save"), Some(Msg::Save)));
    out.push(Item::button(c.t("storageReport.copy"), Some(Msg::Copy)));
    if s.copied {
        out.push(Item::live(c.t("storageReport.copied")));
    }
    if let Some(path) = &s.saved {
        out.push(Item::live(c.ta("storageReport.saved", &[("path", path.clone().into())])));
        out.push(Item::button(c.t("storageReport.show"), Some(Msg::Show)));
    }
    out
}
