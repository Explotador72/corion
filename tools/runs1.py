# Inline runs: a paragraph keeps the style of each of its runs (a gold <code>, a bold
# word) and the painter lays them out word by word with wrapping.
from pathlib import Path

# ── text engine ────────────────────────────────────────────────────────────────
path = Path("src/text.rs")
text = path.read_text(encoding="utf-8")

anchor = "    /// Draw a run of text, wrapping at `max_width`."
if anchor not in text:
    anchor = "    pub fn draw("

helper = '''
    /// Draw several styled runs as one paragraph: words are placed in order and the
    /// line breaks when the next word does not fit, so a gold <code> keeps its colour
    /// inside the wrapping.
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
                self.draw(pixmap, word, style, cursor_x, cursor_y, 10_000.0, clip);
                cursor_x += width;
            }
            // The space between runs is a real space in the source text.
            if cursor_x > x {
                cursor_x += self.measure(" ", style, 10_000.0).0;
            }
        }
        written.max(cursor_y + line_height) - y
    }

'''
if "fn draw_runs" not in text:
    text = text.replace("    pub fn draw(", helper + "    pub fn draw(", 1)
    path.write_text(text, encoding="utf-8")

# ── the text box carries the runs ──────────────────────────────────────────────
path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")

text = text.replace(
    """pub struct TextBox {
    pub text: String,
    pub style: TextStyle,""",
    """pub struct TextBox {
    pub text: String,
    pub style: TextStyle,
    /// Styled runs inside the text, when the paragraph mixes colours or weights.
    pub runs: Vec<(String, TextStyle)>,""",
    1,
)

# every TextBox literal gets an empty run list
text = text.replace(
    "                    style: effective.text_style(),\n                    padding: [0.0; 4],\n                    border: 0.0,\n                },\n            );",
    "                    style: effective.text_style(),\n                    runs: Vec::new(),\n                    padding: [0.0; 4],\n                    border: 0.0,\n                },\n            );",
)
text = text.replace(
    "                            style: cap_text_style,\n                            padding: [0.0; 4],\n                            border: 0.0,",
    "                            style: cap_text_style,\n                            runs: Vec::new(),\n                            padding: [0.0; 4],\n                            border: 0.0,",
)

path.write_text(text, encoding="utf-8")
print("tramos preparados")
