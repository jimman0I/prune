//! Settings, drawn from its blocks.
use super::blocks::IconChoice;
use iced::mouse::Interaction;
use iced::widget::pick_list::{self, Handle};
use iced::widget::{Column, Row, column, container, mouse_area, pick_list as list_box, row, space, text};
use iced::widget::{overlay, slider, text_input};
use iced::{Alignment, Background, Border, Color, Element, Length, Padding, Shadow, Vector, font};

use super::blocks::{self, Block, Check, Choice, Control, Entry, Look, Panel, Pick, Press, Swatch, TabLine, Tone};
use super::state::{Msg, SettingsPage, Slot, Tab};
use super::switch::switch;
use super::tabs::{Ctx, panels};
use crate::admin_restart;
use crate::applications::view::{chip, group, page_padding};
use crate::applications::widgets::{
    BadgeKind, LINE, badge, checkbox, icon, mono_label, plain, recommended_mark, with_alpha,
};
use crate::dashboard::page::{small, small_primary};
use crate::deep_clean::parts::{self, cross, hairline, radio};
use crate::reading::reading;
use crate::screen::{geist, mono};
use crate::soft::{Face, Look as SoftLook, SoftButton, mix};
use crate::theme::Palette;
use crate::uninstall::view::{danger, label, warning};
use prune_core::accent::contrast;

pub const PAGE_ID: &str = "settings-page";
type El<'a> = Element<'a, Msg>;

/// 3.x's `max-w-[110ch]` at 12.5 px.
const WORDS: f32 = 840.0;
/// The cookie list scrolls past this.
const LIST: f32 = 320.0;
/// A list that drops down shows this much of itself.
const MENU: f32 = 288.0;

const GRIP: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="#fff"><circle cx="9" cy="6" r="1.6"/><circle cx="15" cy="6" r="1.6"/><circle cx="9" cy="12" r="1.6"/><circle cx="15" cy="12" r="1.6"/><circle cx="9" cy="18" r="1.6"/><circle cx="15" cy="18" r="1.6"/></svg>"##;
const ARROW_UP: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 14l6-6 6 6"/></svg>"##;
const ARROW_DOWN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 10l6 6 6-6"/></svg>"##;
const TICK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>"##;
const CROSS: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round"><path d="M6 6l12 12M18 6L6 18"/></svg>"##;

pub fn view<'a>(s: &'a SettingsPage, c: Ctx<'a>) -> El<'a> {
    let p = c.app.palette;
    let title = text(c.t("settings.title"))
        .size(30)
        .line_height(1.0)
        .color(p.text_primary)
        .font(geist(font::Weight::Semibold))
        .shaping(text::Shaping::Advanced);
    let mut out = column![title, space().height(24), tabs(s, &c), space().height(24)];
    if let Some(why) = &s.save_error {
        out = out.push(trouble(c.with("settings.saveError", why), p)).push(space().height(20));
    }
    let cards = panels(s, &c).into_iter().map(|panel| card(panel, s, &c));
    let page =
        container(out.push(Column::with_children(cards).spacing(16))).padding(page_padding()).width(Length::Fill);
    parts::scroll(page, p).id(PAGE_ID).height(Length::Fill).into()
}

fn tabs<'a>(s: &SettingsPage, c: &Ctx<'a>) -> El<'a> {
    let p = c.app.palette;
    let face = |fill: Color, ink: Color| Face { fill, border: Color::TRANSPARENT, ink };
    let look = SoftLook {
        rest: face(Color::TRANSPARENT, p.text_secondary),
        hover: face(p.surface_hover, p.text_primary),
        press: face(p.surface_strong, p.text_primary),
        selected: Some(face(p.accent_primary_soft, p.accent_primary)),
        border_width: 0.0,
        radius: 8.0,
    };
    let one = |tab: Tab| -> El<'a> {
        let word = plain(c.t(&format!("settings.tabs.{}", tab.key())), 13.0).font(geist(font::Weight::Medium));
        SoftButton::new(word, look).padding([8.0, 16.0]).selected(tab == s.tab).on_press(Msg::Show(tab)).into()
    };
    Row::with_children(Tab::ALL.into_iter().map(one)).spacing(6).wrap().vertical_spacing(6).into()
}

fn trouble<'a>(words: String, p: &'static Palette) -> El<'a> {
    container(label(words, 12.5, p.danger_ink))
        .padding([12.0, 14.0])
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.danger_soft)),
            border: Border { color: with_alpha(p.danger, 0.25), width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .into()
}

