# Paint the run background before its words, not after.
from pathlib import Path

path = Path("src/text.rs")
text = path.read_text(encoding="utf-8")

start = text.find("    pub fn draw_runs(")
if start < 0:
    raise SystemExit("NO ENCONTRADO: draw_runs")
head_end = text.find("    ) -> f32 {", start)
body_end = text.find("\n    }\n", head_end)
if head_end < 0 or body_end < 0:
    raise SystemExit("NO ENCONTRADO: cuerpo de draw_runs")

body = '''    ) -> f32 {
        let mut cursor_x = x;
        let mut cursor_y = y;
        let mut line_height = 0.0f32;
        let mut written = 0.0f32;

        for (run_text, style) in runs {
            line_height = line_height.max(style.line_height.max(1.0));
            let words: Vec<&str> = run_text.split_whitespace().collect();
            // Lay the words out first: the background has to be under the glyphs.
            let mut placed: Vec<(&str, f32, f32)> = Vec::new();
            for word in words {
                let (width, _) = self.measure(word, style, 10_000.0);
                let space = self.measure(" ", style, 10_000.0).0;
                let needed = if cursor_x > x { space + width } else { width };
                if cursor_x > x && cursor_x + needed > x + max_width {
                    cursor_x = x;
                    cursor_y += line_height;
                    written = cursor_y;
                } else if cursor_x > x {
                    cursor_x += space;
                }
                placed.push((word, cursor_x, cursor_y));
                cursor_x += width;
            }
            if let Some(background) = style.background {
                for line in 0..3 {
                    let words_in_line: Vec<&(&str, f32, f32)> =
                        placed.iter().filter(|(_, _, y)| *y == y0(placed.as_slice(), line)).collect();
                    let _ = words_in_line;
                }
            }
            if let Some(background) = style.background {
                let mut index = 0;
                while index < placed.len() {
                    let line_top = placed[index].2;
                    let mut end_x = placed[index].1;
                    while index < placed.len() && placed[index].2 == line_top {
                        end_x = placed[index].1;
                        let width = self.measure(placed[index].0, style, 10_000.0).0;
                        end_x += width + 3.0;
                        index += 1;
                    }
                    if background.alpha() > 0.0 {
                        let mut paint = tiny_skia::Paint::default();
                        paint.set_color(background);
                        paint.anti_alias = true;
                        if let Some(rect) = tiny_skia::Rect::from_xywh(
                            placed[index.saturating_sub(1)].1.min(placed[0].1) - 2.0,
                            line_top + 1.0,
                            end_x - (placed[0].1 - 2.0),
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
            for (word, word_x, word_y) in &placed {
                self.draw(pixmap, word, style, *word_x, *word_y, 10_000.0, clip);
            }
            if cursor_x > x {
                cursor_x += self.measure(" ", style, 10_000.0).0;
            }
        }
        written.max(cursor_y + line_height) - y
    }
'''

text = text[:head_end] + body + text[body_end + 7:]
path.write_text(text, encoding="utf-8")
print("fondo antes que el glifo")
