# draw_runs: word placement, one background per line segment, glyphs on top.
from pathlib import Path

path = Path("src/text.rs")
text = path.read_text(encoding="utf-8")

text = text.replace(
    "    pub family: Option<String>,",
    "    pub family: Option<String>,\n    /// Painted behind the run, as an inline <code> does.\n    pub background: Option<tiny_skia::Color>,",
    1,
)
text = text.replace(
    "            family: None,",
    "            family: None,\n            background: None,",
    1,
)

runs = '''    /// Draw several styled runs as one paragraph: the words are placed in order, the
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
    ) -> f32 {
        let mut cursor_x = x;
        let mut cursor_y = y;
        let mut line_height = 0.0f32;
        let mut written = 0.0f32;

        for (run_text, style) in runs {
            line_height = line_height.max(style.line_height.max(1.0));
            let mut placed: Vec<(String, f32, f32, f32)> = Vec::new();
            for word in run_text.split_whitespace() {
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
                self.draw(pixmap, word, style, *word_x, *word_y, 10_000.0, clip);
            }
            if cursor_x > x {
                cursor_x += self.measure(" ", style, 10_000.0).0;
            }
        }
        written.max(cursor_y + line_height) - y
    }

'''
if "pub fn draw_runs" not in text:
    text = text.replace("    pub fn draw(", runs + "    pub fn draw(", 1)

path.write_text(text, encoding="utf-8")
print("draw_runs limpio")
