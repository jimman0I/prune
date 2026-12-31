//! The small pieces the table is built from: badges, the checkbox, buttons,
//! line icons and the lettered tile, in the app's style (3.x's `.btn-ghost`,
//! `.btn-remove`, `RowCheckbox`, the 11 px uppercase mono badges), and the
//! wrapping row the search box and filters sit in.
//!
//! No emoji and no glyphs from a font: icons are small line SVGs, tinted with
//! the text colour.

use iced::advanced::layout::{self, Layout};
use iced::advanced::widget::{Operation, Tree};
use iced::advanced::{Clipboard, Shell, Widget, overlay, renderer};
use iced::widget::{button, container, image, row, space, svg, text};
use iced::{Alignment, Background, Border, Color, Element, Event, Length, Rectangle, Size, Vector, font, mouse};

use prune_core::programs::view::{TILE_INK, tile_color, tile_letter};

use crate::screen::{geist, mono};
use crate::soft::{Face, Look, SoftButton};
use crate::theme::Palette;

pub const TICK: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="3.5" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>"##;
pub const SEARCH: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.35-4.35"/></svg>"##;
pub const ARROW_UP: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="3.2"><polyline points="18 15 12 9 6 15"/></svg>"##;
pub const ARROW_DOWN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="3.2"><polyline points="6 9 12 15 18 9"/></svg>"##;
pub const BIN: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="#fff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 6h18"/><path d="M8 6V4h8v2"/><path d="M6 6l1 14h10l1-14"/><path d="M10 11v5"/><path d="M14 11v5"/></svg>"##;

/// The browser's line height (Tailwind's preflight sets 1.5 on `html`).
pub const LINE: f32 = 1.5;

/// A line icon in `color`.
pub fn icon<'a, M: 'a>(source: &'static str, size: f32, color: Color) -> Element<'a, M> {
    svg(svg::Handle::from_memory(source.as_bytes()))
        .width(size)
        .height(size)
        .style(move |_, _| svg::Style { color: Some(color) })
        .into()
}

/// Text in the app's fonts. Advanced shaping so Arabic joins and Thai stacks;
/// the bundled fonts cover Latin and the system's cover the rest.
pub fn label<'a>(content: impl text::IntoFragment<'a>, size: f32, color: Color) -> text::Text<'a> {
    plain(content, size).color(color)
}

/// [`label`] without a colour of its own: it takes its container's (a
/// button's colour changes with its state).
pub fn plain<'a>(content: impl text::IntoFragment<'a>, size: f32) -> text::Text<'a> {
    text(content)
        .size(size)
        .line_height(LINE)
        .font(geist(font::Weight::Normal))
        .shaping(text::Shaping::Advanced)
        .wrapping(text::Wrapping::None)
}

pub fn mono_label<'a>(content: impl text::IntoFragment<'a>, size: f32, color: Color) -> text::Text<'a> {
    mono_plain(content, size).color(color)
}

/// [`mono_label`] in its container's colour.
pub fn mono_plain<'a>(content: impl text::IntoFragment<'a>, size: f32) -> text::Text<'a> {
    text(content)
        .size(size)
        .line_height(LINE)
        .font(mono(font::Weight::Normal))
        .shaping(text::Shaping::Advanced)
        .wrapping(text::Wrapping::None)
}

pub fn with_alpha(c: Color, a: f32) -> Color {
    Color { a, ..c }
}

