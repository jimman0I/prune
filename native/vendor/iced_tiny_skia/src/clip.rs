//! What is painted, and what cuts it.
use crate::core::{Rectangle, Size};

/// How many pixels painted for nothing one region fewer is worth.
const SLACK: u64 = 20_000;

/// The whole pixels that `damage` (logical rectangles) touches on a surface of
/// `size`, as few rectangles as is worth it: two become one when that paints
/// hardly more than both would.
pub fn regions(
    damage: &[Rectangle],
    scale_factor: f32,
    size: Size<u32>,
) -> Vec<Rectangle<u32>> {
    let area = |r: &Rectangle<u32>| u64::from(r.width) * u64::from(r.height);
    let mut regions: Vec<Rectangle<u32>> = Vec::new();

    for &bounds in damage {
        let bounds = bounds * scale_factor;
        let edge = |at: f32, limit: u32| (at.max(0.0) as u32).min(limit);
        let (x, y) = (edge(bounds.x, size.width), edge(bounds.y, size.height));
        let right = edge((bounds.x + bounds.width).ceil(), size.width);
        let bottom = edge((bounds.y + bounds.height).ceil(), size.height);

        if right <= x || bottom <= y {
            continue;
        }

        let mut region = Rectangle {
            x,
            y,
            width: right - x,
            height: bottom - y,
        };

        while let Some(i) = regions.iter().position(|other| {
            area(&union(other, &region)) <= area(other) + area(&region) + SLACK
        }) {
            region = union(&regions.swap_remove(i), &region);
        }

        regions.push(region);
    }

    regions
}

fn union(a: &Rectangle<u32>, b: &Rectangle<u32>) -> Rectangle<u32> {
    let (x, y) = (a.x.min(b.x), a.y.min(b.y));

    Rectangle {
        x,
        y,
        width: (a.x + a.width).max(b.x + b.width) - x,
        height: (a.y + a.height).max(b.y + b.height) - y,
    }
}

/// The mask of one region, filled only when something reaches past what cuts
/// it, and only when that is not what it was filled for last.
pub struct Clip {
    size: Size<u32>,
    mask: Option<(tiny_skia::Mask, Rectangle)>,
}

impl Clip {
    pub fn new(size: Size<u32>) -> Self {
        Self { size, mask: None }
    }

    pub fn region(&self) -> Rectangle {
        Rectangle::with_size(Size::new(
            self.size.width as f32,
            self.size.height as f32,
        ))
    }

    /// What cuts something at `bounds`: what reaches over its own bounds, as a
    /// letter may, is not cut for it while they are inside.
    pub fn cut(&self, bounds: Rectangle, clip_bounds: Rectangle) -> Rectangle {
        let region = self.region();

        match bounds.intersection(&region) {
            Some(visible) if visible.is_within(&clip_bounds) => region,
            _ => clip_bounds,
        }
    }

    /// The mask that keeps `bounds` inside `clip_bounds`, if it needs one.
    pub fn mask(
        &mut self,
        bounds: Rectangle,
        clip_bounds: Rectangle,
    ) -> Option<&tiny_skia::Mask> {
        // What is outside of the region is cut already.
        let visible = bounds.intersection(&self.region())?;

        if visible.is_within(&clip_bounds) {
            return None;
        }

        let filled = self.mask.as_ref().is_some_and(|(_, b)| *b == clip_bounds);

        if !filled {
            let mut mask = match self.mask.take() {
                Some((mut mask, _)) => {
                    mask.clear();
                    mask
                }
                None => {
                    tiny_skia::Mask::new(self.size.width, self.size.height)?
                }
            };

            let path =
                tiny_skia::PathBuilder::from_rect(tiny_skia::Rect::from_xywh(
                    clip_bounds.x,
                    clip_bounds.y,
                    clip_bounds.width,
                    clip_bounds.height,
                )?);

            mask.fill_path(
                &path,
                tiny_skia::FillRule::EvenOdd,
                false,
                tiny_skia::Transform::default(),
            );

            self.mask = Some((mask, clip_bounds));
        }

        self.mask.as_ref().map(|(mask, _)| mask)
    }
}

/// The pixels whose middle is inside `clip_bounds`, from and to, along one side
/// of `len`: the ones a mask of it lets through.
pub fn along(from: f32, length: f32, len: u32) -> (u32, u32) {
    let edge = |at: f32| (at.round().max(0.0) as u32).min(len);

    (edge(from), edge(from + length))
}

/// Lays `image` over `pixels` with its corner at (`x`, `y`), which may be
/// outside. tiny-skia's own way repeats the last row of what starts above.
pub fn lay_over(
    pixels: &mut tiny_skia::PixmapMut<'_>,
    (x, y): (i32, i32),
    image: tiny_skia::PixmapRef<'_>,
    opacity: f32,
    clip_bounds: Rectangle,
) {
    let (left, right) = along(clip_bounds.x, clip_bounds.width, pixels.width());
    let (top, bottom) =
        along(clip_bounds.y, clip_bounds.height, pixels.height());
    let left = x.max(left as i32);
    let top = y.max(top as i32);
    let right = (x + image.width() as i32).min(right as i32);
    let bottom = (y + image.height() as i32).min(bottom as i32);

    if right <= left || bottom <= top {
        return;
    }

    let opacity = (opacity.clamp(0.0, 1.0) * 255.0 + 0.5) as u16;
    let (from_width, to_width) =
        (image.width() as usize * 4, pixels.width() as usize * 4);
    let length = (right - left) as usize * 4;
    let from = image.data();
    let to = pixels.data_mut();
    // As tiny-skia divides.
    let scale = |v: u8, by: u16| ((u16::from(v) * by + 255) >> 8) as u8;

    for row in top..bottom {
        let from = &from
            [(row - y) as usize * from_width + (left - x) as usize * 4..]
            [..length];
        let to =
            &mut to[row as usize * to_width + left as usize * 4..][..length];

        for (from, to) in from.chunks_exact(4).zip(to.chunks_exact_mut(4)) {
            let mut color = [from[0], from[1], from[2], from[3]];

            if color[3] == 0 {
                continue;
            }

            if opacity < 255 {
                color = color.map(|v| scale(v, opacity));
            }

            let under = 255 - u16::from(color[3]);

            for (to, color) in to.iter_mut().zip(color) {
                *to = color.saturating_add(scale(*to, under));
            }
        }
    }
}
