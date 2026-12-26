//! The panel beside the tree (3.x `DeepClean.jsx`'s `ScanLog` and `scanLog.js`):
//! what each rule came to, the moment it is known. It keeps to its end while it
//! grows, unless the person has scrolled up to read.
use std::collections::HashMap;

use iced::advanced::layout::{self, Layout};
use iced::advanced::renderer::{self, Quad};
use iced::advanced::widget::operation::{Scrollable, scrollable::RelativeOffset};
use iced::advanced::widget::{Id, Operation, Tree, tree};
use iced::advanced::{Clipboard, Renderer as _, Shell, Widget};
use iced::widget::{column, container, responsive, row, scrollable, space, text};
use iced::{Alignment, Background, Border, Color, Element, Event, Length, Padding, Rectangle, Size, Vector, mouse};
use prune_core::clean::engine::{RuleProgress, RuleResult, RuleScan};
use prune_core::i18n::{FluentValue, count, grouped};

use super::motion::{arrive, spinner};
use super::state::{DeepClean, Msg};
use super::tree::Ctx;
use super::words::{category_name, rule_name};
use crate::applications::view::scrollbar_style;
use crate::applications::widgets::mono_plain;
use crate::measure;
use crate::theme::Palette;

pub const LOG_ID: &str = "deep-clean-log";
const SCROLLBAR: f32 = 10.0;
const SIZE: f32 = 11.5;
/// Between a line's name, its dashes and its answer.
const GAP: f32 = 8.0;
/// Within this many px of the end counts as at it.
const NEAR: f32 = 24.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Size,
    Warning,
    Muted,
}

/// One line: a rule, and what was found or done.
#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    pub label: String,
    pub detail: String,
    pub tone: Tone,
}

fn line(label: String, detail: String, tone: Tone) -> Line {
    Line { label, detail, tone }
}

/// "0 B" is four different answers, and the log is where they are told apart.
pub fn scanned(name: String, scan: &RuleScan, c: &Ctx) -> Line {
    let say = |key: &str| c.t(&format!("deepClean.log.scan.{key}"));
    let Some(bytes) = scan.size_bytes else { return line(name, say("nothingToMeasure"), Tone::Muted) };
    if !scan.accessible {
        // To an administrator it is Windows' own folder, not a missing right.
        let word = if c.elevated { c.t("deepCleanV3.protected.item") } else { say("needsAdmin") };
        return line(name, word, Tone::Warning);
    }
    if !scan.present {
        return line(name, say("notInstalled"), Tone::Muted);
    }
    if bytes == 0 {
        return line(name, say("empty"), Tone::Muted);
    }
    let size = c.size(bytes);
    if scan.incomplete.is_some() {
        let partial = c.catalog.t("deepClean.log.scan.partial", &[("size", FluentValue::from(size))]);
        return line(name, partial, Tone::Warning);
    }
    line(name, size, Tone::Size)
}

/// The line starts with what happened to the rule's files, not with what was chosen.
pub fn cleaned(name: String, result: &RuleResult, c: &Ctx) -> Line {
    let word = |key: &str| c.t(&format!("deepClean.log.execute.{key}"));
    let with = |key: &str, args: &[(&str, FluentValue)]| c.catalog.t(&format!("deepClean.log.execute.{key}"), args);
    let verb = |key: &str| with(key, &[("name", FluentValue::from(name.as_str()))]);
    // What came out of its folder; whether that was freed or moved is the verb's to say.
    let bytes = result.freed_bytes + result.moved_bytes;
    let held = result.skipped.len();
    if let Some(why) = &result.error {
        return line(name, why.clone(), Tone::Warning);
    }
    if let Some(n) = result.registry_keys_removed {
        return if n > 0 {
            line(verb("clear"), with("registryEntries", &[("n", count(n as usize))]), Tone::Size)
        } else {
            line(verb("clear"), word("alreadyAbsent"), Tone::Muted)
        };
    }
    if result.vacuumed || result.edited {
        // Ran, which is not the same as worked: a refused edit is told as one.
        let (label, bytes) =
            if result.vacuumed { (verb("compact"), result.freed_bytes) } else { (verb("trim"), bytes) };
        return if bytes > 0 {
            line(label, c.size(bytes), Tone::Size)
        } else if held > 0 {
            line(label, with("skipped", &[("n", count(held))]), Tone::Warning)
        } else {
            line(label, word("alreadyEmpty"), Tone::Muted)
        };
    }
    if let Some(wiped) = &result.wiped {
        let written = [("size", FluentValue::from(c.size(wiped.bytes_written)))];
        return if wiped.reason.is_some() {
            line(verb("wipe"), with("wipeStopped", &written), Tone::Warning)
        } else {
            line(verb("wipe"), with("wiped", &written), Tone::Size)
        };
    }
    let label = verb(if result.recycled {
        "recycle"
    } else if result.quarantine_batch.as_ref().is_some_and(|b| !b.is_empty()) {
        "quarantine"
    } else {
        "delete"
    });
    if bytes > 0 {
        let size = c.size(bytes);
        let detail = if held > 0 {
            with("lockedAfterSize", &[("size", FluentValue::from(size)), ("n", count(held))])
        } else {
            size
        };
        line(label, detail, Tone::Size)
    } else if held > 0 {
        line(label, with("locked", &[("n", count(held))]), Tone::Warning)
    } else {
        line(label, word("alreadyEmpty"), Tone::Muted)
    }
}