/// `src` painted over the opaque `dst`.
pub fn over(src: Color, dst: Color) -> Color {
    let a = src.a;
    Color {
        r: src.r * a + dst.r * (1.0 - a),
        g: src.g * a + dst.g * (1.0 - a),
        b: src.b * a + dst.b * (1.0 - a),
        a: 1.0,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BadgeKind {
    /// Where it came from, which browser: none of them is a warning.
    Neutral,
    /// Unsigned, Hidden, Disabled: a fact, not an accusation.
    Muted,
    Danger,
    Success,
    /// Installed under the install monitor.
    Accent,
}

/// How wide an 11 px mono badge with `chars` characters is: the JetBrains
/// Mono advance (0.6 em), 4 px of padding and a 1 px border each side.
pub fn badge_width(chars: usize) -> f32 {
    chars as f32 * 11.0 * 0.6 + 10.0
}

/// An 11 px mono chip in sentence case (`text-[11px] font-mono px-1 py-px
/// rounded border`; capitals and letter-spacing dropped in 3.3.0).
pub fn badge<'a, M: 'a>(word: &str, kind: BadgeKind, p: &'static Palette) -> Element<'a, M> {
    let (background, ink, edge) = match kind {
        BadgeKind::Neutral => (p.surface_hover, p.text_secondary, p.border_subtle),
        BadgeKind::Muted => (p.surface_hover, p.text_muted, p.border_subtle),
        BadgeKind::Danger => (p.danger_soft, p.danger, with_alpha(p.danger, 0.25)),
        BadgeKind::Success => (p.success_soft, p.success, with_alpha(p.success, 0.25)),
        BadgeKind::Accent => (with_alpha(p.accent_primary, 0.10), p.accent_primary, with_alpha(p.accent_primary, 0.25)),
    };
    chip_box(word.to_owned(), background, ink, edge)
}

/// The badge shape in any colours (the New column's chip uses the control border).
pub fn chip_box<'a, M: 'a>(word: String, background: Color, ink: Color, edge: Color) -> Element<'a, M> {
    // `px-1 py-px` inside a 1 px border: CSS puts the border outside the
    // padding, iced draws it inside, so the padding carries it.
    container(mono_label(word, 11.0, ink))
        .padding([2.0, 5.0])
        .style(move |_| container::Style {
            background: Some(Background::Color(background)),
            border: Border { color: edge, width: 1.0, radius: 4.0.into() },
            ..container::Style::default()
        })
        .into()
}

/// Ticks what Prune would take: a button in the colours of the mark its rows
/// carry, so that it is found.
pub fn recommended_button<'a, M: Clone + 'a>(word: String, says: Option<M>, p: &'static Palette) -> Element<'a, M> {
    let ours = |fill: Color| Face { fill, border: p.accent_primary, ink: p.accent_primary };
    let strong = with_alpha(p.accent_primary, (p.accent_primary_soft.a * 1.8).min(1.0));
    let mut look = Look {
        rest: ours(p.accent_primary_soft),
        hover: ours(strong),
        press: ours(strong),
        selected: None,
        border_width: 1.0,
        radius: 8.0,
    };
    if says.is_none() {
        look.rest = Face {
            fill: Color::TRANSPARENT,
            border: p.accent_primary.scale_alpha(0.45),
            ink: p.accent_primary.scale_alpha(0.45),
        };
    }
    let word = container(plain(word, 12.5).font(geist(font::Weight::Medium))).center_y(28);
    SoftButton::new(word, look).padding([1.0, 13.0]).on_press_maybe(says).into()
}

/// The small mark on the choice Prune would take.
pub fn recommended_mark<'a, M: 'a>(word: String, p: &'static Palette) -> Element<'a, M> {
    chip_box(word, p.accent_primary_soft, p.accent_primary, p.accent_primary)
}

/// The row checkbox: a 24 px target around a 15 px box (the target gives
/// back 2 px above and below, so it lays out 20 px tall). A disabled box is
/// drawn dim; its reason lives in the row's data for screen readers (iced has
/// none yet), and is not shown, as in 3.x.
pub fn checkbox<'a, M: Clone + 'a>(checked: bool, enabled: bool, on_toggle: M, p: &'static Palette) -> Element<'a, M> {
    let tick: Element<'a, M> = if checked && enabled { icon(TICK, 9.0, p.accent_ink) } else { space().into() };
    // The box is the button, so its edge can answer the pointer
    // (`group-hover/box:border-[--control-border-hover]`).
    let boxed =
        button(container(tick).center_x(15).center_y(15)).padding(0).width(15).height(15).style(move |_, status| {
            let (fill, edge) = if !enabled {
                // `opacity-30` on a `--border-subtle` edge.
                (Color::TRANSPARENT, with_alpha(p.border_subtle, p.border_subtle.a * 0.3))
            } else if checked {
                (p.accent_primary, p.accent_primary)
            } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
                (p.surface_subtle, p.control_border_hover)
            } else {
                (p.surface_subtle, p.control_border)
            };
            button::Style {
                background: Some(Background::Color(fill)),
                border: Border { color: edge, width: 1.0, radius: 4.0.into() },
                ..button::Style::default()
            }
        });
    let boxed = if enabled { boxed.on_press(on_toggle.clone()) } else { boxed };
    // The rest of the 24 px target, around the box.
    let target = container(boxed).center_x(24).center_y(20);
    if enabled { iced::widget::mouse_area(target).on_press(on_toggle).into() } else { target.into() }
}

/// `.btn-ghost`: a quiet outlined button. Its own padding (8 px by 16) and
/// 12 px radius win over the size utilities 3.x puts beside it, which is
/// what the measured rows show, so every ghost button has them.
pub fn ghost<'a, M: Clone + 'a>(
    word: impl Into<String>,
    size: f32,
    medium: bool,
    on_press: Option<M>,
    p: &'static Palette,
) -> Element<'a, M> {
    let weight = if medium { font::Weight::Medium } else { font::Weight::Normal };
    ghost_box(plain(word.into(), size).font(geist(weight)), on_press, p)
}

/// [`ghost`] around anything whose colour is left to the button.
pub fn ghost_box<'a, M: Clone + 'a>(
    content: impl Into<Element<'a, M>>,
    on_press: Option<M>,
    p: &'static Palette,
) -> Element<'a, M> {
    // 8 px by 16 inside a 1 px border (CSS adds the border outside the
    // padding; iced draws it inside): 42 px tall at the page's 16 px.
    // 3.x's `:disabled { opacity: 0.45 }`.
    let seen = if on_press.is_some() { 1.0 } else { 0.45 };
    let face = |fill: Color, border: Color| Face {
        fill,
        border: border.scale_alpha(seen),
        ink: p.text_primary.scale_alpha(seen),
    };
    let look = Look {
        rest: face(Color::TRANSPARENT, p.border_subtle),
        hover: face(p.surface_hover, p.border_hover),
        press: face(p.surface_strong, p.border_hover),
        selected: None,
        border_width: 1.0,
        radius: 12.0,
    };
    SoftButton::new(content, look).padding([9.0, 17.0]).on_press_maybe(on_press).into()
}

/// `.btn-remove`: neutral and outlined, turning to the danger colours only
/// under the pointer. Inert in 2a.
pub fn remove<'a, M: Clone + 'a>(word: impl Into<String>, on_press: M, p: &'static Palette) -> Element<'a, M> {
    let word = word.into();
    // The bin follows the text colour (3.x: `stroke="currentColor"`). An
    // icon's tint is fixed when it is built, so the button is built twice and
    // the danger one is shown over the neutral one under the pointer.
    let build = |hot: bool| -> Element<'a, M> {
        let ink = if hot { p.danger_ink } else { p.text_secondary };
        let content = row![icon(BIN, 13.0, ink), plain(word.clone(), 11.5).font(geist(font::Weight::Medium))]
            .spacing(6)
            .align_y(Alignment::Center);
        button(container(content).height(Length::Shrink))
            // 4 px by 10 inside the 1 px border.
            .padding([5.0, 11.0])
            .on_press(on_press.clone())
            .style(move |_, status| {
                let pressed = matches!(status, button::Status::Pressed);
                button::Style {
                    background: Some(Background::Color(if pressed {
                        p.danger_soft_active
                    } else if hot {
                        p.danger_soft
                    } else {
                        Color::TRANSPARENT
                    })),
                    border: Border {
                        color: if hot { p.danger_edge } else { p.control_border },
                        width: 1.0,
                        radius: 8.0.into(),
                    },
                    text_color: ink,
                    ..button::Style::default()
                }
            })
            .into()
    };
    iced::widget::hover(build(false), build(true))
}

/// What a row draws as its icon.
#[derive(Debug, Clone)]
pub enum IconHandle {
    Raster(image::Handle),
    Svg(svg::Handle),
}

/// The 20 px icon, or the lettered tile a program with none falls back to.
pub fn tile<'a, M: 'a>(name: &str, publisher: &str, icon: Option<&IconHandle>) -> Element<'a, M> {
    match icon {
        Some(IconHandle::Raster(h)) => image(h.clone()).width(20).height(20).into(),
        Some(IconHandle::Svg(h)) => svg(h.clone()).width(20).height(20).into(),
        None => {
            let [r, g, b] = tile_color(name);
            let [ir, ig, ib] = TILE_INK;
            let letter = text(tile_letter(name, publisher).to_string())
                .size(11)
                .line_height(1.0)
                .color(Color::from_rgb8(ir, ig, ib))
                .font(geist(font::Weight::Bold));
            container(letter)
                .center_x(20)
                .center_y(20)
                .style(move |_| container::Style {
                    background: Some(Background::Color(Color::from_rgb8(r, g, b))),
                    border: Border { radius: 4.0.into(), ..Border::default() },
                    ..container::Style::default()
                })
                .into()
        }
    }
}

/// Fits `text` into `width` px at `size`, ending in an ellipsis where 3.x's
/// `truncate` cuts. iced clips but does not ellipsize; the cut is found by
/// measuring the shaped text ([`crate::measure`]), not by estimating a glyph's
/// width from the font size.
pub fn fit(text: &str, width: f32, size: f32, monospace: bool) -> String {
    crate::measure::fit(text, width, size, monospace)
}

/* ----------------------------------------------------------- flex wrap */

/// 3.x's control row: `flex flex-wrap items-center gap-3`, whose first item
/// is the search box (`flex-1 min-w-[240px] max-w-md`). Lines are broken with
/// the box at its 240 px minimum; on its line it then grows into whatever is
/// left, up to 448 px. iced's own wrapping row would give it its maximum
/// outright, so a filter group that fits beside a 240 px box would drop to a
/// second line in 4.0 and not in 3.x.
pub struct FlexWrap<'a, M, Theme = iced::Theme, Renderer = iced::Renderer> {
    children: Vec<Element<'a, M, Theme, Renderer>>,
    spacing: f32,
    min: f32,
    max: f32,
}

