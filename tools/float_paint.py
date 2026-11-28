# Painting honours the float through the same breaker, so the box and the ink agree.
from pathlib import Path

path = Path("src/text.rs")
text = path.read_text(encoding="utf-8")

old_head = """    pub fn draw_runs(
        &mut self,
        pixmap: &mut Pixmap,
        runs: &[(String, TextStyle)],
        x: f32,
        y: f32,
        max_width: f32,
        clip: Option<(f32, f32, f32, f32)>,
    ) -> f32 {"""
new_head = """    pub fn draw_runs(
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
        }"""
if old_head not in text:
    raise SystemExit("NO ENCONTRADO: cabecera de draw_runs")
text = text.replace(old_head, new_head, 1)
path.write_text(text, encoding="utf-8")

paint = Path("src/paint.rs")
source = paint.read_text(encoding="utf-8")
source = source.replace(
    """                    max_width,
                    node.clip,
                );
                let _ = drawn;""",
    """                    max_width,
                    node.clip,
                    text_box.float,
                );
                let _ = drawn;""",
    1,
)
paint.write_text(source, encoding="utf-8")
print("pintado con flotacion")