/// The lines of whichever is on: a clean's while one runs, else the last scan's.
pub fn lines(s: &DeepClean, c: &Ctx) -> Vec<Line> {
    let rules: HashMap<&str, _> = s.rows().map(|r| (r.rule.id.as_str(), &r.rule)).collect();
    // Three rules are called "Cache", so the program goes in front.
    let name = |id: &str| match rules.get(id) {
        Some(rule) => format!("{} \u{b7} {}", category_name(c.catalog, &rule.category), rule_name(c.catalog, rule)),
        None => id.to_owned(),
    };
    if s.cleaning {
        s.clean.log.iter().map(|r| cleaned(name(&r.id), r, c)).collect()
    } else {
        s.scan.log.iter().map(|r| scanned(name(&r.id), r, c)).collect()
    }
}

/// How many rules are done, of how many.
pub fn counter(s: &DeepClean) -> (usize, usize) {
    if s.cleaning { (s.clean.done, s.clean.total) } else { (s.scan.done, s.scan.total) }
}

/// What a rule that takes a while is doing: some go minutes without a new line.
pub fn progress(s: &DeepClean, c: &Ctx) -> Option<String> {
    let now = if s.cleaning {
        &s.clean.progress
    } else if s.scanning {
        &s.scan.progress
    } else {
        return None;
    };
    Some(match &now.as_ref()?.1 {
        // The bar at the foot says how far a removal is.
        RuleProgress::Remove { .. } => return None,
        RuleProgress::Walk(walk) => {
            let items = FluentValue::from(grouped(walk.entries));
            c.catalog.t("deepClean.scanLog.searching", &[("items", items)])
        }
        RuleProgress::Wipe(wipe) => {
            let size = |bytes: u64| FluentValue::from(c.size(bytes));
            let (written, total) = (size(wipe.bytes_written), size(wipe.total_bytes));
            if wipe.passes > 1 {
                let (pass, passes) = (count(wipe.pass as usize), count(wipe.passes as usize));
                let args = [("a", pass), ("b", passes), ("c", written), ("d", total)];
                c.catalog.t("deepCleanV3.wipe.progressPass", &args)
            } else {
                c.catalog.t("deepClean.scanLog.wiping", &[("written", written), ("total", total)])
            }
        }
    })
}

/// What stands in the panel while it has no lines.
pub fn empty(s: &DeepClean, c: &Ctx) -> String {
    c.t(if s.scanning || s.cleaning {
        "deepClean.scanLog.starting"
    } else if s.restored {
        "deepCleanV3.cache.usingLastScan"
    } else {
        "deepClean.scanLog.idle"
    })
}

/// For a screen reader: that a scan has begun, and that it is over. Not each
/// rule, which would be a hundred and twenty-nine interruptions.
pub fn announcement(s: &DeepClean, c: &Ctx) -> Option<String> {
    let (done, total) = counter(s);
    if s.scanning || s.cleaning {
        Some(c.catalog.t("deepClean.scanLog.scanningAnnounce", &[("total", count(total))]))
    } else if done > 0 {
        let args = [("scanned", count(done)), ("total", count(total))];
        Some(c.catalog.t("deepClean.scanLog.finishedAnnounce", &args))
    } else {
        None
    }
}

