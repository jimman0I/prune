//! Check my folders on the page, and what a screen reader hears of it: one list
//! of what to show, drawn or said.
use iced::widget::{Row as Across, column, container, row, space};
use iced::{Alignment, Background, Border, Element, Length, font};
use prune_core::i18n::{FluentValue, grouped_count};
use prune_core::local_model::Unfit;
use prune_core::organizer::{Folder, MOST, Refusal};
use prune_core::organizer_check::Looked;
use prune_core::programs::view::format_bytes;

use super::check::Msg as Check;
use super::model::{Msg as Ask, Step};
use super::state::{Msg, Organizer};
use crate::access::{Item, MAX_ROWS};
use crate::applications::view::chip;
use crate::applications::widgets::{checkbox, ghost, recommended_button};
use crate::deep_clean::ends::ends;
use crate::deep_clean::parts::hairline;
use crate::density;
use crate::disk_map::Ctx;
use crate::reading::reading;
use crate::screen::geist;
use crate::theme::Palette;
use crate::uninstall::view::{label, primary};

struct Entry {
    words: String,
    /// Changes while it is watched.
    live: bool,
    button: Option<(String, Msg)>,
}

impl Entry {
    fn new(words: String) -> Entry {
        Entry { words, live: false, button: None }
    }

    fn live(words: String) -> Entry {
        Entry { live: true, ..Entry::new(words) }
    }

    fn leading(mut self, word: String, msg: Check) -> Entry {
        self.button = Some((word, Msg::Check(msg)));
        self
    }
}

enum Part {
    /// The one thing the report comes to.
    Head(String),
    Words(String),
    /// Changes while it is watched.
    Live(String),
    /// Buttons side by side; the flag marks the main one.
    Buttons(Vec<(String, Option<Msg>, bool)>),
    /// Above the moves: puts the recommended ticks back.
    Advice(String, Option<Msg>),
    /// Findings, one under another in a panel, each with where it leads.
    Card(Vec<Entry>),
    /// The moves in one folder, under its name.
    Moves(String, Vec<usize>),
}

fn counted(c: &Ctx, key: &str, n: usize) -> String {
    c.ta(key, &[("count", grouped_count(n as u64))])
}

fn size(bytes: u64, c: &Ctx) -> String {
    format_bytes(Some(bytes), c.units)
}

fn name_of(one: &Looked) -> String {
    let name = one.root.file_name().map(|n| n.to_string_lossy().into_owned());
    name.unwrap_or_else(|| one.root.display().to_string())
}

fn refused(why: Refusal, c: &Ctx) -> String {
    c.t(match why {
        Refusal::NotAFolder => "organizer.notAFolder",
        Refusal::System => "organizer.system",
        Refusal::Cloud => "organizer.cloud",
        Refusal::NotCloud => "organizer.cloudNot",
        Refusal::Untried => "organizer.cloudUnchecked",
        Refusal::Project => "organizer.project",
    })
}

/// "Downloads: 30 loose, 412 files in all", and what would be made of it.
fn folder_words(s: &Organizer, at: usize, one: &Looked, c: &Ctx) -> String {
    let mut out = c.ta(
        "organizer.checkFolder",
        &[
            ("name", FluentValue::from(name_of(one))),
            ("loose", grouped_count(one.loose.len() as u64)),
            ("total", grouped_count(one.total as u64)),
        ],
    );
    if let Some(why) = one.refused {
        return format!("{out}. {}", refused(why, c));
    }
    let mut into: Vec<&str> = Vec::new();
    for line in s.check.moves.iter().filter(|m| m.folder == at && m.ticked) {
        if !into.contains(&line.to.as_str()) {
            into.push(&line.to);
        }
    }
    if !into.is_empty() {
        out = format!("{out} \u{2192} {}", into.join(", "));
    }
    out
}

fn kinds_words(s: &Organizer, c: &Ctx, kinds: &[(Option<Folder>, usize)]) -> String {
    let one = |(kind, n): &(Option<Folder>, usize)| {
        let name = kind.map_or_else(|| c.t("organizer.checkOther"), |k| s.name_of(k));
        let n = c.ta("organizer.checkNumber", &[("count", grouped_count(*n as u64))]);
        format!("{name} {n}")
    };
    let list: Vec<String> = kinds.iter().map(one).collect();
    c.ta("organizer.checkTypes", &[("list", FluentValue::from(list.join(" \u{b7} ")))])
}

