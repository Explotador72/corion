# A real shadow: the run is painted into its own pixmap, blurred with three box passes and
# composited under the text. A ring of offset copies reads as a duplicate, not a glow.
from pathlib import Path

path = Path("src/text.rs")
text = path.read_text(encoding="utf-8")

helper = '''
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

'''
if "fn blur_alpha" not in text:
    text = text.replace("impl TextEngine {", helper + "impl TextEngine {", 1)

old = """        if text.is_empty() {
            return;
        }
        let mut buffer = self.buffer(text, style, max_width);"""
new = """        if text.is_empty() {
            return;
        }
        if let Some((dx, dy, blur, colour)) = style.shadow {
            self.draw_shadow(pixmap, text, style, x, y, max_width, clip, (dx, dy, blur, colour));
        }
        let mut buffer = self.buffer(text, style, max_width);"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: entrada de draw")
text = text.replace(old, new, 1)

shadow = '''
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
        shadow_style.shadow = None;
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

'''
if "fn draw_shadow" not in text:
    text = text.replace("    pub fn draw(\n", shadow + "    pub fn draw(\n", 1)

path.write_text(text, encoding="utf-8")
print("sombra con desenfoque real")
