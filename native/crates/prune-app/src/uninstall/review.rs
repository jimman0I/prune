//! The leftover review (3.x `LeftoverReview.jsx`): what the scan found, by
//! how sure it is, every path whole (this list decides what gets removed),
//! and the button that removes what is ticked.
use std::collections::{BTreeMap, BTreeSet};

use iced::widget::{Space, button, column, container, row, scrollable, text};
use iced::{Alignment, Background, Border, Element, Length, Padding};
use prune_core::i18n::{FluentValue, count};
use prune_core::leftovers::model::{Confidence, RegistryItem, ScanResult};
use prune_core::programs::view::format_bytes;
use prune_core::removal::model::Destination;

use super::dialog::group_key;
use super::flow::{has_tiers, protected_count, tier_of};
use super::view::Ctx;
use super::view::label;
use crate::applications::widgets::{checkbox, ghost, icon, mono_label, plain};

/// The groups that can be removed; services are listed but never removed.
pub const REMOVABLE: [&str; 3] = ["files", "registryKeys", "scheduledTasks"];
pub(super) const TIERS: [Confidence; 3] = [Confidence::Certain, Confidence::Likely, Confidence::Possible];

/// `(group, index, tier)` of every row in a group that ran and found something.
pub(super) fn rows(scan: &ScanResult) -> Vec<(&'static str, usize, Confidence)> {
    let mut out = Vec::new();
    let mut push = |group: &'static str, ok: bool, tiers: Vec<Option<Confidence>>| {
        if ok {
            out.extend(tiers.into_iter().enumerate().map(|(i, c)| (group, i, tier_of(c))));
        }
    };
    push("files", scan.files.ok, scan.files.items.iter().map(|i| i.confidence).collect());
    push("registryKeys", scan.registry_keys.ok, scan.registry_keys.items.iter().map(|i| i.confidence).collect());
    push("scheduledTasks", scan.scheduled_tasks.ok, scan.scheduled_tasks.items.iter().map(|i| i.confidence).collect());
    if let Some(s) = &scan.services {
        push("services", s.ok, s.items.iter().map(|i| i.confidence).collect());
    }
    out
}

/// The selection keys of one tier's removable rows (`None`: every row).
pub fn tier_keys(scan: &ScanResult, tier: Option<Confidence>) -> Vec<String> {
    rows(scan)
        .into_iter()
        .filter(|(g, _, t)| REMOVABLE.contains(g) && tier.is_none_or(|want| *t == want))
        .map(|(g, i, _)| format!("{g}:{i}"))
        .collect()
}

/// Select all / Clear: offered for more than one row, never for Possible.
pub fn offer_bulk_select(scan: &ScanResult, tier: Option<Confidence>) -> bool {
    tier != Some(Confidence::Possible) && tier_keys(scan, tier).len() > 1
}

pub fn total_items(scan: &ScanResult) -> usize {
    rows(scan).len()
}

/// The bytes the ticked rows hold (only files and folders have a size).
pub fn selected_size(scan: &ScanResult, selected: &BTreeSet<String>) -> u64 {
    if !scan.files.ok {
        return 0;
    }
    scan.files
        .items
        .iter()
        .enumerate()
        .filter(|(i, _)| selected.contains(&format!("files:{i}")))
        .map(|(_, f)| f.size_bytes)
        .sum()
}

/// The groups that could not be checked, in 3.x's order.
pub fn failed_groups(scan: &ScanResult) -> Vec<&'static str> {
    let mut out = Vec::new();
    for (group, ok) in
        [("files", scan.files.ok), ("registryKeys", scan.registry_keys.ok), ("scheduledTasks", scan.scheduled_tasks.ok)]
    {
        if !ok {
            out.push(group);
        }
    }
    if scan.services.as_ref().is_some_and(|s| !s.ok) {
        out.push("services");
    }
    out
}

/// What a registry row is when it is not a whole key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Note {
    /// Only this value: the key it sits in is shared and stays.
    ValueOnly(String),
    UninstallEntry,
}

pub fn item_note(item: &RegistryItem) -> Option<Note> {
    if let Some(value) = item.value_name.as_deref().filter(|v| !v.is_empty()) {
        return Some(Note::ValueOnly(
            item.value_label.clone().filter(|l| !l.is_empty()).unwrap_or_else(|| value.to_owned()),
        ));
    }
    item.is_uninstall_entry.then_some(Note::UninstallEntry)
}

pub(super) fn group_label_key(group: &str) -> &'static str {
    match group {
        "files" => "leftoverReview.groups.files",
        "registryKeys" => "leftoverReview.groups.registryKeys",
        "scheduledTasks" => "leftoverReview.groups.scheduledTasks",
        _ => "uninstallerV3.review.services",
    }
}

pub(super) fn tier_word(t: Confidence) -> &'static str {
    match t {
        Confidence::Certain => "certain",
        Confidence::Likely => "likely",
        Confidence::Possible => "possible",
    }
}

