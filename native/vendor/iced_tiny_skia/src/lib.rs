#![allow(missing_docs)]
#![cfg_attr(docsrs, feature(doc_cfg))]
pub mod window;

mod clip;
mod engine;
mod layer;
mod primitive;
mod settings;
mod text;

#[cfg(feature = "image")]
mod raster;

#[cfg(feature = "svg")]
mod vector;

#[cfg(feature = "geometry")]
pub mod geometry;

pub use iced_graphics as graphics;
pub use iced_graphics::core;

pub use clip::regions;
pub use layer::Layer;
pub use primitive::Primitive;
pub use settings::Settings;

#[cfg(feature = "geometry")]
pub use geometry::Geometry;

use crate::clip::Clip;
use crate::core::renderer;
use crate::core::{
    Background, Color, Font, Pixels, Point, Rectangle, Size, Transformation,
};
use crate::engine::Engine;
use crate::graphics::Viewport;
use crate::graphics::compositor;
use crate::graphics::text::{Editor, Paragraph};

/// A [`tiny-skia`] graphics renderer for [`iced`].
///
/// [`tiny-skia`]: https://github.com/RazrFalcon/tiny-skia
/// [`iced`]: https://github.com/iced-rs/iced
#[derive(Debug)]
pub struct Renderer {
    default_font: Font,
    default_text_size: Pixels,
    layers: layer::Stack,
    engine: Engine, // TODO: Shared engine
    scratch: Vec<u8>,
}

/// How far around a region is painted along with it.
const MARGIN: u32 = 2;

impl Renderer {
    pub fn new(default_font: Font, default_text_size: Pixels) -> Self {
        Self {
            default_font,
            default_text_size,
            layers: layer::Stack::new(),
            engine: Engine::new(),
            scratch: Vec::new(),
        }
    }

    pub fn layers(&mut self) -> &[Layer] {
        self.layers.flush();
        self.layers.as_slice()
    }

    /// Paints what is in `damage` (logical rectangles) onto `pixels`.
    ///
    /// Each region is painted in a buffer of its own size, so everything is cut
    /// to it by the buffer's edges and nothing outside it costs anything.
    pub fn draw(
        &mut self,
        pixels: &mut tiny_skia::PixmapMut<'_>,
        viewport: &Viewport,
        damage: &[Rectangle],
        background_color: Color,
    ) {
        let scale_factor = viewport.scale_factor();
        let (width, height) = (pixels.width(), pixels.height());

        self.layers.flush();

        let mut scratch = std::mem::take(&mut self.scratch);

        for region in
            clip::regions(damage, scale_factor, Size::new(width, height))
        {
            if region.width == width && region.height == height {
                self.draw_region(
                    pixels.data_mut(),
                    region,
                    scale_factor,
                    background_color,
                );
                continue;
            }

            // tiny-skia smears what starts left of a buffer or above it into
            // the first pixels, so those are ones nobody sees.
            let (x, y) = (
                region.x.saturating_sub(MARGIN),
                region.y.saturating_sub(MARGIN),
            );
            let around = Rectangle {
                x,
                y,
                width: (region.x + region.width + MARGIN).min(width) - x,
                height: (region.y + region.height + MARGIN).min(height) - y,
            };
            let line = around.width as usize * 4;
            scratch.resize(line * around.height as usize, 0);
            self.draw_region(
                &mut scratch,
                around,
                scale_factor,
                background_color,
            );

            let row = width as usize * 4;
            let length = region.width as usize * 4;
            let (left, inner) =
                (region.x as usize * 4, (region.x - x) as usize * 4);
            let target = pixels
                .data_mut()
                .chunks_exact_mut(row)
                .skip(region.y as usize);
            let source =
                scratch.chunks_exact(line).skip((region.y - y) as usize);

            for (to, from) in target.zip(source).take(region.height as usize) {
                to[left..left + length]
                    .copy_from_slice(&from[inner..inner + length]);
            }
        }

        self.scratch = scratch;
        self.engine.trim();
    }

