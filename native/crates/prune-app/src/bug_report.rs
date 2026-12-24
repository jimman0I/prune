//! Report a bug (3.x `BugReportModal.jsx`): the person writes what went wrong,
//! sees all that goes with it, and posts it on GitHub themselves.
use iced::widget::{Column, column, container, row, text_editor, text_input};
use iced::{Alignment, Background, Border, Color, Element, Length, font};
use prune_core::bug_report::{Info, MAX_DESCRIPTION, MAX_TITLE, issue_url};
use prune_core::i18n::count;

use crate::access::Item;
use crate::applications::widgets::{LINE, plain};
use crate::dashboard::page::{small, small_primary};
use crate::deep_clean::parts::{scroll, sheet};
use crate::screen::geist;
use crate::uninstall::view::{Ctx, danger, label};

pub const TITLE_ID: &str = "bug-report-title";
pub const DETAILS_ID: &str = "bug-report-details";
const WIDTH: f32 = 520.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Msg {
    Title(String),
    Edit(text_editor::Action),
    /// The whole description at once, from a screen reader.
    Details(String),
    Open,
    Opened(u64, Result<(), String>),
    Copy,
    /// Escape, or Cancel: asks first when something was written.
    Close,
    Keep,
    Discard,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    Open { number: u64, url: String },
    Copy(String),
    ToDetails,
    Close,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    Editing,
    Opening,
    Opened,
}

#[derive(Debug, Clone)]
pub struct BugReport {
    /// This opening of the dialog: an answer to an earlier one is not for it.
    pub number: u64,
    pub title: String,
    details: text_editor::Content,
    pub info: Info,
    /// How many programs the list has, once it has been read.
    pub programs: Option<usize>,
    pub stage: Stage,
    pub error: Option<String>,
    pub copied: bool,
    /// Asked whether to throw the draft away.
    pub confirming: bool,
}

fn first(text: &str, most: usize) -> String {
    text.chars().take(most).collect()
}

impl BugReport {
    pub fn new(number: u64, info: Info, programs: Option<usize>) -> BugReport {
        BugReport {
            number,
            title: String::new(),
            details: text_editor::Content::new(),
            info,
            programs,
            stage: Stage::Editing,
            error: None,
            copied: false,
            confirming: false,
        }
    }

    pub fn details(&self) -> String {
        self.details.text().trim().to_owned()
    }

    pub fn busy(&self) -> bool {
        self.stage == Stage::Opening
    }

    pub fn ready(&self) -> bool {
        self.stage == Stage::Editing && !self.details().is_empty()
    }

    fn has_draft(&self) -> bool {
        self.stage == Stage::Editing && !(self.title.trim().is_empty() && self.details().is_empty())
    }

    /// An edit that would go over the limit is cut to what still fits.
    fn edit(&mut self, action: text_editor::Action) {
        use text_editor::{Action, Edit};
        let taken = self.details.selection().map_or(0, |s| s.chars().count());
        let room = (MAX_DESCRIPTION + taken).saturating_sub(self.details.text().trim_end_matches('\n').chars().count());
        let action = match action {
            Action::Edit(Edit::Paste(text)) if text.chars().count() > room => {
                Action::Edit(Edit::Paste(first(&text, room).into()))
            }
            Action::Edit(Edit::Insert(_) | Edit::Enter | Edit::Indent) if room == 0 => return,
            other => other,
        };
        self.details.perform(action);
    }

    pub fn update(&mut self, msg: Msg) -> Vec<Effect> {
        let editing = self.stage == Stage::Editing;
        match msg {
            Msg::Title(title) if editing => {
                (self.title, self.copied) = (first(&title, MAX_TITLE), false);
            }
            Msg::Edit(action) if editing => {
                self.copied &= !action.is_edit();
                self.edit(action);
            }
            Msg::Details(text) if editing => {
                self.details = text_editor::Content::with_text(&first(&text, MAX_DESCRIPTION));
                self.copied = false;
            }
            Msg::Open if self.ready() => {
                let url = issue_url(&self.title, &self.details(), &self.info, self.programs);
                (self.stage, self.error, self.confirming) = (Stage::Opening, None, false);
                return url.map(|url| Effect::Open { number: self.number, url }).into_iter().collect();
            }
            Msg::Opened(number, answer) if number == self.number && self.busy() => match answer {
                Ok(()) => self.stage = Stage::Opened,
                Err(why) => (self.stage, self.error) = (Stage::Editing, Some(why)),
            },
            Msg::Copy => {
                self.copied = true;
                return vec![Effect::Copy(self.report())];
            }
            Msg::Close if self.confirming => return self.keep(),
            Msg::Close if self.has_draft() => self.confirming = true,
            Msg::Close if !self.busy() => return vec![Effect::Close],
            Msg::Keep if self.confirming => return self.keep(),
            Msg::Discard if self.confirming => return vec![Effect::Close],
            _ => {}
        }
        Vec::new()
    }