/// One row's text: its path (or name) and any note.
pub(super) fn row_text(scan: &ScanResult, group: &str, i: usize, ctx: &Ctx) -> (String, Option<String>, Option<u64>) {
    match group {
        "files" => {
            let f = &scan.files.items[i];
            (f.path.clone(), None, Some(f.size_bytes))
        }
        "registryKeys" => {
            let k = &scan.registry_keys.items[i];
            let note = item_note(k).map(|n| match n {
                Note::ValueOnly(v) => {
                    ctx.catalog.t("leftoverReview.itemNote.valueOnly", &[("valueName", FluentValue::from(v))])
                }
                Note::UninstallEntry => ctx.catalog.t("leftoverReview.itemNote.uninstallEntry", &[]),
            });
            (k.path.clone(), note, None)
        }
        "scheduledTasks" => {
            let t = &scan.scheduled_tasks.items[i];
            (format!("{}{}", t.path, t.name), None, None)
        }
        _ => {
            let s = &scan.services.as_ref().map(|s| &s.items[i]);
            (s.map(|s| s.name.clone()).unwrap_or_default(), None, None)
        }
    }
}

/// Whether one group of one tier is unfolded: as set by hand, else every
/// tier open but Possible.
pub fn is_group_open(open_groups: &BTreeMap<String, bool>, tier: Option<Confidence>, group: &str) -> bool {
    open_groups.get(&group_key(tier, group)).copied().unwrap_or(tier != Some(Confidence::Possible))
}

/// The messages the review sends, in its dialog's own type.
pub struct On<M> {
    pub toggle: fn(String) -> M,
    pub bulk: fn(Option<Confidence>) -> M,
    pub group: fn(String) -> M,
    pub confirm: M,
    pub skip: M,
}

/// What the review shows and how it answers.
pub struct Review<'a, M> {
    pub scan: &'a ScanResult,
    pub selected: &'a BTreeSet<String>,
    pub open_groups: &'a BTreeMap<String, bool>,
    pub destination: Destination,
    pub on: On<M>,
}