fn card<'a>(panel: Panel, s: &'a SettingsPage, c: &Ctx<'a>) -> El<'a> {
    let p = c.app.palette;
    let mut out = Column::new();
    for (gap, block) in panel.0 {
        if gap > 0.0 {
            out = out.push(space().height(gap));
        }
        out = out.push(draw(block, s, c));
    }
    container(out.width(Length::Fill))
        .padding(25)
        .width(Length::Fill)
        .style(move |_| container::Style {
            background: Some(Background::Color(p.glass_bg)),
            border: Border { color: p.glass_border, width: 1.0, radius: 12.0.into() },
            ..container::Style::default()
        })
        .into()
}

fn ink(tone: Tone, p: &'static Palette) -> Color {
    match tone {
        Tone::Plain => p.text_primary,
        Tone::Quiet => p.text_secondary,
        Tone::Muted => p.text_muted,
        Tone::Good => p.success,
        Tone::Warning => p.warning,
        Tone::Danger => p.danger_ink,
    }
}

/// Sentences, no wider than can be read.
fn words<'a>(words: String, size: f32, tone: Tone, p: &'static Palette) -> El<'a> {
    reading(label(words, size, ink(tone, p)).line_height(1.6), WORDS)
}

fn draw<'a>(block: Block, s: &'a SettingsPage, c: &Ctx<'a>) -> El<'a> {
    let p = c.app.palette;
    match block {
        Block::Heading(word) => mono_label(word, 11.0, p.text_muted).into(),
        Block::Name(word) => {
            plain(word, 20.0).font(geist(font::Weight::Semibold)).line_height(1.2).color(p.text_primary).into()
        }
        Block::Rule => hairline(p.border_subtle),
        Block::Row(r) => setting(r, p),
        Block::Text { words: w, tone, size, mono: false, .. } => words(w, size, tone, p),
        Block::Text { words: w, tone, size, mono: true, .. } => {
            label(w, size, ink(tone, p)).font(mono(font::Weight::Normal)).into()
        }
        Block::Bullets(all) => {
            let line = |w: String| {
                let dot = container(space()).width(4).height(4).style(move |_| container::Style {
                    background: Some(Background::Color(p.text_muted)),
                    border: Border { radius: 2.0.into(), ..Border::default() },
                    ..container::Style::default()
                });
                let dot = container(dot).padding(Padding { top: 8.0, left: 8.0, right: 8.0, bottom: 0.0 });
                Element::from(row![dot, words(w, 12.5, Tone::Quiet, p)])
            };
            Column::with_children(all.into_iter().map(line)).spacing(4).into()
        }
        Block::Radios { choices, .. } => {
            let one = |o: Choice| {
                let word = label(o.word, 13.5, p.text_primary).font(geist(font::Weight::Medium));
                let word =
                    row![word].push(o.mark.map(|m| recommended_mark(m, p))).spacing(8).align_y(Alignment::Center);
                let lines = column![word, words(o.about, 12.5, Tone::Quiet, p)];
                radio(o.on, lines, Some(o.msg), p)
            };
            Column::with_children(choices.into_iter().map(one)).spacing(6).into()
        }
        Block::Field { slot, placeholder, value, mono, button, .. } => {
            let input = field(slot, &placeholder, &value, mono, p).width(Length::Fill);
            row![input].push(button.map(|b| draw_button(b, p))).spacing(8).align_y(Alignment::Center).into()
        }
        Block::Picks(fields) => {
            let one = |(name, picks): (String, Vec<Pick>)| {
                let picks = picks.into_iter().map(|pick| drop_down(pick, p));
                let picks = Row::with_children(picks).spacing(4).align_y(Alignment::Center);
                Element::from(column![mono_label(name, 11.0, p.text_muted), picks].spacing(6))
            };
            Row::with_children(fields.into_iter().map(one)).spacing(12).wrap().vertical_spacing(12).into()
        }
        Block::Buttons(all) => buttons(all, p),
        Block::Icons { all, .. } => icons(all, p),
        Block::Tabs(lines) => tab_lines(lines, p),
        Block::Swatches { all, .. } => swatches(all, p),
        Block::Channels { names, rgb } => channels(names, rgb, p),
        Block::Warn(w) => warning(w, p),
        Block::Boxes(all) => Column::with_children(all.into_iter().map(|e| boxed(e, p))).spacing(6).into(),
        Block::Frame(all) => frame(all.into_iter().map(|e| entry(e, p)).collect(), p),
        Block::CheckFrame(all) => frame(all.into_iter().map(|k| check_row(k, p)).collect(), p),
        Block::CheckBoxes(all) => {
            let rows = all.into_iter().take(crate::access::MAX_ROWS).map(|k| {
                container(check_row(k, p)).style(move |_| container::Style {
                    background: Some(Background::Color(p.surface_subtle)),
                    border: Border { radius: 8.0.into(), ..Border::default() },
                    ..container::Style::default()
                })
            });
            // The bar stands beside the rows, not on them.
            let rows = Column::with_children(rows.map(Element::from)).spacing(4);
            let rows = container(rows).padding(Padding { right: 12.0, ..Padding::ZERO });
            container(parts::scroll(rows, p)).max_height(LIST).into()
        }
        Block::Step { name, detail, passed } => {
            let (mark, tone) = if passed { (TICK, p.success) } else { (CROSS, p.danger) };
            let mark = container(icon(mark, 10.0, tone)).center_x(18).center_y(18).style(move |_| container::Style {
                background: Some(Background::Color(with_alpha(tone, 0.2))),
                border: Border { radius: 9.0.into(), ..Border::default() },
                ..container::Style::default()
            });
            let detail = label(detail, 11.0, p.text_muted).font(mono(font::Weight::Normal));
            row![mark, column![label(name, 12.5, p.text_primary), detail].spacing(2).width(Length::Fill)]
                .spacing(12)
                .into()
        }
        Block::Restart => admin_restart::view(&s.restart, c.app.catalog, p, Msg::RestartAdmin),
    }
}