    fn keep(&mut self) -> Vec<Effect> {
        self.confirming = false;
        vec![Effect::ToDetails]
    }

    /// The report as text, for when no page opened.
    pub fn report(&self) -> String {
        let title = self.title.trim();
        let title = if title.is_empty() { String::new() } else { format!("{title}\n\n") };
        let programs = self.programs.map(|n| format!(" · Programs found: {n}")).unwrap_or_default();
        let Info { version, windows, arch } = &self.info;
        format!("{title}{}\n\n---\nPrune {version} · {windows} · {arch}{programs}", self.details())
    }
}

/// All that goes with the report, one line each.
fn included(d: &BugReport, c: &Ctx) -> Vec<String> {
    let t = |key: &str| c.catalog.t(&format!("bugReport.{key}"), &[]);
    let fact = |key: &str, value: &str| format!("{}: {value}", t(key));
    let programs = d.programs.map(|n| c.catalog.t("bugReport.includedProgramsFound", &[("count", count(n))]));
    [
        t("includedText"),
        fact("includedVersion", &d.info.version),
        fact("includedWindows", &d.info.windows),
        fact("includedArch", &d.info.arch),
    ]
    .into_iter()
    .chain(programs)
    .collect()
}

fn failed(d: &BugReport, c: &Ctx) -> Option<String> {
    d.error.as_ref().map(|why| format!("{}: {why}", c.catalog.t("bugReport.failed", &[])))
}

