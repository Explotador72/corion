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
    pub weight: u16,
    pub italic: bool,
    /// Extra space after every glyph, as the browser applies it.
    pub letter_spacing: f32,
    /// Shadows drawn under the glyphs, one per layer.
    pub shadows: Vec<(f32, f32, f32, tiny_skia::Color)>,
    pub align: crate::style::TextAlign,
    pub opacity: f32,
    pub family: Option<String>,
    /// Painted behind the run, as an inline <code> does.
    pub background: Option<tiny_skia::Color>,
    pub uppercase: bool,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            font_size: 13.0,
            line_height: 16.0,
            color: Color::from_rgba8(232, 232, 244, 255),
            weight: 400,
            italic: false,
            letter_spacing: 0.0,
            shadows: Vec::new(),
            align: crate::style::TextAlign::Left,
            opacity: 1.0,
            family: None,
            background: None,
            uppercase: false,
        }
    }
}


/// Three box passes approximate a gaussian: what a text shadow needs to look soft.
fn blur_alpha(data: &mut [u8], width: u32, height: u32, radius: u32) {
    if radius == 0 || width == 0 || height == 0 {
        return;
    }
    let mut mask: Vec<f32> = data.chunks_exact(4).map(|pixel| pixel[3] as f32).collect();
    let mut scratch = vec![0.0_f32; mask.len()];
    let window = (radius * 2 + 1) as f32;
    for _ in 0..3 {
        // horizontal
        for row in 0..height as usize {
            let base = row * width as usize;
            for column in 0..width as usize {
                let mut total = 0.0;
                for offset in 0..window as usize {
                    let sample = column + offset;
                    let sample = sample.saturating_sub(radius as usize).min(width as usize - 1);
                    let _ = sample;
                    let index = (column + offset).saturating_sub(radius as usize).min(width as usize - 1);
                    total += mask[base + index];
                }
                scratch[base + column] = total / window;
            }
        }
        mask.copy_from_slice(&scratch);
        // vertical
        for column in 0..width as usize {
            for row in 0..height as usize {
                let mut total = 0.0;
                for offset in 0..window as usize {
                    let index = (row + offset).saturating_sub(radius as usize).min(height as usize - 1);
                    total += mask[index * width as usize + column];
                }
                scratch[row * width as usize + column] = total / window;
            }
        }
        mask.copy_from_slice(&scratch);
    }
    for (pixel, alpha) in data.chunks_exact_mut(4).zip(mask.iter()) {
        pixel[3] = alpha.clamp(0.0, 255.0) as u8;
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
    /// The width a run actually advances, without rounding.
    pub fn advance(&mut self, text: &str, style: &TextStyle) -> f32 {
        let mut buffer = self.buffer(text, style, 10_000.0);
        buffer.shape_until_scroll(&mut self.font_system, false);
        buffer
            .layout_runs()
            .map(|run| run.line_w)
            .fold(0.0_f32, f32::max)
    }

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

    /// Break a paragraph into lines, honouring a left float for the lines that sit
    /// beside it. Measuring and painting share this, so the box is the run's real height.
    pub fn layout_paragraph(
        &mut self,
        runs: &[(String, TextStyle)],
        max_width: f32,
        float: Option<(f32, f32)>,
    ) -> Vec<(Vec<(String, TextStyle, f32)>, f32)> {
        let mut lines: Vec<(Vec<(String, TextStyle, f32)>, f32)> = Vec::new();
        let mut current: Vec<(String, TextStyle, f32)> = Vec::new();
        let mut cursor_x = 0.0f32;
        let mut line_top = 0.0f32;
        let mut line_height = 0.0f32;

        for (run_text, style) in runs {
            line_height = line_height.max(style.line_height.max(1.0));
            for word in run_text.split_whitespace() {
                let width = self.advance(word, style);
                let space = self.advance(" ", style);
                let (indent, available) = match float {
                    Some((float_width, float_height)) if line_top < float_height => {
                        (float_width, max_width - float_width)
                    }
                    _ => (0.0, max_width),
                };
                let used = cursor_x - indent;
                let needed = if used > 0.0 { space + width } else { width };
                if used > 0.0 && used + needed > available {
                    lines.push((std::mem::take(&mut current), line_top));
                    line_top += line_height;
                    cursor_x = 0.0;
                    let (next_indent, next_available) = match float {
                        Some((float_width, float_height)) if line_top < float_height => {
                            (float_width, max_width - float_width)
                        }
                        _ => (0.0, max_width),
                    };
                    let _ = next_available;
                    cursor_x = next_indent;
                    current.push((word.to_string(), style.clone(), cursor_x));
                    cursor_x += width;
                    continue;
                }
                if used > 0.0 {
                    cursor_x += space;
                } else if current.is_empty() {
                    cursor_x = indent;
                }
                current.push((word.to_string(), style.clone(), cursor_x));
                cursor_x += width;
            }
        }
        if !current.is_empty() {
            lines.push((current, line_top));
        }
        if lines.is_empty() {
            lines.push((Vec::new(), 0.0));
        }
        lines
    }

    /// Draw several styled runs as one paragraph: the words are placed in order, the
    /// line breaks when the next one does not fit, and a run that carries a background
    /// paints it under its own glyphs.
    pub fn draw_runs(
        &mut self,
        pixmap: &mut Pixmap,
        runs: &[(String, TextStyle)],
        x: f32,
        y: f32,
        max_width: f32,
        clip: Option<(f32, f32, f32, f32)>,
        float: Option<(f32, f32)>,
    ) -> f32 {
        if float.is_some() {
            let lines = self.layout_paragraph(runs, max_width, float);
            let mut height = 0.0f32;
            for (words, line_top) in &lines {
                let line_height = words
                    .iter()
                    .map(|(_, style, _)| style.line_height)
                    .fold(0.0_f32, f32::max)
                    .max(1.0);
                for (word, style, word_x) in words {
                    if let Some(background) = style.background {
                        let mut paint = tiny_skia::Paint::default();
                        paint.set_color(background);
                        let width = self.advance(word, style);
                        if let Some(rect) = tiny_skia::Rect::from_xywh(
                            x + word_x - 2.0,
                            y + line_top + 1.0,
                            width + 4.0,
                            line_height - 2.0,
                        ) {
                            let path = tiny_skia::PathBuilder::from_rect(rect);
                            pixmap.fill_path(
                                &path,
                                &paint,
                                tiny_skia::FillRule::Winding,
                                tiny_skia::Transform::identity(),
                                None,
                            );
                        }
                    }
                    self.draw(pixmap, word, style, x + word_x, y + line_top, 10_000.0, clip);
                }
                height = line_top + line_height;
            }
            return height;
        }
        let mut cursor_x = x;
        let mut cursor_y = y;
        let mut line_height = 0.0f32;
        let mut written = 0.0f32;

        for (run_text, style) in runs {
            line_height = line_height.max(style.line_height.max(1.0));
            let mut placed: Vec<(String, f32, f32, f32)> = Vec::new();
            for word in run_text.split_whitespace() {
                let width = self.advance(word, style);
                let space = self.advance(" ", style);
                let needed = if cursor_x > x { space + width } else { width };
                if cursor_x > x && cursor_x + needed > x + max_width {
                    cursor_x = x;
                    cursor_y += line_height;
                    written = cursor_y;
                } else if cursor_x > x {
                    cursor_x += space;
                }
                placed.push((word.to_string(), cursor_x, cursor_y, width));
                cursor_x += width;
            }

            if let Some(background) = style.background {
                if background.alpha() > 0.0 {
                    let mut paint = tiny_skia::Paint::default();
                    paint.set_color(background);
                    paint.anti_alias = true;
                    let mut index = 0;
                    while index < placed.len() {
                        let line_top = placed[index].2;
                        let start_x = placed[index].1 - 2.0;
                        let mut end_x = start_x;
                        while index < placed.len() && placed[index].2 == line_top {
                            end_x = placed[index].1 + placed[index].3 + 3.0;
                            index += 1;
                        }
                        if let Some(rect) = tiny_skia::Rect::from_xywh(
                            start_x,
                            line_top + 1.0,
                            (end_x - start_x).max(1.0),
                            style.line_height.max(1.0) - 2.0,
                        ) {
                            let path = tiny_skia::PathBuilder::from_rect(rect);
                            pixmap.fill_path(
                                &path,
                                &paint,
                                tiny_skia::FillRule::Winding,
                                tiny_skia::Transform::identity(),
                                None,
                            );
                        }
                    }
                }
            }

            for (word, word_x, word_y, _) in &placed {
                // The words are placed already, so the single-run painter must not apply
                // text-align again: it would shift them by (10000 - width) / 2 and draw
                // them five thousand pixels off the frame.
                let mut placed_style = style.clone();
                placed_style.align = crate::style::TextAlign::Left;
                self.draw(pixmap, word, &placed_style, *word_x, *word_y, 10_000.0, clip);
            }
            if cursor_x > x {
                cursor_x += self.advance(" ", style);
            }
        }
        written.max(cursor_y + line_height) - y
    }


    /// The glow under a run: painted into a small pixmap, blurred, then composited.
    #[allow(clippy::too_many_arguments)]
    fn draw_shadow(
        &mut self,
        pixmap: &mut Pixmap,
        text: &str,
        style: &TextStyle,
        x: f32,
        y: f32,
        max_width: f32,
        clip: Option<(f32, f32, f32, f32)>,
        shadow: (f32, f32, f32, tiny_skia::Color),
    ) {
        let (dx, dy, blur, colour) = shadow;
        let pad = (blur * 1.5).ceil() as i32 + 2;
        let left = ((x - pad as f32).floor() as i32).max(0);
        let top = ((y - pad as f32).floor() as i32).max(0);
        let right = ((x + max_width + pad as f32).ceil() as i32).min(pixmap.width() as i32);
        let bottom = ((y + style.line_height * 4.0 + pad as f32).ceil() as i32)
            .min(pixmap.height() as i32);
        let width = (right - left).max(1) as u32;
        let height = (bottom - top).max(1) as u32;
        let Some(mut layer) = Pixmap::new(width, height) else { return };

        let mut shadow_style = style.clone();
        shadow_style.shadows.clear();
        shadow_style.color = tiny_skia::Color::from_rgba8(255, 255, 255, 255);
        shadow_style.opacity = 1.0;
        self.draw(
            &mut layer,
            text,
            &shadow_style,
            x - left as f32,
            y - top as f32,
            max_width,
            None,
        );
        let mut data = layer.data().to_vec();
        blur_alpha(&mut data, width, height, (blur / 2.0).max(1.0) as u32);

        // Composite the blurred mask in the shadow's colour.
        let alpha = colour.alpha() * style.opacity.clamp(0.0, 1.0);
        let tint = colour.to_color_u8();
        for row in 0..height {
            for column in 0..width {
                let index = (row * width + column) as usize * 4;
                let coverage = data[index + 3] as f32 / 255.0 * alpha;
                if coverage <= 0.0 {
                    continue;
                }
                let px = left as u32 + column + dx as u32;
                let py = top as u32 + row + dy as u32;
                if px >= pixmap.width() || py >= pixmap.height() {
                    continue;
                }
                if let Some((cx, cy, cw, ch)) = clip {
                    if (px as f32) < cx || (py as f32) < cy || (px as f32) > cx + cw || (py as f32) > cy + ch {
                        continue;
                    }
                }
                let target = (py * pixmap.width() + px) as usize;
                let destination = pixmap.pixels()[target].demultiply();
                let blend = |src: u8, dst: u8| {
                    ((src as f32 * coverage + dst as f32 * (1.0 - coverage)).clamp(0.0, 255.0)) as u8
                };
                let r = blend(tint.red(), destination.red());
                let g = blend(tint.green(), destination.green());
                let b = blend(tint.blue(), destination.blue());
                pixmap.pixels_mut()[target] =
                    tiny_skia::PremultipliedColorU8::from_rgba(r, g, b, 255)
                        .unwrap_or(tiny_skia::PremultipliedColorU8::TRANSPARENT);
            }
        }
    }

    pub fn draw(
        &mut self,
        pixmap: &mut Pixmap,
        text: &str,
        style: &TextStyle,
        x: f32,
        y: f32,
        max_width: f32,
        clip: Option<(f32, f32, f32, f32)>,
    ) {
        if text.is_empty() {
            return;
        }
        for shadow in style.shadows.clone() {
            self.draw_shadow(pixmap, text, style, x, y, max_width, clip, shadow);
        }
        let mut buffer = self.buffer(text, style, max_width);
        buffer.shape_until_scroll(&mut self.font_system, false);
        let color = style.color.to_color_u8();
        let alpha = (255.0 * style.opacity.clamp(0.0, 1.0)) as u8;
        let glyph_color = cosmic_text::Color::rgba(color.red(), color.green(), color.blue(), alpha);

        // `with_pixels` already applies the glyph placement and the colour, which is
        // exactly the part that hand-rolled blitting got wrong.
        for run in buffer.layout_runs() {
            // text-align shifts each line inside the content box.
            let shift = match style.align {
                crate::style::TextAlign::Center => ((max_width - run.line_w) / 2.0).max(0.0),
                crate::style::TextAlign::Right => (max_width - run.line_w).max(0.0),
                crate::style::TextAlign::Left => 0.0,
            };
            for glyph in run.glyphs {
                // The baseline sits this far below the line box top: measured against the browser.
                // cosmic-text hands back the baseline directly: no half-leading to undo.
                let physical = glyph.physical((x + shift, y + run.line_y), 1.0);
                let mut pixels: Vec<(i32, i32, cosmic_text::Color)> = Vec::new();
                self.swash_cache.with_pixels(
                    &mut self.font_system,
                    physical.cache_key,
                    glyph_color,
                    |gx, gy, pixel| pixels.push((gx, gy, pixel)),
                );
                for (gx, gy, pixel) in pixels {
                    let px = physical.x + gx;
                    let py = physical.y + gy;
                    if px < 0 || py < 0 || px >= pixmap.width() as i32 || py >= pixmap.height() as i32 {
                        continue;
                    }
                    let coverage = pixel.a() as f32 / 255.0;
                    if coverage <= 0.0 {
                        continue;
                    }
                    let index = (py as u32 * pixmap.width() + px as u32) as usize;
                    let destination = pixmap.pixels()[index].demultiply();
                    let blend = |src: u8, dst: u8| {
                        ((src as f32 * coverage + dst as f32 * (1.0 - coverage)).clamp(0.0, 255.0)) as u8
                    };
                    let r = blend(pixel.r(), destination.red());
                    let g = blend(pixel.g(), destination.green());
                    let b = blend(pixel.b(), destination.blue());
                    pixmap.pixels_mut()[index] =
                        PremultipliedColorU8::from_rgba(r, g, b, 255).unwrap_or(PremultipliedColorU8::TRANSPARENT);
                }
            }
        }
    }

    /// Every family the system has, for the probes.
    pub fn families(&self) -> Vec<String> {
        self.font_system
            .db()
            .faces()
            .flat_map(|face| face.families.iter().map(|(name, _)| name.to_string()))
            .collect()
    }

    /// Is this family installed?
    fn has_family(&self, name: &str) -> bool {
        self.font_system
            .db()
            .faces()
            .any(|face| {
                face.families
                    .iter()
                    .any(|(family, _)| family.to_string().eq_ignore_ascii_case(name))
            })
    }

    fn buffer(&mut self, text: &str, style: &TextStyle, max_width: f32) -> Buffer {
        let metrics = Metrics::new(style.font_size, style.line_height);
        let mut buffer = Buffer::new(&mut self.font_system, metrics);
        buffer.set_size(Some(max_width.max(1.0)), None);
        // A family with two faces has no 600: the browser rounds it to the bold one.
        let weight = if style.weight >= 600 { 700 } else { 400 };
        let mut attrs = Attrs::new().weight(cosmic_text::Weight(weight));
        if style.italic {
            attrs = attrs.style(cosmic_text::Style::Italic);
        }
        if style.letter_spacing.abs() > 0.01 {
            // cosmic-text takes the tracking as a fraction of the em.
            attrs = attrs.letter_spacing(style.letter_spacing / style.font_size.max(1.0));
        }
        if let Some(family) = &style.family {
            // The list is a fallback chain: take the first family the system has.
            for candidate in family.split(',') {
                let name = candidate.trim().trim_matches('"').trim_matches('\'').trim();
                if name.is_empty() {
                    continue;
                }
                if self.has_family(name) {
                    attrs = attrs.family(cosmic_text::Family::Name(name));
                    break;
                }
            }
        }
        let text = if style.uppercase { &text.to_uppercase() } else { text };
        buffer.set_text(text, &attrs, Shaping::Advanced, None);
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
    clip: Option<(f32, f32, f32, f32)>,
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
            if let Some((clip_x, clip_y, clip_width, clip_height)) = clip {
                let inside = (x as f32) >= clip_x
                    && (y as f32) >= clip_y
                    && (x as f32) < clip_x + clip_width
                    && (y as f32) < clip_y + clip_height;
                if !inside {
                    continue;
                }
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