fn setting<'a>(r: blocks::Row, p: &'static Palette) -> El<'a> {
    let mut lines = Column::new().spacing(4).width(Length::Fill);
    if !r.title.is_empty() {
        lines = lines.push(label(r.title, r.size, ink(r.tone, p)).font(geist(font::Weight::Medium)));
    }
    for (w, tone) in r.about {
        lines = lines.push(words(w, 12.5, tone, p));
    }
    row![lines].push(r.control.map(|control| draw_control(control, p))).spacing(16).align_y(Alignment::Center).into()
}

fn draw_control<'a>(control: Control, p: &'static Palette) -> El<'a> {
    match control {
        Control::Switch { on, word, press } => {
            let word = (!word.is_empty()).then(|| plain(word, 12.5).color(p.text_secondary));
            Row::new().push(word).push(switch(on, press, p)).spacing(12).align_y(Alignment::Center).into()
        }
        Control::Pick(pick) => drop_down(pick, p),
        Control::Number { slot, value, placeholder, unit, width, .. } => {
            row![field(slot, &placeholder, &value, true, p).width(width), plain(unit, 12.5).color(p.text_muted)]
                .spacing(8)
                .align_y(Alignment::Center)
                .into()
        }
        Control::Buttons(all) => buttons(all, p),
        Control::With(before, then) => {
            row![draw_button(before, p), draw_control(*then, p)].spacing(12).align_y(Alignment::Center).into()
        }
        Control::Chips(all) => group(all.into_iter().map(|o| chip(o.word, o.on, o.msg, p)).collect(), p),
        Control::Radios(all) => {
            let one = |o: Choice| {
                let words =
                    row![plain(o.word, 12.5).color(p.text_primary)].push(o.mark.map(|m| recommended_mark(m, p)));
                radio(o.on, words.spacing(8).align_y(Alignment::Center), Some(o.msg), p)
            };
            Column::with_children(all.into_iter().map(one)).spacing(2).into()
        }
    }
}

