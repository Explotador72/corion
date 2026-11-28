# Place words with the exact advance, not the rounded box width: rounding each word up
# drifts the run to the right.
from pathlib import Path

path = Path("src/text.rs")
text = path.read_text(encoding="utf-8")

old = """    pub fn measure(&mut self, text: &str, style: &TextStyle, max_width: f32) -> (f32, f32) {"""
new = """    /// The width a run actually advances, without rounding.
    pub fn advance(&mut self, text: &str, style: &TextStyle) -> f32 {
        self.measure(text, style, 10_000.0).0
    }

    pub fn measure(&mut self, text: &str, style: &TextStyle, max_width: f32) -> (f32, f32) {"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: measure")
text = text.replace(old, new, 1)

path.write_text(text, encoding="utf-8")

# measure() rounds up for the box; give the runs an unrounded width.
text = Path("src/text.rs").read_text(encoding="utf-8")
text = text.replace(
    """    pub fn advance(&mut self, text: &str, style: &TextStyle) -> f32 {
        self.measure(text, style, 10_000.0).0
    }""",
    """    pub fn advance(&mut self, text: &str, style: &TextStyle) -> f32 {
        let mut buffer = self.buffer(text, style, 10_000.0);
        buffer.shape_until_scroll(&mut self.font_system, false);
        buffer
            .layout_runs()
            .map(|run| run.line_w)
            .fold(0.0_f32, f32::max)
    }""",
    1,
)
Path("src/text.rs").write_text(text, encoding="utf-8")

# draw_runs positions with advance()
runs = Path("src/text.rs").read_text(encoding="utf-8")
runs = runs.replace(
    """                let (width, _) = self.measure(word, style, 10_000.0);
                let space = self.measure(" ", style, 10_000.0).0;""",
    """                let width = self.advance(word, style);
                let space = self.advance(" ", style);""",
)
runs = runs.replace(
    """            if cursor_x > x {
                cursor_x += self.measure(" ", style, 10_000.0).0;
            }""",
    """            if cursor_x > x {
                cursor_x += self.advance(" ", style);
            }""",
)
Path("src/text.rs").write_text(runs, encoding="utf-8")
print("anchos exactos")
