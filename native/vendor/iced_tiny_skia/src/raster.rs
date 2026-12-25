use crate::core::image as raster;
use crate::core::{Point, Rectangle, Size};
use crate::graphics;

use rustc_hash::{FxHashMap, FxHashSet};
use std::cell::RefCell;
use std::collections::hash_map;

#[derive(Debug)]
pub struct Pipeline {
    cache: RefCell<Cache>,
}

impl Pipeline {
    pub fn new() -> Self {
        Self {
            cache: RefCell::new(Cache::default()),
        }
    }

    pub fn load(
        &self,
        handle: &raster::Handle,
    ) -> Result<raster::Allocation, raster::Error> {
        let mut cache = self.cache.borrow_mut();
        let (image, _) = cache.allocate(handle)?;

        #[allow(unsafe_code)]
        Ok(unsafe {
            raster::allocate(handle, Size::new(image.width(), image.height()))
        })
    }

    pub fn dimensions(&self, handle: &raster::Handle) -> Option<Size<u32>> {
        let mut cache = self.cache.borrow_mut();
        let (image, _) = cache.allocate(handle).ok()?;

        Some(Size::new(image.width(), image.height()))
    }

    pub fn draw(
        &mut self,
        image: &raster::Image,
        bounds: Rectangle,
        scale_factor: f32,
        origin: Point<u32>,
        pixels: &mut tiny_skia::PixmapMut<'_>,
        clip_mask: Option<&tiny_skia::Mask>,
        clip_bounds: Rectangle,
    ) {
        let raster::Image {
            handle,
            filter_method,
            rotation,
            opacity,
            ..
        } = image;
        let mut cache = self.cache.borrow_mut();

        let Ok((image, opaque)) = cache.allocate(handle) else {
            return;
        };

        let width_scale = bounds.width / image.width() as f32;
        let height_scale = bounds.height / image.height() as f32;
        let left = (bounds.x / width_scale) as i32;
        let top = (bounds.y / height_scale) as i32;
        let radians = f32::from(*rotation);

        if opaque
            && radians == 0.0
            && *opacity == 1.0
            && *filter_method == raster::FilterMethod::Nearest
        {
            copy(
                image,
                Point::new(left, top),
                (width_scale * scale_factor, height_scale * scale_factor),
                origin,
                pixels,
                clip_bounds,
            );
            return;
        }

        let center = (bounds * scale_factor).center();
        let transform = tiny_skia::Transform::from_scale(
            width_scale * scale_factor,
            height_scale * scale_factor,
        )
        .post_rotate_at(radians.to_degrees(), center.x, center.y)
        .post_translate(-(origin.x as f32), -(origin.y as f32));

        let quality = match filter_method {
            raster::FilterMethod::Linear => tiny_skia::FilterQuality::Bilinear,
            raster::FilterMethod::Nearest => tiny_skia::FilterQuality::Nearest,
        };

        pixels.draw_pixmap(
            left,
            top,
            image,
            &tiny_skia::PixmapPaint {
                quality,
                opacity: *opacity,
                ..Default::default()
            },
            transform,
            clip_mask,
        );
    }

    pub fn trim_cache(&mut self) {
        self.cache.borrow_mut().trim();
    }
}

/// An image with nothing to blend, each pixel the nearest one of it: only
/// copying, which is most of what a window's background costs.
fn copy(
    image: tiny_skia::PixmapRef<'_>,
    at: Point<i32>,
    (sx, sy): (f32, f32),
    origin: Point<u32>,
    pixels: &mut tiny_skia::PixmapMut<'_>,
    clip_bounds: Rectangle,
) {
    // For every pixel of the region along one side: which one of the image.
    let along =
        |at: i32, scale: f32, origin: u32, len: u32, from: f32, to: f32| {
            let last = to.round().max(0.0) as u32;
            (from.round().max(0.0) as u32..last)
                .filter_map(|p| {
                    let on = ((origin + p) as f32 + 0.5) / scale - at as f32;
                    (on >= 0.0 && on < len as f32)
                        .then_some((p as usize, on as usize))
                })
                .collect::<Vec<_>>()
        };
    let right = (clip_bounds.x + clip_bounds.width).min(pixels.width() as f32);
    let bottom =
        (clip_bounds.y + clip_bounds.height).min(pixels.height() as f32);
    let columns =
        along(at.x, sx, origin.x, image.width(), clip_bounds.x, right);
    let rows = along(at.y, sy, origin.y, image.height(), clip_bounds.y, bottom);
    let (from_width, to_width) =
        (image.width() as usize, pixels.width() as usize);
    let from: &[u32] = bytemuck::cast_slice(image.data());
    let to: &mut [u32] = bytemuck::cast_slice_mut(pixels.data_mut());

    for (y, on) in rows {
        let from = &from[on * from_width..][..from_width];
        let to = &mut to[y * to_width..][..to_width];

        for &(x, on) in &columns {
            to[x] = from[on];
        }
    }
}

#[derive(Debug, Default)]
struct Cache {
    entries: FxHashMap<raster::Id, Option<Entry>>,
    hits: FxHashSet<raster::Id>,
}

impl Cache {
    pub fn allocate(
        &mut self,
        handle: &raster::Handle,
    ) -> Result<(tiny_skia::PixmapRef<'_>, bool), raster::Error> {
        let id = handle.id();

        if let hash_map::Entry::Vacant(entry) = self.entries.entry(id) {
            let image = match graphics::image::load(handle) {
                Ok(image) => image,
                Err(error) => {
                    let _ = entry.insert(None);

                    return Err(error);
                }
            };

            if image.width() == 0 || image.height() == 0 {
                return Err(raster::Error::Empty);
            }

            let mut buffer =
                vec![0u32; image.width() as usize * image.height() as usize];

            for (i, pixel) in image.pixels().enumerate() {
                let [r, g, b, a] = pixel.0;

                buffer[i] = bytemuck::cast(
                    tiny_skia::ColorU8::from_rgba(b, g, r, a).premultiply(),
                );
            }

            let _ = entry.insert(Some(Entry {
                width: image.width(),
                height: image.height(),
                opaque: image.pixels().all(|pixel| pixel.0[3] == 255),
                pixels: buffer,
            }));
        }

        let _ = self.hits.insert(id);

        Ok(self
            .entries
            .get(&id)
            .unwrap()
            .as_ref()
            .map(|entry| {
                let image = tiny_skia::PixmapRef::from_bytes(
                    bytemuck::cast_slice(&entry.pixels),
                    entry.width,
                    entry.height,
                )
                .expect("Build pixmap from image bytes");

                (image, entry.opaque)
            })
            .expect("Image should be allocated"))
    }

    fn trim(&mut self) {
        self.entries.retain(|key, _| self.hits.contains(key));
        self.hits.clear();
    }
}

#[derive(Debug)]
struct Entry {
    width: u32,
    height: u32,
    opaque: bool,
    pixels: Vec<u32>,
}