/// What the last move or undo came to.
fn last_words(s: &Organizer, c: &Ctx) -> Option<String> {
    let (undo, done) = s.check.last.as_ref()?;
    let key = if *undo { "organizer.restored" } else { "organizer.moved" };
    let mut out = counted(c, key, done.moved);
    if !done.failed.is_empty() {
        // Named, so that they can be found: the first few of them.
        let names: Vec<&str> = done.failed.iter().take(5).map(String::as_str).collect();
        let more = if done.failed.len() > names.len() { ", \u{2026}" } else { "" };
        out = format!("{out} \u{b7} {}", counted(c, "organizer.stayed", done.failed.len()));
        out = format!("{out} ({}{more})", names.join(", "));
    }
    Some(out)
}

fn model_parts(s: &Organizer, c: &Ctx, out: &mut Vec<Part>) {
    let a = &s.assist;
    let Some(pc) = &a.pc else { return };
    out.push(Part::Words(c.t("organizer.modelAbout")));
    if let Some(why) = &a.failed {
        out.push(Part::Live(c.ta("organizer.modelFailed", &[("error", why.clone().into())])));
    }
    let stop = || Part::Buttons(vec![(c.t("quarantine.cancel"), Some(Msg::Model(Ask::Stop)), false)]);
    if let Step::Downloading(percent) = a.step {
        out.push(Part::Live(c.ta("organizer.modelDownloading", &[("percent", i64::from(percent).into())])));
        out.push(stop());
        return;
    }
    let Some(_) = pc.installed else {
        // One button, for the better of those this PC can run.
        match pc.fits.as_ref().map(|fits| fits.first()) {
            Ok(Some(model)) => {
                out.push(Part::Words(c.t("organizer.modelFrom")));
                let key = if model.id == "large" { "organizer.modelLarge" } else { "organizer.modelSmall" };
                let bytes = [("size", FluentValue::from(size(model.bytes, c)))];
                out.push(Part::Buttons(vec![(c.ta(key, &bytes), Some(Msg::Model(Ask::Get(model))), false)]));
            }
            Ok(None) => {}
            Err(Unfit::Memory) => out.push(Part::Words(c.t("organizer.modelNoMemory"))),
            Err(Unfit::Disk) => out.push(Part::Words(c.t("organizer.modelNoDisk"))),
        }
        return;
    };
    if let Step::Thinking { done, total } = a.step {
        let file = (done + 1).min(total) as i64;
        let counts = [("done", file.into()), ("total", (total as i64).into())];
        out.push(Part::Live(c.ta("organizer.modelThinking", &counts)));
        out.push(stop());
        return;
    }
    if let Some(ideas) = s.check.ideas {
        out.push(Part::Live(counted(c, "organizer.modelFound", ideas)));
    }
    let ask = (!s.busy).then_some(Msg::Check(Check::AskModel));
    out.push(Part::Buttons(vec![(c.t("organizer.modelSuggest"), ask, false)]));
}