fn filled(colour: Color) -> impl Fn(&iced::Theme) -> container::Style {
    move |_| container::Style { background: Some(Background::Color(colour)), ..container::Style::default() }
}

/// How far along, as a line: what is done in the accent, the rest quiet.
pub fn bar<'a>(done: usize, total: usize, height: f32, p: Palette) -> Element<'a, Msg> {
    let part = |share: usize| Length::FillPortion(u16::try_from(share).unwrap_or(u16::MAX));
    let done = done.min(total);
    let mut bar = row![];
    if done > 0 {
        bar = bar.push(container(space()).width(part(done)).height(height).style(filled(p.accent_primary)));
    }
    if done < total {
        bar = bar.push(container(space()).width(part(total - done)).height(height).style(filled(p.surface_hover)));
    }
    bar.into()
}

/// Fills the space it is given.
pub fn view<'a>(s: &'a DeepClean, c: Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let running = s.scanning || s.cleaning;
    let (done, total) = counter(s);

    let mut title = row![].spacing(8).align_y(Alignment::Center);
    if running {
        title = title.push(spinner(12.0, p.accent_primary));
    }
    title = title.push(mono_plain(c.t("deepClean.scanLog.header"), 11.0).color(p.text_muted));
    let mut header = row![title, space().width(Length::Fill)].align_y(Alignment::Center);
    if total > 0 {
        header = header.push(mono_plain(format!("{done} / {total}"), SIZE).color(p.text_secondary));
    }

    let mut col = column![
        container(header).padding([12.0, 16.0]),
        container(space()).width(Length::Fill).height(1).style(filled(p.border_subtle)),
    ];
    if total > 0 {
        col = col.push(bar(done, total, 2.0, *p));
    }
    if let Some(words) = progress(s, &c) {
        let words = mono_plain(words, 12.0).color(p.text_secondary).wrapping(text::Wrapping::Word);
        col = col.push(container(words).padding(Padding { top: 12.0, right: 16.0, bottom: 0.0, left: 16.0 }));
    }
    let list = responsive(move |size| {
        let width = (size.width - SCROLLBAR - 32.0).max(0.0);
        let lines = lines(s, &c);
        let inside: Element<'a, Msg> = if lines.is_empty() {
            mono_plain(empty(s, &c), 12.0).color(p.text_muted).wrapping(text::Wrapping::Word).into()
        } else {
            column(lines.into_iter().map(|l| drawn(l, width, &c))).spacing(4).into()
        };
        let body = container(inside).width(Length::Fill).padding([12.0, 16.0]);
        Element::new(Tail {
            content: scrollable(body)
                .id(LOG_ID)
                .direction(scrollable::Direction::Vertical(
                    scrollable::Scrollbar::new().width(SCROLLBAR).scroller_width(SCROLLBAR).spacing(0),
                ))
                .width(Length::Fill)
                .height(Length::Fill)
                .style(move |theme, status| scrollbar_style(theme, status, p))
                .into(),
        })
    });
    container(col.push(list))
        .padding(1)
        .width(Length::Fill)
        .height(Length::Fill)
        .clip(true)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.glass_bg)),
            border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .into()
}

/// The answer is never cut for the name's sake, unless it is itself too long (a
/// failure's reason): then both give way.
pub fn fitted(line: &Line, width: f32) -> (String, String) {
    // A gap on each side of the dashes, even where no dash is left to see.
    let width = width - 2.0 * GAP;
    let detail = measure::fit(&line.detail, width * 0.6, SIZE, true);
    let left = width - measure::width(&detail, SIZE, true).ceil();
    (measure::fit(&line.label, left, SIZE, true), detail)
}

fn drawn<'a>(line: Line, width: f32, c: &Ctx<'a>) -> Element<'a, Msg> {
    let p = c.palette;
    let ink = match line.tone {
        Tone::Size => p.text_primary,
        Tone::Warning => p.warning,
        Tone::Muted => p.text_muted,
    };
    let (label, detail) = fitted(&line, width);
    row![
        arrive(mono_plain(label, SIZE), p.text_secondary),
        Element::new(Dashes(p.border_subtle)),
        arrive(mono_plain(detail, SIZE), ink),
    ]
    .spacing(GAP)
    .align_y(Alignment::Center)
    .into()
}