impl<'a, M, Theme, Renderer> FlexWrap<'a, M, Theme, Renderer> {
    /// `children[0]` is the flexible one, from `min` to `max` px wide.
    pub fn new(children: Vec<Element<'a, M, Theme, Renderer>>, spacing: f32, min: f32, max: f32) -> Self {
        FlexWrap { children, spacing, min, max }
    }
}

/// Where each item goes: `(x, line)` per item and the first item's width.
/// Pure, so the line breaking can be tested without a renderer.
pub fn flex_wrap_plan(widths: &[f32], available: f32, spacing: f32, min: f32, max: f32) -> (Vec<(f32, usize)>, f32) {
    let mut sizes: Vec<f32> = widths.to_vec();
    if let Some(first) = sizes.first_mut() {
        *first = min;
    }
    // Break lines with the flexible item at its minimum.
    let mut lines: Vec<Vec<usize>> = vec![Vec::new()];
    let mut x = 0.0;
    for (i, w) in sizes.iter().enumerate() {
        let line = lines.last_mut().expect("one line");
        if !line.is_empty() && x + w > available {
            lines.push(vec![i]);
            x = w + spacing;
        } else {
            line.push(i);
            x += w + spacing;
        }
    }
    // The flexible item grows into what its line leaves free.
    let mut flex = min;
    if let Some(first_line) = lines.first().filter(|l| l.first() == Some(&0)) {
        let used: f32 = first_line.iter().map(|&i| sizes[i]).sum::<f32>() + spacing * (first_line.len() as f32 - 1.0);
        flex = (min + (available - used).max(0.0)).min(max);
        sizes[0] = flex;
    }
    let mut placed = vec![(0.0, 0); sizes.len()];
    for (n, line) in lines.iter().enumerate() {
        let mut x = 0.0;
        for &i in line {
            placed[i] = (x, n);
            x += sizes[i] + spacing;
        }
    }
    (placed, flex)
}

