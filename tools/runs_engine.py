# draw_runs, inserted after measure() without touching draw().
from pathlib import Path

path = Path("src/text.rs")
text = path.read_text(encoding="utf-8")

# background field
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

anchor = "    pub fn draw("
runs = '''    /// Draw several styled runs as one paragraph: words are placed in order and the
    /// line breaks when the next word does not fit, so an inline <code> keeps its
    /// colour and its background inside the wrapping.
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
            let words: Vec<&str> = run_text.split_whitespace().collect();
            let mut segment: Option<(f32, f32)> = None;
            for word in words {
                let (width, _) = self.measure(word, style, 10_000.0);
                let space = self.measure(" ", style, 10_000.0).0;
                let needed = if cursor_x > x { space + width } else { width };
                if cursor_x > x && cursor_x + needed > x + max_width {
                    paint_segment(pixmap, &mut segment, style, cursor_y);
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
            paint_segment(pixmap, &mut segment, style, cursor_y);
            if cursor_x > x {
                cursor_x += self.measure(" ", style, 10_000.0).0;
            }
        }
        written.max(cursor_y + line_height) - y
    }

'''
if "pub fn draw_runs" not in text:
    text = text.replace(anchor, runs + anchor, 1)

text += '''
/// One background rect for a run segment on a line.
fn paint_segment(
    pixmap: &mut Pixmap,
    segment: &mut Option<(f32, f32)>,
    style: &TextStyle,
    line_top: f32,
) {
    if let (Some((start_x, end_x)), Some(background)) = (*segment, style.background) {
        if end_x > start_x && background.alpha() > 0.0 {
            let mut paint = tiny_skia::Paint::default();
            paint.set_color(background);
            paint.anti_alias = true;
            if let Some(rect) = tiny_skia::Rect::from_xywh(
                start_x,
                line_top + 1.0,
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
}
'''

path.write_text(text, encoding="utf-8")
print("draw_runs insertado")