    fn draw_region(
        &mut self,
        buffer: &mut [u8],
        region: Rectangle<u32>,
        scale_factor: f32,
        background_color: Color,
    ) {
        let mut pixels = tiny_skia::PixmapMut::from_bytes(
            buffer,
            region.width,
            region.height,
        )
        .expect("Create region pixel map");
        let pixels = &mut pixels;
        let clip = &mut Clip::new(Size::new(region.width, region.height));

        pixels.fill(engine::into_color(background_color));

        let to_region =
            Transformation::translate(-(region.x as f32), -(region.y as f32));
        let transformation = to_region * Transformation::scale(scale_factor);

        for layer in self.layers.iter() {
            let Some(layer_bounds) =
                clip.region().intersection(&(layer.bounds * transformation))
            else {
                continue;
            };

            for (quad, background) in &layer.quads {
                self.engine.draw_quad(
                    quad,
                    background,
                    transformation,
                    pixels,
                    clip,
                    layer_bounds,
                );
            }

            for group in &layer.primitives {
                let Some(group_bounds) = (group.clip_bounds() * transformation)
                    .intersection(&layer_bounds)
                else {
                    continue;
                };

                for primitive in group.as_slice() {
                    self.engine.draw_primitive(
                        primitive,
                        transformation * group.transformation(),
                        pixels,
                        clip,
                        group_bounds,
                    );
                }
            }

            for image in &layer.images {
                self.engine.draw_image(
                    image,
                    scale_factor,
                    Point::new(region.x, region.y),
                    pixels,
                    clip,
                    layer_bounds,
                );
            }

            for group in &layer.text {
                for text in group.as_slice() {
                    self.engine.draw_text(
                        text,
                        Transformation::scale(scale_factor)
                            * group.transformation(),
                        Point::new(region.x, region.y),
                        pixels,
                        clip,
                        layer_bounds,
                    );
                }
            }
        }
    }
}

impl core::Renderer for Renderer {
    fn start_layer(&mut self, bounds: Rectangle) {
        self.layers.push_clip(bounds);
    }

    fn end_layer(&mut self) {
        self.layers.pop_clip();
    }

    fn start_transformation(&mut self, transformation: Transformation) {
        self.layers.push_transformation(transformation);
    }

    fn end_transformation(&mut self) {
        self.layers.pop_transformation();
    }

    fn fill_quad(
        &mut self,
        quad: renderer::Quad,
        background: impl Into<Background>,
    ) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_quad(quad, background.into(), transformation);
    }

    fn reset(&mut self, new_bounds: Rectangle) {
        self.layers.reset(new_bounds);
    }

    fn allocate_image(
        &mut self,
        _handle: &core::image::Handle,
        callback: impl FnOnce(Result<core::image::Allocation, core::image::Error>)
        + Send
        + 'static,
    ) {
        #[cfg(feature = "image")]
        #[allow(unsafe_code)]
        // TODO: Concurrency
        callback(self.engine.raster_pipeline.load(_handle));

        #[cfg(not(feature = "image"))]
        callback(Err(core::image::Error::Unsupported));
    }
}

impl core::text::Renderer for Renderer {
    type Font = Font;
    type Paragraph = Paragraph;
    type Editor = Editor;

    const ICON_FONT: Font = Font::with_name("Iced-Icons");
    const CHECKMARK_ICON: char = '\u{f00c}';
    const ARROW_DOWN_ICON: char = '\u{e800}';
    const ICED_LOGO: char = '\u{e801}';
    const SCROLL_UP_ICON: char = '\u{e802}';
    const SCROLL_DOWN_ICON: char = '\u{e803}';
    const SCROLL_LEFT_ICON: char = '\u{e804}';
    const SCROLL_RIGHT_ICON: char = '\u{e805}';

    fn default_font(&self) -> Self::Font {
        self.default_font
    }

    fn default_size(&self) -> Pixels {
        self.default_text_size
    }

    fn fill_paragraph(
        &mut self,
        text: &Self::Paragraph,
        position: Point,
        color: Color,
        clip_bounds: Rectangle,
    ) {
        let (layer, transformation) = self.layers.current_mut();

        layer.draw_paragraph(
            text,
            position,
            color,
            clip_bounds,
            transformation,
        );
    }