impl<'a, M, Theme, Renderer> Widget<M, Theme, Renderer> for FlexWrap<'a, M, Theme, Renderer>
where
    Renderer: iced::advanced::Renderer,
{
    fn children(&self) -> Vec<Tree> {
        self.children.iter().map(Tree::new).collect()
    }

    fn diff(&self, tree: &mut Tree) {
        tree.diff_children(&self.children);
    }

    fn size(&self) -> Size<Length> {
        Size { width: Length::Fill, height: Length::Shrink }
    }

    fn layout(&mut self, tree: &mut Tree, renderer: &Renderer, limits: &layout::Limits) -> layout::Node {
        let available = limits.max().width;
        let loose = layout::Limits::new(Size::ZERO, Size::new(available, f32::INFINITY));
        let mut nodes: Vec<layout::Node> = self
            .children
            .iter_mut()
            .zip(&mut tree.children)
            .map(|(child, state)| child.as_widget_mut().layout(state, renderer, &loose))
            .collect();
        let widths: Vec<f32> = nodes.iter().map(|n| n.size().width).collect();
        let (placed, flex) = flex_wrap_plan(&widths, available, self.spacing, self.min, self.max);
        if let (Some(child), Some(state)) = (self.children.first_mut(), tree.children.first_mut()) {
            let fixed = layout::Limits::new(Size::new(flex, 0.0), Size::new(flex, f32::INFINITY));
            nodes[0] = child.as_widget_mut().layout(state, renderer, &fixed);
        }
        // Each line as tall as its tallest item; items centred on it.
        let lines = placed.iter().map(|p| p.1 + 1).max().unwrap_or(0);
        let mut heights = vec![0.0f32; lines];
        for (node, &(_, line)) in nodes.iter().zip(&placed) {
            heights[line] = heights[line].max(node.size().height);
        }
        let mut tops = Vec::with_capacity(lines);
        let mut y = 0.0;
        for h in &heights {
            tops.push(y);
            y += h + self.spacing;
        }
        let height = if lines == 0 { 0.0 } else { y - self.spacing };
        let nodes = nodes
            .into_iter()
            .zip(&placed)
            .map(|(node, &(x, line))| {
                let dy = (heights[line] - node.size().height) / 2.0;
                node.move_to((x, tops[line] + dy))
            })
            .collect();
        layout::Node::with_children(Size::new(available, height), nodes)
    }

    fn operate(&mut self, tree: &mut Tree, layout: Layout<'_>, renderer: &Renderer, operation: &mut dyn Operation) {
        operation.container(None, layout.bounds());
        operation.traverse(&mut |operation| {
            self.children.iter_mut().zip(&mut tree.children).zip(layout.children()).for_each(
                |((child, state), layout)| {
                    child.as_widget_mut().operate(state, layout, renderer, operation);
                },
            );
        });
    }

    fn update(
        &mut self,
        tree: &mut Tree,
        event: &Event,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        renderer: &Renderer,
        clipboard: &mut dyn Clipboard,
        shell: &mut Shell<'_, M>,
        viewport: &Rectangle,
    ) {
        for ((child, state), layout) in self.children.iter_mut().zip(&mut tree.children).zip(layout.children()) {
            child.as_widget_mut().update(state, event, layout, cursor, renderer, clipboard, shell, viewport);
        }
    }

    fn mouse_interaction(
        &self,
        tree: &Tree,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
        renderer: &Renderer,
    ) -> mouse::Interaction {
        self.children
            .iter()
            .zip(&tree.children)
            .zip(layout.children())
            .map(|((child, state), layout)| {
                child.as_widget().mouse_interaction(state, layout, cursor, viewport, renderer)
            })
            .max()
            .unwrap_or_default()
    }

    fn draw(
        &self,
        tree: &Tree,
        renderer: &mut Renderer,
        theme: &Theme,
        style: &renderer::Style,
        layout: Layout<'_>,
        cursor: mouse::Cursor,
        viewport: &Rectangle,
    ) {
        for ((child, state), layout) in self.children.iter().zip(&tree.children).zip(layout.children()) {
            child.as_widget().draw(state, renderer, theme, style, layout, cursor, viewport);
        }
    }

    fn overlay<'b>(
        &'b mut self,
        tree: &'b mut Tree,
        layout: Layout<'b>,
        renderer: &Renderer,
        viewport: &Rectangle,
        translation: Vector,
    ) -> Option<overlay::Element<'b, M, Theme, Renderer>> {
        overlay::from_children(&mut self.children, tree, layout, renderer, viewport, translation)
    }
}