pub fn view<'a, M: Clone + 'a>(r: Review<'a, M>, ctx: Ctx<'a>) -> Element<'a, M> {
    let Review { scan, selected: chosen, open_groups, destination, on } = r;
    let p = ctx.palette;
    let t = |key: &str| ctx.catalog.t(key, &[]);
    let total = total_items(scan);
    if total == 0 {
        return column![
            label(t("leftoverReview.clean"), 13.0, p.text_secondary),
            ghost(t("leftoverReview.done"), 13.0, true, Some(on.skip.clone()), p),
        ]
        .spacing(16)
        .into();
    }

    let mut body =
        column![super::view::warning(ctx.catalog.t("leftoverReview.foundWarning", &[("count", count(total))]), p)]
            .spacing(14);
    for group in failed_groups(scan) {
        let word = t(group_label_key(group)).to_lowercase();
        body = body.push(label(
            ctx.catalog.t("leftoverReview.checkFailed", &[("label", FluentValue::from(word))]),
            12.0,
            p.danger,
        ));
    }

    let sections: Vec<Option<Confidence>> =
        if has_tiers(scan) { TIERS.iter().copied().map(Some).collect() } else { vec![None] };
    let all = rows(scan);
    for section in sections {
        let in_section: Vec<_> = all.iter().filter(|(_, _, tier)| section.is_none_or(|s| *tier == s)).collect();
        if in_section.is_empty() {
            continue;
        }
        let mut block = column![].spacing(8);
        let keys = tier_keys(scan, section);
        let all_selected = !keys.is_empty() && keys.iter().all(|k| chosen.contains(k));
        let bulk = offer_bulk_select(scan, section).then(|| {
            let word = if all_selected { t("leftoverReview.clearAll") } else { t("leftoverReview.selectAll") };
            ghost(word, 12.0, true, Some((on.bulk)(section)), p)
        });
        if let Some(tier) = section {
            let w = tier_word(tier);
            let heading = column![
                plain(t(&format!("uninstallerV3.review.tier.{w}")), 13.0).color(p.text_primary),
                label(t(&format!("uninstallerV3.review.tier.{w}Hint")), 11.5, p.text_muted),
            ]
            .spacing(2)
            .width(Length::Fill);
            let mut head = row![heading].align_y(Alignment::Center);
            if let Some(b) = bulk {
                head = head.push(b);
            }
            block = block.push(head);
        } else if let Some(b) = bulk {
            block = block.push(container(b).align_right(Length::Fill));
        }
        for group in ["files", "registryKeys", "scheduledTasks", "services"] {
            let entries: Vec<usize> = in_section.iter().filter(|(g, _, _)| *g == group).map(|(_, i, _)| *i).collect();
            if entries.is_empty() {
                continue;
            }
            let removable = REMOVABLE.contains(&group);
            let open = is_group_open(open_groups, section, group);
            let chevron = icon(if open { CHEVRON_DOWN } else { CHEVRON_RIGHT }, 14.0, p.text_muted);
            let mut head = row![
                chevron,
                plain(t(group_label_key(group)), 12.5).color(p.text_primary),
                mono_label(format!("({})", entries.len()), 11.0, p.text_muted)
            ]
            .spacing(8)
            .align_y(Alignment::Center);
            if !removable {
                head = head.push(label(t("leftoverReview.notRemoved"), 11.0, p.text_muted));
            }
            let toggle = button(head)
                .width(Length::Fill)
                .padding([6.0, 4.0])
                .on_press((on.group)(group_key(section, group)))
                .style(|_, _| button::Style::default());
            let mut list = column![toggle].spacing(2);
            if open {
                for i in entries {
                    let key = format!("{group}:{i}");
                    let (path, note, size) = row_text(scan, group, i, &ctx);
                    let mut words =
                        column![mono_label(path, 11.5, p.text_primary).wrapping(text::Wrapping::WordOrGlyph)]
                            .spacing(2)
                            .width(Length::Fill);
                    if let Some(n) = note {
                        words = words.push(label(n, 11.0, p.text_muted));
                    }
                    let mut line =
                        row![checkbox(removable && chosen.contains(&key), removable, (on.toggle)(key), p), words]
                            .spacing(10)
                            .align_y(Alignment::Start);
                    if let Some(bytes) = size.filter(|b| *b > 0) {
                        line = line.push(mono_label(format_bytes(Some(bytes), ctx.units), 11.0, p.text_muted));
                    }
                    list = list.push(container(line).padding([6.0, 8.0]));
                }
            }
            block = block.push(container(list).width(Length::Fill).style(move |_| container::Style {
                border: Border { color: p.border_subtle, width: 1.0, radius: 12.0.into() },
                ..container::Style::default()
            }));
        }
        body = body.push(block);
    }

    let notes = [
        (protected_count(scan), "uninstallerV3.review.protectedNote", "n"),
        (scan.files.excluded.unwrap_or(0), "leftoverReview.excludedNote", "count"),
        (scan.registry_keys.excluded.unwrap_or(0), "leftoverReview.registryExcludedNote", "count"),
    ];
    for (n, key, arg) in notes {
        if n > 0 {
            body = body.push(label(ctx.catalog.t(key, &[(arg, count(n))]), 11.5, p.text_muted));
        }
    }
    if scan.files.truncated {
        body = body.push(label(t("uninstallerV3.review.truncatedNote"), 11.5, p.text_muted));
    }

    // The action bar stays in view under the list: the consequence sentence
    // travels with the button.
    let dest_word = match destination {
        Destination::Quarantine => "quarantine",
        Destination::Recycle => "recycle",
        Destination::Permanent => "permanent",
    };
    let selected = chosen.len();
    let size = selected_size(scan, chosen);
    let status: Element<'a, M> = if selected > 0 {
        let mut s = row![
            mono_label(selected.to_string(), 12.0, p.text_primary),
            label(t("leftoverReview.itemsSelected"), 12.0, p.text_secondary)
        ]
        .spacing(4);
        if size > 0 {
            s = s.push(label("\u{00B7}", 12.0, p.text_muted));
            s = s.push(mono_label(format_bytes(Some(size), ctx.units), 12.0, p.text_primary));
            s = s.push(label(t("leftoverReview.reclaimable"), 12.0, p.text_secondary));
        }
        s.into()
    } else {
        label(t("leftoverReview.noneSelectedHint"), 12.0, p.text_muted).into()
    };
    let action_word = t(&format!("leftoverReview.destinations.{dest_word}.button"));
    // Nothing ticked: no destination's button does anything (3.x
    // `disabled={selectedCount === 0}`). Permanent's used to stay live and
    // closed the dialog with an empty request.
    let action = if destination == Destination::Permanent && selected > 0 {
        super::view::danger(action_word, 13.0, [9.0, 17.0], Some(on.confirm.clone()), p)
    } else {
        super::view::primary(action_word, (selected > 0).then_some(on.confirm.clone()), p)
    };
    let bar = column![
        // The irreversible sentence is in the danger colour (3.x `copy.danger`).
        label(
            t(&format!("leftoverReview.destinations.{dest_word}.text")),
            12.0,
            if destination == Destination::Permanent { p.danger } else { p.text_secondary }
        ),
        row![
            container(status).width(Length::Fill),
            ghost(t("leftoverReview.skip"), 13.0, true, Some(on.skip), p),
            action
        ]
        .spacing(10)
        .align_y(Alignment::Center),
    ]
    .spacing(10);
    let bar = container(bar).padding([14.0, 0.0]).width(Length::Fill).style(move |_| container::Style {
        border: Border { color: p.border_subtle, width: 0.0, radius: 0.0.into() },
        background: Some(Background::Color(p.bg_panel)),
        ..container::Style::default()
    });
    // The scrollbar gets a lane of its own, so it never covers a size.
    let list = container(body).width(Length::Fill).padding(Padding::ZERO.right(18));
    column![scrollable(list).height(Length::Fill), Space::new().height(4), bar].into()
}

const CHEVRON_RIGHT: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2"><polyline points="9 18 15 12 9 6"/></svg>"##;
const CHEVRON_DOWN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2"><polyline points="6 9 12 15 18 9"/></svg>"##;