/// The accents side by side: a square of each colour with its name under it,
/// a tick in the one that is on, and a plus where no colour of your own is yet.
fn swatches<'a>(all: Vec<Swatch>, p: &'static Palette) -> El<'a> {
    let face = |fill: Color| Face { fill, border: Color::TRANSPARENT, ink: p.text_primary };
    let look = SoftLook {
        rest: face(Color::TRANSPARENT),
        hover: face(p.surface_hover),
        press: face(p.surface_strong),
        selected: Some(face(p.surface_hover)),
        border_width: 0.0,
        radius: 10.0,
    };
    let one = |s: Swatch| -> El<'a> {
        let fill = s.colour.map_or(Color::TRANSPARENT, |[r, g, b]| Color::from_rgb8(r, g, b));
        let mark: El<'a> = match s.colour {
            Some(c) if s.on => {
                // Black or white, whichever shows on this colour.
                let ink = if contrast(c, [0; 3]) > contrast(c, [255; 3]) { Color::BLACK } else { Color::WHITE };
                icon(TICK, 13.0, ink)
            }
            Some(_) => space().into(),
            None => plain("+", 18.0).color(p.text_secondary).into(),
        };
        let edge = if s.on { p.text_primary } else { p.control_border };
        let square = container(mark).center_x(34).center_y(34).style(move |_| container::Style {
            background: Some(Background::Color(fill)),
            border: Border { color: edge, width: if s.on { 2.0 } else { 1.0 }, radius: 10.0.into() },
            ..container::Style::default()
        });
        let word = plain(s.word, 11.5).color(if s.on { p.text_primary } else { p.text_secondary });
        let both = column![square, word].spacing(6).align_x(Alignment::Center).width(Length::Fixed(56.0));
        SoftButton::new(both, look).padding([8.0, 6.0]).selected(s.on).on_press(s.msg).into()
    };
    Row::with_children(all.into_iter().map(one)).spacing(4).wrap().vertical_spacing(4).into()
}

/// The app icons to pick from, the one in use framed.
fn icons<'a>(all: Vec<IconChoice>, p: &'static Palette) -> El<'a> {
    let face = |fill: Color| Face { fill, border: Color::TRANSPARENT, ink: p.text_primary };
    let look = SoftLook {
        rest: face(Color::TRANSPARENT),
        hover: face(p.surface_hover),
        press: face(p.surface_strong),
        selected: Some(face(p.surface_hover)),
        border_width: 0.0,
        radius: 12.0,
    };
    let one = |i: IconChoice| -> El<'a> {
        let edge = if i.on { p.accent_primary } else { p.control_border };
        let drawing = iced::widget::image(crate::appicon::picture(i.look)).width(32).height(32);
        // The taskbar's own colour behind it, so it looks here as it will there.
        let ground = if i.look.light { Color::from_rgb8(238, 238, 238) } else { Color::from_rgb8(32, 32, 32) };
        let square = container(drawing).center_x(48).center_y(48).style(move |_| container::Style {
            background: Some(ground.into()),
            border: Border { color: edge, width: if i.on { 2.0 } else { 1.0 }, radius: 12.0.into() },
            ..container::Style::default()
        });
        let word = plain(i.word, 11.5).color(if i.on { p.text_primary } else { p.text_secondary });
        let both = column![square, word].spacing(6).align_x(Alignment::Center).width(Length::Fixed(76.0));
        SoftButton::new(both, look).padding([8.0, 4.0]).selected(i.on).on_press(i.msg).into()
    };
    Row::with_children(all.into_iter().map(one)).spacing(4).wrap().vertical_spacing(4).into()
}

/// The side bar's tabs. A line with a grip is dragged to another's place.
fn tab_lines<'a>(lines: Vec<TabLine>, p: &'static Palette) -> El<'a> {
    let dragging = lines.iter().any(|l| l.held);
    let look = SoftLook {
        rest: Face { fill: Color::TRANSPARENT, border: Color::TRANSPARENT, ink: p.text_secondary },
        hover: Face { fill: p.surface_hover, border: Color::TRANSPARENT, ink: p.text_primary },
        press: Face { fill: p.surface_strong, border: Color::TRANSPARENT, ink: p.text_primary },
        selected: None,
        border_width: 0.0,
        radius: 8.0,
    };
    let one = |line: TabLine| -> El<'a> {
        let TabLine { screen, name, on, flip, moves, held } = line;
        let grip: El<'a> = match moves {
            Some(_) => mouse_area(container(icon(GRIP, 14.0, p.text_muted)).center_x(20).center_y(30))
                .on_press(Msg::TabGrab(screen))
                .interaction(if dragging { Interaction::Grabbing } else { Interaction::Grab })
                .into(),
            None => space().width(20).into(),
        };
        let mark = icon(crate::rail::icon_source(screen), 16.0, p.text_secondary);
        let word = plain(name, 13.0).color(p.text_primary).width(Length::Fill);
        let mut all = row![grip, mark, word].spacing(10).align_y(Alignment::Center).width(Length::Fill);
        for (arrow, (_, msg)) in [ARROW_UP, ARROW_DOWN].into_iter().zip(moves.into_iter().flatten()) {
            let ink = if msg.is_some() { p.text_secondary } else { mix(p.bg_base, p.text_muted, 0.4) };
            let face = container(icon(arrow, 14.0, ink)).center_x(28).center_y(28);
            all = all.push(SoftButton::new(face, look).padding([0.0, 0.0]).on_press_maybe(msg));
        }
        all = all.push(switch(on, Some(flip), p));
        let line = container(all).padding([2.0, 8.0]).style(move |_| container::Style {
            background: held.then_some(Background::Color(p.surface_hover)),
            border: Border { radius: 10.0.into(), ..Border::default() },
            ..container::Style::default()
        });
        match dragging {
            true => mouse_area(line).on_enter(Msg::TabOver(screen)).into(),
            false => line.into(),
        }
    };
    let all = Column::with_children(lines.into_iter().map(one)).spacing(2);
    // Let go here, or taken out of the list: the drag is over.
    match dragging {
        true => mouse_area(all).on_release(Msg::TabDrop).on_exit(Msg::TabDrop).into(),
        false => all.into(),
    }
}