/// The dashed line between a name and its answer (a 1 px `border-dashed`).
struct Dashes(Color);

impl<M> Widget<M, iced::Theme, iced::Renderer> for Dashes {
    fn size(&self) -> Size<Length> {
        Size::new(Length::Fill, Length::Fixed(1.0))
    }
    fn layout(&mut self, _: &mut Tree, _: &iced::Renderer, limits: &layout::Limits) -> layout::Node {
        layout::atomic(limits, Length::Fill, Length::Fixed(1.0))
    }
    fn draw(
        &self,
        _: &Tree,
        renderer: &mut iced::Renderer,
        _: &iced::Theme,
        _: &renderer::Style,
        layout: Layout<'_>,
        _: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let line = layout.bounds();
        if !line.intersects(viewport) {
            return;
        }
        let mut x = line.x;
        while x < line.x + line.width {
            let width = (line.x + line.width - x).min(3.0);
            let bounds = Rectangle { x, width, ..line };
            renderer.fill_quad(Quad { bounds, ..Quad::default() }, Background::Color(self.0));
            x += 6.0;
        }
    }
}

/// A scrollable that stays at its end as it grows, until it is scrolled away
/// from it, and again once it is scrolled back.
struct Tail<'a, M> {
    content: Element<'a, M>,
}

struct AtEnd(bool);

/// Reads how far a scrollable is from its end, or sends it there.
struct Ask {
    left: Option<f32>,
    go: bool,
}

impl Operation for Ask {
    fn traverse(&mut self, _: &mut dyn FnMut(&mut dyn Operation)) {}
    fn scrollable(&mut self, _: Option<&Id>, seen: Rectangle, all: Rectangle, at: Vector, state: &mut dyn Scrollable) {
        self.left = Some(all.height - seen.height - at.y);
        if self.go {
            state.snap_to(RelativeOffset { x: None, y: Some(1.0) });
        }
    }
}

impl<M> Widget<M, iced::Theme, iced::Renderer> for Tail<'_, M> {
    fn tag(&self) -> tree::Tag {
        tree::Tag::of::<AtEnd>()
    }
    fn state(&self) -> tree::State {
        tree::State::new(AtEnd(true))
    }
    fn children(&self) -> Vec<Tree> {
        vec![Tree::new(&self.content)]
    }
    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(std::slice::from_ref(&self.content));
    }
    fn size(&self) -> Size<Length> {
        self.content.as_widget().size()
    }
    fn layout(&mut self, tree: &mut Tree, renderer: &iced::Renderer, limits: &layout::Limits) -> layout::Node {
        let child = self.content.as_widget_mut().layout(&mut tree.children[0], renderer, limits);
        let node = layout::Node::with_children(child.size(), vec![child]);
        if tree.state.downcast_ref::<AtEnd>().0 {
            let inner = Layout::new(&node).children().next().expect("one child");
            let mut go = Ask { left: None, go: true };
            self.content.as_widget_mut().operate(&mut tree.children[0], inner, renderer, &mut go);
        }
        node
    }
    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &iced::Renderer, op: &mut dyn Operation) {
        let inner = layout.children().next().expect("one child");
        self.content.as_widget_mut().operate(&mut tree.children[0], inner, renderer, op);
    }
    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &iced::Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        let inner = layout.children().next().expect("one child");
        let content = self.content.as_widget_mut();
        content.update(&mut tree.children[0], event, inner, cursor, renderer, clipboard, shell, viewport);
        // Only the person moves it away from its end.
        if matches!(event, Event::Mouse(_) | Event::Touch(_)) {
            let mut ask = Ask { left: None, go: false };
            content.operate(&mut tree.children[0], inner, renderer, &mut ask);
            if let Some(left) = ask.left {
                tree.state.downcast_mut::<AtEnd>().0 = left < NEAR;
            }
        }
    }
    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &iced::Renderer,
    ) -> mouse::Interaction {
        let inner = layout.children().next().expect("one child");
        self.content.as_widget().mouse_interaction(&tree.children[0], inner, cursor, viewport, renderer)
    }
    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut iced::Renderer,
        theme: &iced::Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        let inner = layout.children().next().expect("one child");
        self.content.as_widget().draw(&tree.children[0], renderer, theme, style, inner, cursor, viewport);
    }
}
