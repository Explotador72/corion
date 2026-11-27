//! Text: shaping, measurement and rasterization through cosmic-text.
//!
//! One engine per frame owns the font database. Fonts come from the system, which
//! is what a browser does too: the dashboard's CSS asks for the same families a
//! page would, so Corion resolves them the same way instead of shipping its own.

use cosmic_text::{Attrs, Buffer, FontSystem, Metrics, Shaping, SwashCache};
use tiny_skia::{Color, Pixmap, PremultipliedColorU8};

pub struct TextEngine {
    font_system: FontSystem,
    swash_cache: SwashCache,
}

#[derive(Debug, Clone)]
pub struct TextStyle {
    pub font_size: f32,
    pub line_height: f32,
    pub color: Color,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            font_size: 13.0,
            line_height: 16.0,
            color: Color::from_rgba8(232, 232, 244, 255),
        }
    }
}

impl TextEngine {
    pub fn new() -> Self {
        Self {
            font_system: FontSystem::new(),
            swash_cache: SwashCache::new(),
        }
    }

    /// Lay a run out inside `max_width` and return the size it needs.
    pub fn measure(&mut self, text: &str, style: &TextStyle, max_width: f32) -> (f32, f32) {
        if text.is_empty() {
            return (0.0, style.line_height);
        }
        let mut buffer = self.buffer(text, style, max_width);
        buffer.shape_until_scroll(&mut self.font_system, false);

        let mut width = 0.0f32;
        let mut lines = 0.0f32;
        for run in buffer.layout_runs() {
            width = width.max(run.line_w);
            lines += 1.0;
        }
        (width.ceil(), (lines.max(1.0) * style.line_height).ceil())
    }

    /// Paint a run whose top-left corner is `(x, y)`.
    pub fn draw(
        &mut self,
        pixmap: &mut Pixmap,
        text: &str,
        style: &TextStyle,
        x: f32,
        y: f32,
        max_width: f32,
    ) {
        if text.is_empty() {
            return;
        }
        let mut buffer = self.buffer(text, style, max_width);
        buffer.shape_until_scroll(&mut self.font_system, false);
        let color = style.color.to_color_u8();
        let source = (
            color.red() as f32 / 255.0,
            color.green() as f32 / 255.0,
            color.blue() as f32 / 255.0,
        );

        for run in buffer.layout_runs() {
            for glyph in run.glyphs {
                // line_top is the line box's y inside the buffer; line_y is the
                // baseline inside that box. Using line_y here stacked every line of
                // a paragraph on top of the first one.
                let physical = glyph.physical((x, y + run.line_top), 1.0);
                let Some(image) = self
                    .swash_cache
                    .get_image_uncached(&mut self.font_system, physical.cache_key)
                else {
                    continue;
                };
                blit(
                    pixmap,
                    &image.data,
                    image.placement.left,
                    image.placement.top,
                    image.placement.width,
                    image.placement.height,
                    physical.x,
                    physical.y,
                    source,
                );
            }
        }
    }

    fn buffer(&mut self, text: &str, style: &TextStyle, max_width: f32) -> Buffer {
        let metrics = Metrics::new(style.font_size, style.line_height);
        let mut buffer = Buffer::new(&mut self.font_system, metrics);
        buffer.set_size(Some(max_width.max(1.0)), None);
        buffer.set_text(text, &Attrs::new(), Shaping::Advanced, None);
        buffer
    }
}

impl Default for TextEngine {
    fn default() -> Self {
        Self::new()
    }
}

/// Alpha-blend a glyph mask into the frame buffer.
#[allow(clippy::too_many_arguments)]
fn blit(
    pixmap: &mut Pixmap,
    mask: &[u8],
    left: i32,
    top: i32,
    width: u32,
    height: u32,
    base_x: i32,
    base_y: i32,
    source: (f32, f32, f32),
) {
    let frame_width = pixmap.width() as i32;
    let frame_height = pixmap.height() as i32;
    let pixels = pixmap.pixels_mut();

    for row in 0..height as i32 {
        let y = base_y + top + row;
        if y < 0 || y >= frame_height {
            continue;
        }
        for column in 0..width as i32 {
            let x = base_x + left + column;
            if x < 0 || x >= frame_width {
                continue;
            }
            let index = (row as u32 * width + column as u32) as usize;
            let Some(alpha) = mask.get(index) else {
                continue;
            };
            let coverage = *alpha as f32 / 255.0;
            if coverage <= 0.0 {
                continue;
            }
            let pixel = &mut pixels[(y * frame_width + x) as usize];
            let destination = pixel.demultiply();
            let blend = |src: f32, dst: u8| {
                ((src * coverage + (dst as f32 / 255.0) * (1.0 - coverage)).clamp(0.0, 1.0) * 255.0)
                    as u8
            };
            let r = blend(source.0, destination.red());
            let g = blend(source.1, destination.green());
            let b = blend(source.2, destination.blue());
            *pixel = PremultipliedColorU8::from_rgba(r, g, b, 255)
                .unwrap_or(PremultipliedColorU8::TRANSPARENT);
        }
    }
}
