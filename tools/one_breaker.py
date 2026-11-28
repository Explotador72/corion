# Measure and paint must be the same function. cosmic-text wrapped the box one way and the
# engine's breaker drew it another: spaces appeared at element boundaries in one and not the
# other, and the line-height the box used was not the one the text was drawn with.
from pathlib import Path

edits = []

# ---- 1. text.rs: the breaker decides the space from the source, not from the cursor.
text_path = Path("src/text.rs")
text = text_path.read_text(encoding="utf-8")

old_breaker = '''        for (run_text, style) in runs {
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
        }'''

new_breaker = '''        // Whether the source had a blank between the previous run and this word. A run
        // glued to the one before it (`</samp>.`) must not gain one: inventing it put a
        // blank before the punctuation and eight pixels on the line.
        let mut pending = false;
        for (run_text, style) in runs {
            line_height = line_height.max(style.line_height.max(1.0));
            if run_text.trim().is_empty() {
                pending = true;
                continue;
            }
            let mut first = true;
            for word in run_text.split_whitespace() {
                let separated = if first {
                    pending || run_text.starts_with(' ')
                } else {
                    true
                };
                pending = false;
                first = false;
                let width = self.advance(word, style);
                let space = self.advance(" ", style);
                let (indent, available) = match float {
                    Some((float_width, float_height)) if line_top < float_height => {
                        (float_width, max_width - float_width)
                    }
                    _ => (0.0, max_width),
                };
                let used = cursor_x - indent;
                let need_space = used > 0.0 && separated;
                let needed = if need_space { space + width } else { width };
                if used > 0.0 && used + needed > available {
                    lines.push((std::mem::take(&mut current), line_top));
                    line_top += line_height;
                    cursor_x = 0.0;
                    let next_indent = match float {
                        Some((float_width, float_height)) if line_top < float_height => {
                            float_width
                        }
                        _ => 0.0,
                    };
                    cursor_x = next_indent;
                    current.push((word.to_string(), style.clone(), cursor_x));
                    cursor_x += width;
                    continue;
                }
                if need_space {
                    cursor_x += space;
                } else if current.is_empty() {
                    cursor_x = indent;
                }
                current.push((word.to_string(), style.clone(), cursor_x));
                cursor_x += width;
            }
        }'''
if old_breaker in text:
    text = text.replace(old_breaker, new_breaker, 1)
    edits.append("breaker")
else:
    edits.append("MISS breaker")

# ---- 2. text.rs: the painting loop uses the same rule.
old_paint = '''        for (run_text, style) in runs {
            line_height = line_height.max(style.line_height.max(1.0));
            let mut placed: Vec<(String, f32, f32, f32)> = Vec::new();
            for word in run_text.split_whitespace() {
                let width = self.advance(word, style);
                let space = self.advance(" ", style);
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
            }'''

new_paint = '''        let mut pending = false;
        for (run_text, style) in runs {
            line_height = line_height.max(style.line_height.max(1.0));
            if run_text.trim().is_empty() {
                pending = true;
                continue;
            }
            let mut placed: Vec<(String, f32, f32, f32)> = Vec::new();
            let mut first = true;
            for word in run_text.split_whitespace() {
                let separated = if first {
                    pending || run_text.starts_with(' ')
                } else {
                    true
                };
                pending = false;
                first = false;
                let width = self.advance(word, style);
                let space = self.advance(" ", style);
                let need_space = cursor_x > x && separated;
                let needed = if need_space { space + width } else { width };
                if cursor_x > x && cursor_x + needed > x + max_width {
                    cursor_x = x;
                    cursor_y += line_height;
                    written = cursor_y;
                } else if need_space {
                    cursor_x += space;
                }
                placed.push((word.to_string(), cursor_x, cursor_y, width));
                cursor_x += width;
            }'''
if old_paint in text:
    text = text.replace(old_paint, new_paint, 1)
    edits.append("paint")
else:
    edits.append("MISS paint")
text_path.write_text(text, encoding="utf-8")

# ---- 3. layout.rs: the runs carry the blank between elements.
layout_path = Path("src/layout.rs")
layout = layout_path.read_text(encoding="utf-8")

old_runs = '''    if node.tag == "#text" {
        let text = node.text.trim();
        if !text.is_empty() {
            out.push((text.to_string(), parent.text_style()));
        }
        return;
    }'''
new_runs = '''    if node.tag == "#text" {
        let trimmed = node.text.trim();
        if trimmed.is_empty() {
            // A blank between two inline elements is a separator, and the breaker has
            // to know it was there.
            if node.text.chars().any(|character| character.is_whitespace()) {
                out.push((" ".to_string(), parent.text_style()));
            }
            return;
        }
        let leading = node.text.starts_with(|character: char| character.is_whitespace());
        let text = if leading {
            format!(" {trimmed}")
        } else {
            trimmed.to_string()
        };
        out.push((text, parent.text_style()));
        return;
    }'''
if old_runs in layout:
    layout = layout.replace(old_runs, new_runs, 1)
    edits.append("runs")
else:
    edits.append("MISS runs")

# ---- 4. layout.rs: the box is measured by the same breaker that paints it.
old_measure = '''            if let (Some(float), true) = (text_box.float, text_box.runs.len() > 1) {
                // A float changes how many lines the run needs, so the box height has to
                // come from the same breaker the painter uses.
                let lines = measure_engine.layout_paragraph(&text_box.runs, available_width, Some(float));
                let line_height = text_box
                    .runs
                    .iter()
                    .map(|(_, style)| style.line_height)
                    .fold(0.0_f32, f32::max)
                    .max(1.0);
                text_height = (lines.len() as f32 * line_height).ceil();
                text_width = available_width;
            }'''
new_measure = '''            if !text_box.runs.is_empty() {
                // The box comes from the same breaker the painter uses. Measured one way
                // and painted another, a paragraph carried a phantom line and a `<pre>`
                // lost a line's worth of leading.
                let lines =
                    measure_engine.layout_paragraph(&text_box.runs, available_width, text_box.float);
                let line_height = text_box
                    .runs
                    .iter()
                    .map(|(_, style)| style.line_height)
                    .fold(text_box.style.line_height, f32::max)
                    .max(1.0);
                text_height = (lines.len() as f32 * line_height).ceil();
                text_width = available_width;
            }'''
if old_measure in layout:
    layout = layout.replace(old_measure, new_measure, 1)
    edits.append("measure")
else:
    edits.append("MISS measure")
layout_path.write_text(layout, encoding="utf-8")

print(" ".join(edits))