fn parts(s: &Organizer, c: &Ctx) -> Vec<Part> {
    let check = &s.check;
    let free = !s.busy && !check.looking;
    let start = free.then_some(Msg::Check(Check::Start));
    let mut choices = vec![(c.t("organizer.checkButton"), start, check.seen.is_none())];
    if s.cloud_open {
        choices.push((c.t("organizer.cloudButton"), free.then_some(Msg::Check(Check::Cloud)), false));
    }
    let mut out = vec![Part::Buttons(choices)];
    if check.looking {
        out.push(Part::Live(c.t("organizer.checking")));
    }
    if let Some(why) = &check.failed {
        out.push(Part::Live(c.ta("organizer.failed", &[("error", why.clone().into())])));
    }
    if let Some(words) = last_words(s, c) {
        out.push(Part::Live(words));
    }
    let undo = || (c.t("organizer.undo"), (!s.busy && s.can_undo).then_some(Msg::Check(Check::Undo)), false);
    let Some(seen) = &check.seen else {
        // What was just done can be undone while the folders are looked at again.
        if check.last.is_some() && s.can_undo {
            out.push(Part::Buttons(vec![undo()]));
        }
        return out;
    };
    let report = &seen.report;

    // Refused, the picked folder has only the reason to say.
    if seen.cloud.is_some()
        && let Some(one) = report.folders.first()
        && let Some(why) = one.refused
    {
        out.push(Part::Words(format!("{}. {}", name_of(one), refused(why, c))));
        return out;
    }
    let ruled = check.moves.iter().filter(|m| !m.suggested).count();
    let head = match ruled {
        0 => c.t("organizer.checkClean"),
        n => counted(c, "organizer.checkHeadline", n),
    };
    out.push(Part::Head(head));
    // Said before the first move, and with nothing that can put it away.
    if let Some(cloud) = seen.cloud {
        out.push(Part::Words(c.t("organizer.cloudWarning")));
        if !cloud.running {
            out.push(Part::Words(c.t("organizer.cloudLater")));
        }
    }
    let chosen = check.chosen();
    if check.asking {
        out.push(Part::Words(counted(c, "organizer.checkAsk", chosen)));
        out.push(Part::Buttons(vec![
            (c.t("quarantine.cancel"), Some(Msg::Check(Check::Cancel)), false),
            (counted(c, "organizer.move", chosen), Some(Msg::Check(Check::Apply)), true),
        ]));
    } else {
        let mut buttons = Vec::new();
        if !check.moves.is_empty() {
            let ask = (free && chosen > 0).then_some(Msg::Check(Check::Ask));
            buttons.push((counted(c, "organizer.checkSort", chosen), ask, true));
        }
        if s.can_undo {
            buttons.push(undo());
        }
        if !buttons.is_empty() {
            out.push(Part::Buttons(buttons));
        }
    }
    // A move there happens on every device, so each one is shown, in Simple too.
    let listed = !c.folded || seen.cloud.is_some();
    let folders = report.folders.iter().enumerate();
    out.push(Part::Card(folders.map(|(at, one)| Entry::new(folder_words(s, at, one, c))).collect()));
    let mut found = Vec::new();
    if !report.kinds.is_empty() {
        found.push(Entry::new(kinds_words(s, c, &report.kinds)));
    }
    if let Some((done, of)) = check.comparing {
        let counts = [("done", grouped_count(done as u64)), ("total", grouped_count(of as u64))];
        let words = c.ta("organizer.checkComparing", &counts);
        found.push(Entry::live(words).leading(c.t("deepClean.stop"), Check::StopComparing));
    }
    if let Some((sets, bytes)) = check.copies {
        let words = if sets == 0 {
            c.t("organizer.checkNoCopies")
        } else {
            let args = [("sets", grouped_count(sets as u64)), ("size", size(bytes, c).into())];
            c.ta("organizer.checkCopies", &args)
        };
        let mut entry = Entry::live(words);
        if sets > 0 && s.duplicates_screen {
            entry = entry.leading(c.t("nav.duplicates"), Check::ShowDuplicates);
        }
        found.push(entry);
        if report.cloud_only > 0 {
            found.push(Entry::new(counted(c, "organizer.checkCloudOnly", report.cloud_only)));
        }
    }
    if report.installers.count > 0 {
        let args = [
            ("count", grouped_count(report.installers.count as u64)),
            ("size", size(report.installers.bytes, c).into()),
        ];
        let mut entry = Entry::new(c.ta("organizer.checkInstallers", &args));
        if report.installers.at.is_some() {
            entry = entry.leading(c.t("applications.openFolder"), Check::ShowInstallers);
        }
        found.push(entry);
    }
    if !found.is_empty() {
        out.push(Part::Card(found));
    }
    if report.truncated {
        out.push(Part::Words(c.t("organizer.checkPartial")));
    }
    if report.folders.iter().any(|f| f.refused.is_none() && f.loose.len() > MOST) {
        out.push(Part::Words(counted(c, "organizer.checkFirst", MOST)));
    }
    // In Full the section below offers the download already.
    let offered = !c.folded && s.assist.pc.as_ref().is_some_and(|pc| pc.installed.is_none());
    if !offered && report.folders.iter().any(|f| f.refused.is_none() && !f.loose.is_empty()) {
        model_parts(s, c, &mut out);
    }
    if listed {
        if !check.moves.is_empty() {
            let differs = check.moves.iter().any(|m| m.ticked == m.suggested);
            let take = (free && differs).then_some(Msg::Check(Check::Recommended));
            out.push(Part::Advice(c.t("guide.recommended"), take));
        }
        for (at, one) in report.folders.iter().enumerate() {
            let here: Vec<usize> = (0..check.moves.len()).filter(|i| check.moves[*i].folder == at).collect();
            if !here.is_empty() {
                out.push(Part::Moves(name_of(one), here));
            }
        }
    }
    out
}

pub fn view<'a>(s: &'a Organizer, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let mut out = column![].spacing(10);
    for part in parts(s, c) {
        match part {
            Part::Head(words) => {
                let head = label(words, 18.0, p.text_primary).font(geist(font::Weight::Medium));
                out = out.push(space().height(6)).push(head);
            }
            Part::Words(words) => out = out.push(reading(label(words, 13.0, p.text_secondary), 780.0)),
            Part::Live(words) => out = out.push(reading(label(words, 13.0, p.text_primary), 780.0)),
            Part::Buttons(list) => {
                let buttons = list.into_iter().map(|(word, msg, main)| {
                    if main && msg.is_some() { primary(word, msg, p) } else { ghost(word, 12.5, false, msg, p) }
                });
                out = out.push(row(buttons).spacing(10).align_y(Alignment::Center).wrap());
            }
            Part::Moves(folder, here) => {
                let name = label(folder, 13.0, p.text_secondary);
                out = out.push(space().height(6)).push(name).push(moves(s, c, &here));
            }
            Part::Advice(word, msg) => out = out.push(space().height(6)).push(recommended_button(word, msg, p)),
            Part::Card(entries) => out = out.push(card(entries, p)),
        }
    }
    out.into()
}