pub fn view<'a>(d: &'a BugReport, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let t = |key: &str| c.catalog.t(&format!("bugReport.{key}"), &[]);
    let copy = || small(t(if d.copied { "copied" } else { "copy" }), Some(Msg::Copy), p);
    let title = plain(t("title"), 20.0).color(p.text_primary).font(geist(font::Weight::Semibold));
    let mut all: Column<'a, Msg> =
        column![title, label(t("intro"), 12.5, p.text_secondary).width(Length::Fill)].spacing(6);
    let end = |buttons: Vec<Element<'a, Msg>>| container(row(buttons).spacing(8)).align_right(Length::Fill);
    if d.stage == Stage::Opened {
        all = all.push(container(label(t("opened"), 13.0, p.text_primary)).padding([10.0, 0.0]));
        all = all.push(end(vec![copy(), small_primary(t("close"), Some(Msg::Close), p)]));
        return sheet(scroll(container(all).padding(24), p), WIDTH, 640.0, c.glass);
    }
    let free = d.stage == Stage::Editing;
    let edge = move |focused: bool, radius: f32| Border {
        color: if focused { p.accent_primary } else { p.border_subtle },
        width: 1.0,
        radius: radius.into(),
    };
    let over = |key: &str| label(t(key), 12.0, p.text_secondary).font(geist(font::Weight::Medium));
    let summary = text_input("", &d.title)
        .id(TITLE_ID)
        .on_input_maybe(free.then_some(Msg::Title as fn(String) -> Msg))
        .padding([8.0, 10.0])
        .size(12.5)
        .style(move |_, status| text_input::Style {
            background: Background::Color(p.surface_hover),
            border: edge(matches!(status, text_input::Status::Focused { .. }), 8.0),
            icon: p.text_muted,
            placeholder: p.text_muted,
            value: p.text_primary,
            selection: p.accent_primary_soft,
        });
    let mut details = text_editor(&d.details)
        .id(DETAILS_ID)
        .placeholder(t("detailsPlaceholder"))
        .size(12.5)
        .line_height(LINE)
        .padding([8.0, 10.0])
        .min_height(110.0)
        .max_height(200.0)
        .style(move |_, status| text_editor::Style {
            background: Background::Color(p.surface_hover),
            border: edge(matches!(status, text_editor::Status::Focused { .. }), 8.0),
            placeholder: p.text_muted,
            value: p.text_primary,
            selection: p.accent_primary_soft,
        });
    if free {
        details = details.on_action(Msg::Edit);
    }
    let line = |words: String| {
        row![label("•", 11.5, p.text_muted), label(words, 11.5, p.text_muted).width(Length::Fill)].spacing(8).into()
    };
    let heading = label(t("includedHeading"), 11.0, p.text_secondary).font(geist(font::Weight::Medium));
    let goes = column![
        heading,
        column(included(d, &c).into_iter().map(line)).spacing(2),
        label(t("includedNothingElse"), 11.0, p.text_muted),
    ]
    .spacing(8);
    let goes = container(goes)
        .padding(13)
        .width(Length::Fill)
        .style(move |_| container::Style { border: edge(false, 8.0), ..container::Style::default() });
    all = all
        .push(column![over("summaryLabel"), summary].spacing(4))
        .push(column![over("detailsLabel"), details].spacing(4))
        .push(goes)
        .push(label(t("publicNote"), 11.5, p.text_muted).width(Length::Fill))
        .spacing(14);
    if let Some(words) = failed(d, &c) {
        all = all.push(column![label(words, 12.0, p.danger_ink), copy()].spacing(8));
    }
    let last: Element<'a, Msg> = if d.confirming {
        row![
            label(t("discardPrompt"), 12.5, p.text_primary).width(Length::Fill),
            small(t("keepWriting"), Some(Msg::Keep), p),
            danger(t("discard"), 12.0, [7.0, 17.0], Some(Msg::Discard), p),
        ]
        .spacing(8)
        .align_y(Alignment::Center)
        .into()
    } else {
        let word = t(if d.busy() { "opening" } else { "open" });
        let open: Element<'a, Msg> = if d.ready() {
            small_primary(word, Some(Msg::Open), p)
        } else {
            // Nothing to send yet: the same button, dimmed.
            let word = plain(word, 12.0).color(p.accent_ink).font(geist(font::Weight::Medium));
            container(word)
                .padding([7.0, 17.0])
                .style(move |_| container::Style {
                    background: Some(Background::Color(Color { a: 0.4, ..p.accent_primary })),
                    border: Border { radius: 8.0.into(), ..Border::default() },
                    ..container::Style::default()
                })
                .into()
        };
        end(vec![small(t("cancel"), free.then_some(Msg::Close), p), open]).into()
    };
    all = all.push(last);
    sheet(scroll(container(all).padding(24), p), WIDTH, 720.0, c.glass)
}

pub fn access(d: &BugReport, c: &Ctx) -> Vec<Item<Msg>> {
    let t = |key: &str| c.catalog.t(&format!("bugReport.{key}"), &[]);
    let copy = || Item::button(t(if d.copied { "copied" } else { "copy" }), Some(Msg::Copy));
    if d.stage == Stage::Opened {
        return vec![Item::live(t("opened")), copy(), Item::button(t("close"), Some(Msg::Close))];
    }
    let free = d.stage == Stage::Editing;
    let goes = included(d, c).into_iter().chain([t("includedNothingElse")]).map(Item::text).collect();
    let mut out = vec![
        Item::text(t("intro")),
        Item::field(t("summaryLabel"), d.title.clone(), free.then(|| Msg::Title(String::new()))),
        Item::field(t("detailsLabel"), d.details(), free.then(|| Msg::Details(String::new())))
            .about(t("detailsPlaceholder")),
        Item::group(t("includedHeading"), goes),
        Item::text(t("publicNote")),
        Item::live(failed(d, c).unwrap_or_default()),
    ];
    if d.error.is_some() {
        out.push(copy());
    }
    if d.confirming {
        let ask = vec![Item::button(t("keepWriting"), Some(Msg::Keep)), Item::button(t("discard"), Some(Msg::Discard))];
        out.push(Item::group(t("discardPrompt"), ask));
    } else {
        out.push(Item::button(t("cancel"), free.then_some(Msg::Close)));
        out.push(Item::button(t(if free { "open" } else { "opening" }), d.ready().then_some(Msg::Open)));
    }
    out
}