    fn fill_editor(
        &mut self,
        editor: &Self::Editor,
        position: Point,
        color: Color,
        clip_bounds: Rectangle,
    ) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_editor(editor, position, color, clip_bounds, transformation);
    }

    fn fill_text(
        &mut self,
        text: core::Text,
        position: Point,
        color: Color,
        clip_bounds: Rectangle,
    ) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_text(text, position, color, clip_bounds, transformation);
    }
}

impl graphics::text::Renderer for Renderer {
    fn fill_raw(&mut self, raw: graphics::text::Raw) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_text_raw(raw, transformation);
    }
}

#[cfg(feature = "geometry")]
impl graphics::geometry::Renderer for Renderer {
    type Geometry = Geometry;
    type Frame = geometry::Frame;

    fn new_frame(&self, bounds: Rectangle) -> Self::Frame {
        geometry::Frame::new(bounds)
    }

    fn draw_geometry(&mut self, geometry: Self::Geometry) {
        let (layer, transformation) = self.layers.current_mut();

        match geometry {
            Geometry::Live {
                primitives,
                images,
                text,
                clip_bounds,
            } => {
                layer.draw_primitive_group(
                    primitives,
                    clip_bounds,
                    transformation,
                );

                for image in images {
                    layer.draw_image(image, transformation);
                }

                layer.draw_text_group(text, clip_bounds, transformation);
            }
            Geometry::Cache(cache) => {
                layer.draw_primitive_cache(
                    cache.primitives,
                    cache.clip_bounds,
                    transformation,
                );

                for image in cache.images.iter() {
                    layer.draw_image(image.clone(), transformation);
                }

                layer.draw_text_cache(
                    cache.text,
                    cache.clip_bounds,
                    transformation,
                );
            }
        }
    }
}

impl graphics::mesh::Renderer for Renderer {
    fn draw_mesh(&mut self, _mesh: graphics::Mesh) {
        log::warn!("iced_tiny_skia does not support drawing meshes");
    }

    fn draw_mesh_cache(&mut self, _cache: iced_graphics::mesh::Cache) {
        log::warn!("iced_tiny_skia does not support drawing meshes");
    }
}

#[cfg(feature = "image")]
impl core::image::Renderer for Renderer {
    type Handle = core::image::Handle;

    fn load_image(
        &self,
        handle: &Self::Handle,
    ) -> Result<core::image::Allocation, core::image::Error> {
        self.engine.raster_pipeline.load(handle)
    }

    fn measure_image(
        &self,
        handle: &Self::Handle,
    ) -> Option<crate::core::Size<u32>> {
        self.engine.raster_pipeline.dimensions(handle)
    }

    fn draw_image(
        &mut self,
        image: core::Image,
        bounds: Rectangle,
        clip_bounds: Rectangle,
    ) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_raster(image, bounds, clip_bounds, transformation);
    }
}

#[cfg(feature = "svg")]
impl core::svg::Renderer for Renderer {
    fn measure_svg(
        &self,
        handle: &core::svg::Handle,
    ) -> crate::core::Size<u32> {
        self.engine.vector_pipeline.viewport_dimensions(handle)
    }

    fn draw_svg(
        &mut self,
        svg: core::Svg,
        bounds: Rectangle,
        clip_bounds: Rectangle,
    ) {
        let (layer, transformation) = self.layers.current_mut();
        layer.draw_svg(svg, bounds, clip_bounds, transformation);
    }
}

impl compositor::Default for Renderer {
    type Compositor = window::Compositor;
}

impl renderer::Headless for Renderer {
    async fn new(
        default_font: Font,
        default_text_size: Pixels,
        backend: Option<&str>,
    ) -> Option<Self> {
        if backend.is_some_and(|backend| {
            !["tiny-skia", "tiny_skia"].contains(&backend)
        }) {
            return None;
        }

        Some(Self::new(default_font, default_text_size))
    }

    fn name(&self) -> String {
        "tiny-skia".to_owned()
    }

    fn screenshot(
        &mut self,
        size: Size<u32>,
        scale_factor: f32,
        background_color: Color,
    ) -> Vec<u8> {
        let viewport = Viewport::with_physical_size(size, scale_factor);

        window::compositor::screenshot(self, &viewport, background_color)
    }
}
