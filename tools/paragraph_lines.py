# A left float narrows only the lines beside it. The engine indented the whole paragraph,
# so a three-line lede became five.
from pathlib import Path

# ── text: one line breaker for measuring and painting ─────────────────────────
path = Path("src/text.rs")
text = path.read_text(encoding="utf-8")

helper = '''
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

'''
if "fn layout_paragraph" not in text:
    text = text.replace("    /// Draw several styled runs as one paragraph", helper + "    /// Draw several styled runs as one paragraph", 1)
    path.write_text(text, encoding="utf-8")

print("partidor de lineas")