impl<'a, M: 'a, Theme: 'a, Renderer: iced::advanced::Renderer + 'a> From<FlexWrap<'a, M, Theme, Renderer>>
    for Element<'a, M, Theme, Renderer>
{
    fn from(w: FlexWrap<'a, M, Theme, Renderer>) -> Self {
        Element::new(w)
    }
}

/// The size `element` lays out at with room to spare (for the box tests).
#[cfg(test)]
pub(crate) fn laid_out<M>(mut element: Element<'_, M>) -> Size {
    use iced::advanced::layout::Limits;
    let renderer = iced::Renderer::new(iced::Font::DEFAULT, iced::Pixels(16.0));
    let mut tree = Tree::new(element.as_widget());
    let limits = Limits::new(Size::ZERO, Size::new(2000.0, 1000.0));
    element.as_widget_mut().layout(&mut tree, &renderer, &limits).size()
}

#[cfg(test)]
mod tests {
    use super::{BadgeKind, badge, flex_wrap_plan, ghost, laid_out, remove};
    use crate::theme::palette;

    /// "Cancel" and the red button beside it in a dialog.
    #[test]
    fn a_dialogs_two_buttons_are_equally_tall() {
        let p = palette(true);
        let height = |e| laid_out::<()>(e).height;
        let red = crate::uninstall::view::danger("Remove app".into(), 13.0, [9.0, 17.0], Some(()), p);
        assert_eq!(height(red), height(ghost("Cancel", 13.0, true, Some(()), p)));
    }