/// Red, green and blue on sliders; the colour is taken when one is let go.
fn channels<'a>(names: [String; 3], rgb: [u8; 3], p: &'static Palette) -> El<'a> {
    let rows = names.into_iter().zip(rgb).enumerate().map(|(channel, (name, value))| {
        let track = slider(0..=255u8, value, move |v| Msg::Channel(channel, v))
            .on_release(Msg::ChannelsDone)
            .width(Length::Fixed(260.0))
            .style(move |_, _| slider::Style {
                rail: slider::Rail {
                    backgrounds: (Background::Color(p.accent_primary), Background::Color(p.surface_strong)),
                    width: 4.0,
                    border: Border { radius: 2.0.into(), ..Border::default() },
                },
                handle: slider::Handle {
                    shape: slider::HandleShape::Circle { radius: 7.0 },
                    background: Background::Color(p.text_primary),
                    border_width: 1.0,
                    border_color: p.control_border,
                },
            });
        let name = plain(name, 12.0).color(p.text_secondary).width(Length::Fixed(64.0));
        let figure = plain(value.to_string(), 12.0).font(mono(font::Weight::Normal)).color(p.text_muted);
        Element::from(row![name, track, figure].spacing(12).align_y(Alignment::Center))
    });
    Column::with_children(rows).spacing(6).into()
}

fn draw_button<'a>(b: Press, p: &'static Palette) -> El<'a> {
    match b.look {
        Look::Ghost => small(b.word, b.press, p),
        Look::Primary => small_primary(b.word, b.press, p),
        Look::Danger => danger(b.word, 12.0, [7.0, 17.0], b.press, p),
    }
}

fn buttons<'a>(all: Vec<Press>, p: &'static Palette) -> El<'a> {
    let all = all.into_iter().map(|b| draw_button(b, p));
    Row::with_children(all).spacing(8).align_y(Alignment::Center).wrap().vertical_spacing(8).into()
}

fn field<'a>(
    slot: Slot,
    placeholder: &str,
    value: &str,
    in_mono: bool,
    p: &'static Palette,
) -> text_input::TextInput<'a, Msg> {
    let weight = font::Weight::Normal;
    text_input(placeholder, value)
        .on_input(move |text| Msg::Type(slot, text))
        .on_submit(Msg::Submit(slot))
        .padding([8.0, 12.0])
        .size(12.5)
        .line_height(LINE)
        .font(if in_mono { mono(weight) } else { geist(weight) })
        .style(move |_, status| {
            let focused = matches!(status, text_input::Status::Focused { .. });
            text_input::Style {
                background: Background::Color(p.surface_hover),
                border: Border {
                    color: if focused { with_alpha(p.accent_primary, 0.5) } else { p.border_subtle },
                    width: 1.0,
                    radius: 8.0.into(),
                },
                icon: p.text_muted,
                placeholder: p.text_muted,
                value: p.text_primary,
                selection: p.accent_primary_soft,
            }
        })
}

/// One line of a list that drops down.
#[derive(Debug, Clone, PartialEq)]
struct Line(usize, String);

impl std::fmt::Display for Line {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.1)
    }
}