fn moves<'a>(s: &'a Organizer, c: &Ctx<'a>, here: &[usize]) -> Element<'a, Msg> {
    let p = c.palette;
    let free = !s.busy;
    let mut rows = column![];
    for (n, &at) in here.iter().enumerate() {
        let one = &s.check.moves[at];
        if n > 0 {
            rows = rows.push(hairline(p.border_subtle));
        }
        let tick = checkbox(one.ticked, free, Msg::Check(Check::Tick(at)), p);
        let name = label(one.name.as_str(), 13.5, p.text_primary).font(geist(font::Weight::Medium));
        let to = format!("\u{2192} {}", one.to);
        let to = ghost(to, 12.0, false, free.then_some(Msg::Check(Check::Change(at))), p);
        let line = row![tick, ends(name, to, 16.0, 6.0)].spacing(12).align_y(Alignment::Center);
        let mut block = column![line].spacing(8);
        if one.suggested {
            let note = label(c.t("organizer.modelSuggested"), 12.0, p.text_muted);
            block = block.push(row![space().width(36), note]);
        }
        if s.check.changing == Some(at) {
            let mut choices = Across::new().spacing(8);
            for folder in s.check_choices(one) {
                let on = folder == one.to;
                choices = choices.push(chip(folder.clone(), on, Msg::Check(Check::To(at, folder)), p));
            }
            block = block.push(choices.wrap().vertical_spacing(8));
        }
        rows = rows.push(container(block).padding([density::pad(10.0), 16.0]).width(Length::Fill));
    }
    panel(rows, p)
}

fn card<'a>(entries: Vec<Entry>, p: &'static Palette) -> Element<'a, Msg> {
    let mut rows = column![];
    for (i, entry) in entries.into_iter().enumerate() {
        if i > 0 {
            rows = rows.push(hairline(p.border_subtle));
        }
        let words = label(entry.words, 13.0, p.text_primary);
        let line: Element<'a, Msg> = match entry.button {
            Some((word, msg)) => ends(words, ghost(word, 12.0, false, Some(msg), p), 16.0, 8.0),
            None => words.into(),
        };
        rows = rows.push(container(line).padding([density::pad(11.0), 16.0]).width(Length::Fill));
    }
    panel(rows, p)
}

fn panel<'a>(content: impl Into<Element<'a, Msg>>, p: &'static Palette) -> Element<'a, Msg> {
    container(content)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.glass_bg)),
            border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .into()
}

pub fn access(s: &Organizer, c: &Ctx) -> Vec<Item<Msg>> {
    let free = !s.busy;
    let mut out = Vec::new();
    let mut rows = 0;
    for part in parts(s, c) {
        match part {
            Part::Head(words) | Part::Words(words) => out.push(Item::text(words)),
            Part::Live(words) => out.push(Item::live(words)),
            Part::Buttons(list) => {
                out.extend(list.into_iter().map(|(word, msg, _)| Item::button(word, msg)));
            }
            Part::Advice(word, msg) => out.push(Item::button(word, msg)),
            Part::Card(entries) => {
                for entry in entries {
                    let words = if entry.live { Item::live(entry.words) } else { Item::text(entry.words) };
                    out.push(words);
                    out.extend(entry.button.map(|(word, msg)| Item::button(word, Some(msg))));
                }
            }
            Part::Moves(folder, here) => {
                out.push(Item::text(folder));
                for at in here {
                    // The list a screen reader is given is as long as the others'.
                    rows += 1;
                    if rows > MAX_ROWS / 3 {
                        break;
                    }
                    let one = &s.check.moves[at];
                    let toggled = if one.ticked { accesskit::Toggled::True } else { accesskit::Toggled::False };
                    let mut said = format!("{} \u{2192} {}", one.name, one.to);
                    if one.suggested {
                        said = format!("{said}. {}", c.t("organizer.modelSuggested"));
                    }
                    out.push(Item::check(said, toggled, free.then_some(Msg::Check(Check::Tick(at)))));
                    let change = format!("{}: {}", c.t("organizer.change"), one.name);
                    out.push(Item::button(change, free.then_some(Msg::Check(Check::Change(at)))));
                    if s.check.changing == Some(at) {
                        for folder in s.check_choices(one) {
                            let on = folder == one.to;
                            let choose = free.then(|| Msg::Check(Check::To(at, folder.clone())));
                            out.push(Item::radio(folder, on, choose));
                        }
                    }
                }
            }
        }
    }
    out
}
