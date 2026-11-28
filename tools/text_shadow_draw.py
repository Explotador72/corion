# The halo: draw the same glyphs under the text, offset by the shadow and spread over a
# few taps so a blur reads as a soft glow instead of a hard copy.
from pathlib import Path

path = Path("src/text.rs")
text = path.read_text(encoding="utf-8")

old = """        if text.is_empty() {
            return;
        }
        let mut buffer = self.buffer(text, style, max_width);"""
new = """        if text.is_empty() {
            return;
        }
        if let Some((dx, dy, blur, colour)) = style.shadow {
            // A shadow is the same run painted under the text. The blur is approximated
            // with eight taps around the glyph, each carrying an eighth of the alpha.
            let mut shadow = style.clone();
            shadow.shadow = None;
            shadow.color = colour;
            let base = style.opacity.clamp(0.0, 1.0) * colour.alpha();
            if blur >= 1.0 {
                shadow.opacity = base / 8.0;
                let radius = blur / 2.0;
                for tap in 0..8 {
                    let angle = tap as f32 * std::f32::consts::FRAC_PI_4;
                    self.draw(
                        pixmap,
                        text,
                        &shadow,
                        x + dx + radius * angle.cos(),
                        y + dy + radius * angle.sin(),
                        max_width,
                        clip,
                    );
                }
            } else {
                shadow.opacity = base;
                self.draw(pixmap, text, &shadow, x + dx, y + dy, max_width, clip);
            }
        }
        let mut buffer = self.buffer(text, style, max_width);"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: entrada de draw")
text = text.replace(old, new, 1)
path.write_text(text, encoding="utf-8")
print("sombra de texto")