fn drop_down<'a>(pick: Pick, p: &'static Palette) -> El<'a> {
    let lines: Vec<Line> = pick.choices.iter().enumerate().map(|(i, o)| Line(i, o.word.clone())).collect();
    let chosen = pick.choices.iter().position(|o| o.on).map(|i| lines[i].clone());
    let messages: Vec<Msg> = pick.choices.into_iter().map(|o| o.msg).collect();
    let tall = lines.len() as f32 * (12.5 * LINE + 16.0);
    let weight = font::Weight::Normal;
    list_box(lines, chosen, move |line: Line| messages[line.0].clone())
        .padding(Padding { top: 8.0, bottom: 8.0, left: 12.0, right: 10.0 })
        .text_size(12.5)
        .text_line_height(LINE)
        .text_shaping(text::Shaping::Advanced)
        .font(if pick.mono { mono(weight) } else { geist(weight) })
        .handle(Handle::Arrow { size: Some(10.0.into()) })
        .menu_height(tall.min(MENU))
        .style(move |_, status| {
            let edge = match status {
                pick_list::Status::Active => p.border_subtle,
                pick_list::Status::Hovered => p.border_hover,
                pick_list::Status::Opened { .. } => p.accent_primary,
            };
            pick_list::Style {
                text_color: p.text_primary,
                placeholder_color: p.text_muted,
                handle_color: p.text_muted,
                background: Background::Color(p.bg_panel),
                border: Border { color: edge, width: 1.0, radius: 8.0.into() },
            }
        })
        .menu_style(move |_| overlay::menu::Style {
            background: Background::Color(p.bg_panel),
            border: Border { color: p.border_hover, width: 1.0, radius: 8.0.into() },
            text_color: p.text_primary,
            selected_text_color: p.accent_primary,
            selected_background: Background::Color(p.accent_primary_soft),
            shadow: Shadow {
                color: Color { a: 0.35, ..Color::BLACK },
                offset: Vector::new(0.0, 8.0),
                blur_radius: 24.0,
            },
        })
        .into()
}

/* --------------------------------------------------------------- lists */

/// Rows in one frame, with a line between each two.
fn frame<'a>(rows: Vec<El<'a>>, p: &'static Palette) -> El<'a> {
    let mut out = Column::new();
    for (i, one) in rows.into_iter().enumerate() {
        out = out.push((i > 0).then(|| hairline(p.border_subtle))).push(one);
    }
    container(out)
        .padding(1)
        .width(Length::Fill)
        .style(move |_| container::Style {
            border: Border { color: p.border_subtle, width: 1.0, radius: 8.0.into() },
            ..container::Style::default()
        })
        .into()
}

fn entry<'a>(e: Entry, p: &'static Palette) -> El<'a> {
    let name = if e.mono {
        label(e.words, 12.0, p.text_primary).font(mono(font::Weight::Normal))
    } else {
        label(e.words, 13.0, p.text_primary).font(geist(font::Weight::Medium))
    };
    let about = (!e.about.is_empty()).then(|| label(e.about, 12.0, p.text_muted));
    let badge = (!e.badge.is_empty()).then(|| badge(&e.badge, BadgeKind::Muted, p));
    row![]
        .push(badge)
        .push(column![name].push(about).width(Length::Fill))
        .push(cross(Some(e.remove.1), p))
        .spacing(8)
        .padding([6.0, 12.0])
        .align_y(Alignment::Center)
        .into()
}

fn boxed<'a>(e: Entry, p: &'static Palette) -> El<'a> {
    container(entry(e, p))
        .style(move |_| container::Style {
            background: Some(Background::Color(p.surface_subtle)),
            border: Border { radius: 8.0.into(), ..Border::default() },
            ..container::Style::default()
        })
        .into()
}

/// The whole row but its cross ticks it.
fn check_row<'a>(k: Check, p: &'static Palette) -> El<'a> {
    let ink = if k.on { p.text_primary } else { p.text_muted };
    let name = label(k.words, 12.5, ink).font(mono(font::Weight::Normal));
    let about = (!k.about.is_empty()).then(|| label(k.about, 12.0, p.text_muted));
    let words = row![name].push(about).spacing(12).wrap().vertical_spacing(2);
    let end = (!k.end.is_empty()).then(|| mono_label(k.end, 11.0, p.text_muted));
    let target = row![checkbox(k.on, true, k.press.clone(), p), container(words).width(Length::Fill)]
        .spacing(8)
        .align_y(Alignment::Center);
    let target = mouse_area(target).on_press(k.press).interaction(iced::mouse::Interaction::Pointer);
    row![target]
        .push((!k.badge.is_empty()).then(|| badge(&k.badge, BadgeKind::Neutral, p)))
        .push(end)
        .push(k.remove.map(|(_, msg)| cross(Some(msg), p)))
        .spacing(12)
        .padding([6.0, 12.0])
        .align_y(Alignment::Center)
        .into()
}
