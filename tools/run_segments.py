# One background per run segment on a line, not one per word.
from pathlib import Path

path = Path("src/text.rs")
text = path.read_text(encoding="utf-8")

start = text.find("    pub fn draw_runs(")
if start < 0:
    raise SystemExit("NO ENCONTRADO: draw_runs")
end = text.find("\n    }\n", text.find("written.max(cursor_y + line_height) - y", start))
end = text.find("\n    }\n", end + 1) if end >= 0 else -1
if end < 0:
    raise SystemExit("NO ENCONTRADO: fin de draw_runs")

new = '''    pub fn draw_runs(
        &mut self,
        pixmap: &mut Pixmap,
        runs: &[(String, TextStyle)],
        x: f32,
        y: f32,
        max_width: f32,
        clip: Option<(f32, f32, f32, f32)>,
    ) -> f32 {
        let mut cursor_x = x;
        let mut cursor_y = y;
        let mut line_height = 0.0f32;
        let mut written = 0.0f32;
        let space_of = |engine: &mut Self, style: &TextStyle| {
            engine.measure(" ", style, 10_000.0).0
        };

        for (run_text, style) in runs {
            line_height = line_height.max(style.line_height.max(1.0));
            let words: Vec<&str> = run_text.split_whitespace().collect();
            // A background belongs to the whole run: one rect per line segment.
            let mut segment: Option<(f32, f32)> = None;
            let mut flush = |pixmap: &mut Pixmap, segment: &mut Option<(f32, f32)>, engine: &mut Self| {
                if let (Some((start_x, end_x)), Some(background)) = (*segment, style.background) {
                    if end_x > start_x && background.alpha() > 0.0 {
                        let mut paint = tiny_skia::Paint::default();
                        paint.set_color(background);
                        paint.anti_alias = true;
                        if let Some(rect) = tiny_skia::Rect::from_xywh(
                            start_x,
                            cursor_y + 1.0,
                            end_x - start_x,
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
                *segment = None;
                let _ = engine;
            };

            for word in words {
                let (width, _) = self.measure(word, style, 10_000.0);
                let space = space_of(self, style);
                let needed = if cursor_x > x { space + width } else { width };
                if cursor_x > x && cursor_x + needed > x + max_width {
                    flush(pixmap, &mut segment, self);
                    cursor_x = x;
                    cursor_y += line_height;
                    written = cursor_y;
                } else if cursor_x > x {
                    cursor_x += space;
                }
                if style.background.is_some() {
                    segment = Some(match segment {
                        Some((start_x, _)) => (start_x, cursor_x + width + 3.0),
                        None => (cursor_x - 2.0, cursor_x + width + 3.0),
                    });
                }
                self.draw(pixmap, word, style, cursor_x, cursor_y, 10_000.0, clip);
                cursor_x += width;
            }
            flush(pixmap, &mut segment, self);
            if cursor_x > x {
                cursor_x += space_of(self, style);
            }
        }
        written.max(cursor_y + line_height) - y
    }
'''

text = text[:start] + new + text[end + 7:]
path.write_text(text, encoding="utf-8")
print("segmentos de fondo")
