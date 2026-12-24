//! Windows' own tools, one click away (3.x `WindowsToolsDialog.jsx`).
use iced::widget::{column, container, row, space};
use iced::{Alignment, Element, Length, font};
use prune_core::i18n::FluentValue;
use prune_core::uninstall::elevate::Elevation;
use prune_core::windows_tools::{GROUPS, Start, Tool};

use super::page::small;
use crate::access::Item;
use crate::applications::widgets::{icon, mono_label, plain};
use crate::deep_clean::parts::{hairline, scroll, sheet};
use crate::screen::geist;
use crate::uninstall::view::{Ctx, label};

const WIDTH: f32 = 680.0;
const SHIELD: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3l7 3v6c0 4.2-2.9 7.8-7 9-4.1-1.2-7-4.8-7-9V6l7-3z"/></svg>"##;

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Listed(u64, Result<Vec<Tool>, String>),
    Start(&'static str),
    Started(u64, &'static str, Result<(), Elevation>),
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Effect {
    Start(u64, &'static str),
    /// Did its work: nothing opens to show for it.
    Flushed,
    Close,
}

/// What came of the last one asked for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    NotApproved,
    Failed(&'static str, String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Tools {
    /// This opening of the dialog: an answer to an earlier one is not for it.
    pub number: u64,
    pub list: Option<Result<Vec<Tool>, String>>,
    pub starting: Option<&'static str>,
    pub outcome: Option<Outcome>,
}

impl Tools {
    pub fn new(number: u64) -> Tools {
        Tools { number, list: None, starting: None, outcome: None }
    }

    pub fn update(&mut self, msg: Msg) -> Option<Effect> {
        match msg {
            Msg::Listed(number, list) if number == self.number => self.list = Some(list),
            Msg::Start(id) if self.starting.is_none() => {
                (self.starting, self.outcome) = (Some(id), None);
                return Some(Effect::Start(self.number, id));
            }
            Msg::Started(number, id, answer) if number == self.number => {
                self.starting = None;
                match answer {
                    Ok(()) => return self.tool(id).filter(|t| t.is_action()).map(|_| Effect::Flushed),
                    Err(Elevation::Cancelled) => self.outcome = Some(Outcome::NotApproved),
                    Err(Elevation::Failed(why)) => self.outcome = Some(Outcome::Failed(id, why)),
                }
            }
            Msg::Close => return Some(Effect::Close),
            _ => {}
        }
        None
    }

    fn list(&self) -> &[Tool] {
        self.list.as_ref().and_then(|l| l.as_deref().ok()).unwrap_or_default()
    }

    fn tool(&self, id: &str) -> Option<&Tool> {
        self.list().iter().find(|t| t.id == id)
    }
}

fn t(c: &Ctx, key: &str) -> String {
    c.catalog.t(&format!("windowsToolsV1.{key}"), &[])
}

fn reason(c: &Ctx, key: &str, why: &str) -> String {
    c.catalog.t(&format!("windowsToolsV1.{key}"), &[("reason", FluentValue::from(why.to_owned()))])
}

fn word(d: &Tools, tool: &Tool, c: &Ctx) -> String {
    t(
        c,
        if d.starting == Some(tool.id) {
            "opening"
        } else if tool.is_action() {
            "run"
        } else {
            "open"
        },
    )
}

/// What will happen besides opening: Windows asks, a window stays.
fn notes(tool: &Tool, c: &Ctx) -> Option<String> {
    let stays = matches!(tool.start, Start::Console).then(|| t(c, "console"));
    tool.elevated().then(|| [Some(t(c, "admin")), stays].into_iter().flatten().collect::<Vec<_>>().join(" · "))
}

fn outcome(d: &Tools, c: &Ctx) -> Option<String> {
    Some(match d.outcome.as_ref()? {
        Outcome::NotApproved => t(c, "cancelled"),
        Outcome::Failed(id, why) => {
            format!("{}: {}", t(c, &format!("tools.{id}.name")), reason(c, "failed", why))
        }
    })
}

pub fn view<'a>(d: &'a Tools, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let title = plain(t(&c, "title"), 19.0).color(p.text_primary).font(geist(font::Weight::Semibold));
    let head = row![
        column![title, label(t(&c, "intro"), 13.0, p.text_secondary)].spacing(6).width(Length::Fill),
        small(t(&c, "close"), Some(Msg::Close), p),
    ]
    .spacing(16);
    let mut body = column![];
    match &d.list {
        None => body = body.push(label(t(&c, "loading"), 13.0, p.text_secondary)),
        Some(Err(why)) => body = body.push(label(reason(&c, "loadError", why), 13.0, p.danger_ink)),
        Some(Ok(_)) => {}
    }
    for group in GROUPS {
        let of: Vec<&Tool> = d.list().iter().filter(|t| t.group == group).collect();
        if of.is_empty() {
            continue;
        }
        body = body.push(mono_label(t(&c, &format!("groups.{group}")), 11.0, p.text_muted)).push(space().height(4));
        for (i, tool) in of.into_iter().enumerate() {
            if i > 0 {
                body = body.push(hairline(p.border_subtle));
            }
            let name = plain(t(&c, &format!("tools.{}.name", tool.id)), 13.0)
                .color(p.text_primary)
                .font(geist(font::Weight::Medium));
            let mut said =
                column![name, label(t(&c, &format!("tools.{}.description", tool.id)), 12.0, p.text_secondary)]
                    .spacing(2);
            if let Some(command) = tool.command {
                said = said.push(mono_label(command, 11.5, p.text_muted));
            }
            if let Some(notes) = notes(tool, &c) {
                said = said.push(
                    row![icon(SHIELD, 12.0, p.warning), label(notes, 11.5, p.warning)]
                        .spacing(6)
                        .align_y(Alignment::Center),
                );
            }
            let press = d.starting.is_none().then_some(Msg::Start(tool.id));
            let line = row![said.width(Length::Fill), small(word(d, tool, &c), press, p)];
            body = body.push(container(line.spacing(16).align_y(Alignment::Center)).padding([10.0, 0.0]));
        }
        body = body.push(space().height(16));
    }
    let mut all = column![container(head).padding([20.0, 24.0]), hairline(p.border_subtle)];
    if let Some(words) = outcome(d, &c) {
        let ink = if matches!(d.outcome, Some(Outcome::NotApproved)) { p.text_secondary } else { p.danger_ink };
        all = all.push(container(label(words, 12.5, ink)).padding([12.0, 24.0])).push(hairline(p.border_subtle));
    }
    all = all.push(scroll(container(body).padding([16.0, 24.0]), p));
    sheet(all, WIDTH, 680.0, c.glass)
}

pub fn access(d: &Tools, c: &Ctx) -> Vec<Item<Msg>> {
    let news = match &d.list {
        None => t(c, "loading"),
        Some(Err(why)) => reason(c, "loadError", why),
        Some(Ok(_)) => outcome(d, c).unwrap_or_default(),
    };
    let mut out = vec![Item::text(t(c, "intro")), Item::live(news), Item::button(t(c, "close"), Some(Msg::Close))];
    for group in GROUPS {
        let of = d.list().iter().filter(|t| t.group == group);
        let rows: Vec<_> = of
            .map(|tool| {
                let name = t(c, &format!("tools.{}.name", tool.id));
                let about = [Some(t(c, &format!("tools.{}.description", tool.id))), notes(tool, c)];
                Item::button(
                    format!("{}: {name}", word(d, tool, c)),
                    d.starting.is_none().then_some(Msg::Start(tool.id)),
                )
                .about(about.into_iter().flatten().collect::<Vec<_>>().join(" "))
            })
            .collect();
        if !rows.is_empty() {
            out.push(Item::group(t(c, &format!("groups.{group}")), rows));
        }
    }
    out
}
