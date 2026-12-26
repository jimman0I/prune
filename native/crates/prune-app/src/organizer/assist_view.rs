//! The model's part of the Organizer's page, and what a screen reader hears of
//! it: one list of what to show, drawn or said.
use iced::widget::{column, row, space};
use iced::{Alignment, Element, font};
use prune_core::local_model::{Model, Unfit};
use prune_core::organizer::By;
use prune_core::programs::view::format_bytes;

use super::model::{Msg as Ask, Step};
use super::state::{Msg, Organizer};
use crate::access::Item;
use crate::applications::view::chip;
use crate::applications::widgets::ghost;
use crate::disk_map::Ctx;
use crate::reading::reading;
use crate::screen::geist;
use crate::uninstall::view::{label, primary};

enum Part {
    Words(String),
    /// Changes while it is watched.
    Live(String),
    /// The folders a suggestion may name, each on or off.
    Folders(Vec<(String, bool)>),
    Button {
        word: String,
        msg: Ask,
        main: bool,
    },
}

fn button(word: String, msg: Ask) -> Part {
    Part::Button { word, msg, main: false }
}

fn size(model: &Model, c: &Ctx) -> prune_core::i18n::FluentValue<'static> {
    format_bytes(Some(model.bytes), c.units).into()
}

fn parts(s: &Organizer, c: &Ctx) -> Vec<Part> {
    let mut out = vec![Part::Words(c.t("organizer.modelAbout"))];
    let a = &s.assist;
    if let Some(why) = &a.failed {
        out.push(Part::Live(c.ta("organizer.modelFailed", &[("error", why.clone().into())])));
    }
    let Some(pc) = &a.pc else {
        out.push(Part::Live(c.t("organizer.modelChecking")));
        return out;
    };
    let stop = || button(c.t("quarantine.cancel"), Ask::Stop);
    if let Step::Downloading(percent) = a.step {
        let percent = i64::from(percent).into();
        out.push(Part::Live(c.ta("organizer.modelDownloading", &[("percent", percent)])));
        out.push(stop());
        return out;
    }
    let Some(model) = pc.installed else {
        match &pc.fits {
            Err(Unfit::Memory) => out.push(Part::Words(c.t("organizer.modelNoMemory"))),
            Err(Unfit::Disk) => out.push(Part::Words(c.t("organizer.modelNoDisk"))),
            Ok(fits) => {
                out.push(Part::Words(c.t("organizer.modelFrom")));
                for (i, model) in fits.iter().copied().enumerate() {
                    let key = if model.id == "large" { "organizer.modelLarge" } else { "organizer.modelSmall" };
                    let word = c.ta(key, &[("size", size(model, c))]);
                    out.push(Part::Button { word, msg: Ask::Get(model), main: i == 0 });
                }
            }
        }
        return out;
    };
    if s.by != By::Type {
        out.push(Part::Words(c.t("organizer.modelMonth")));
    } else if let Step::Thinking { done, total } = a.step {
        let file = (done + 1).min(total) as i64;
        let counts = [("done", file.into()), ("total", (total as i64).into())];
        out.push(Part::Live(c.ta("organizer.modelThinking", &counts)));
        out.push(stop());
        return out;
    } else {
        out.push(Part::Words(c.t("organizer.modelFolders")));
        let folders = s.model_folders().into_iter();
        out.push(Part::Folders(folders.map(|f| (f.clone(), !a.off.contains(&f))).collect()));
        if let Some(found) = a.found {
            out.push(Part::Live(c.ta("organizer.modelFound", &[("count", (found as i64).into())])));
        }
        out.push(Part::Button { word: c.t("organizer.modelSuggest"), msg: Ask::Suggest, main: true });
    }
    out.push(button(c.ta("organizer.modelRemove", &[("size", size(model, c))]), Ask::Remove));
    out
}

pub fn view<'a>(s: &Organizer, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let title = label(c.t("organizer.modelTitle"), 16.0, p.text_primary).font(geist(font::Weight::Medium));
    let mut out = column![title].spacing(10);
    let mut buttons: Vec<Element<'a, Msg>> = Vec::new();
    for part in parts(s, c) {
        match part {
            Part::Words(words) => out = out.push(reading(label(words, 12.5, p.text_secondary), 780.0)),
            Part::Live(words) => out = out.push(reading(label(words, 13.0, p.text_primary), 780.0)),
            Part::Folders(folders) => {
                let chips = folders.into_iter().map(|(name, on)| {
                    let msg = Msg::Model(Ask::Folder(name.clone()));
                    chip(name, on, msg, p)
                });
                out = out.push(row(chips).spacing(8).wrap().vertical_spacing(8));
            }
            Part::Button { word, msg, main } => {
                let msg = Some(Msg::Model(msg));
                buttons.push(if main { primary(word, msg, p) } else { ghost(word, 12.5, false, msg, p) });
            }
        }
    }
    if !buttons.is_empty() {
        out = out.push(space().height(0)).push(row(buttons).spacing(10).align_y(Alignment::Center).wrap());
    }
    out.into()
}

pub fn access(s: &Organizer, c: &Ctx) -> Vec<Item<Msg>> {
    let mut out = vec![Item::text(c.t("organizer.modelTitle"))];
    for part in parts(s, c) {
        match part {
            Part::Words(words) => out.push(Item::text(words)),
            Part::Live(words) => out.push(Item::live(words)),
            Part::Folders(folders) => {
                out.extend(folders.into_iter().map(|(name, on)| {
                    let msg = Msg::Model(Ask::Folder(name.clone()));
                    let toggled = if on { accesskit::Toggled::True } else { accesskit::Toggled::False };
                    Item::check(name, toggled, Some(msg))
                }));
            }
            Part::Button { word, msg, .. } => out.push(Item::button(word, Some(Msg::Model(msg)))),
        }
    }
    out
}