    /// 3.x's outlined boxes are CSS border-box: the 1 px border sits outside
    /// the padding and adds 2 px each way. Measured on 3.x at 1264 x 800: the
    /// tool buttons 42 px tall, a row's Folder button 34.5, "Other accounts"
    /// 36.75, Uninstall 27.25, a badge 20.5.
    #[test]
    fn outlined_boxes_are_as_tall_as_3x_draws_them() {
        let p = palette(false);
        let h = |e: iced::Element<'_, ()>| laid_out(e).height;
        assert_eq!(h(ghost("Hunter", 16.0, false, Some(()), p)), 42.0);
        assert_eq!(h(ghost("Folder", 11.0, true, Some(()), p)), 34.5);
        assert_eq!(h(ghost("Other accounts", 12.5, true, Some(()), p)), 36.75);
        assert_eq!(h(remove("Uninstall", (), p)), 27.25);
        assert_eq!(h(badge("store", BadgeKind::Neutral, p)), 20.5);
    }

    #[test]
    fn the_search_box_breaks_lines_at_its_minimum_and_grows_into_the_rest() {
        // Fits beside a 240 px box with 100 px over: the box takes all of it.
        let (placed, flex) = flex_wrap_plan(&[448.0, 300.0, 200.0], 864.0, 12.0, 240.0, 448.0);
        assert_eq!(flex, 340.0);
        assert!(placed.iter().all(|p| p.1 == 0));
        assert_eq!(placed[1].0, 352.0);
        // Room to spare: capped at 448 px.
        let (_, flex) = flex_wrap_plan(&[448.0, 300.0], 1200.0, 12.0, 240.0, 448.0);
        assert_eq!(flex, 448.0);
        // The second group does not fit even beside 240 px: it wraps, and the
        // first line's box grows into what the first group leaves.
        let (placed, flex) = flex_wrap_plan(&[448.0, 300.0, 400.0], 700.0, 12.0, 240.0, 448.0);
        assert_eq!(placed[2], (0.0, 1));
        assert_eq!(flex, 388.0);
    }
}
