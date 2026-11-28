# The text box carries the float, measure and paint both use the line breaker.
from pathlib import Path

# ── layout: TextBox float + build ────────────────────────────────────────────
path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")

text = text.replace(
    "    /// Styled runs inside the text, when the paragraph mixes colours or weights.\n    pub runs: Vec<(String, TextStyle)>,",
    "    /// Styled runs inside the text, when the paragraph mixes colours or weights.\n    pub runs: Vec<(String, TextStyle)>,\n    /// A left float beside the first lines: (width, height).\n    pub float: Option<(f32, f32)>,",
    1,
)
text = text.replace("                    runs: run_texts.clone(),", "                    runs: run_texts.clone(),\n                    float: None,", 1)
text = text.replace("                    runs: Vec::new(),", "                    runs: Vec::new(),\n                    float: None,")
text = text.replace("                runs: Vec::new(),", "                runs: Vec::new(),\n                float: None,")

# the drop cap becomes a float instead of an indent
old_indent = """            if first_letter_size > 0.0 {
                let mut indented = styles.get(&leaf).cloned().unwrap_or_default();
                indented.margin[3] = first_letter_size;
                indented.has_margin = true;
                indented.margin_auto[3] = false;
                styles.insert(leaf, indented);
            }"""
new_indent = """            if first_letter_size > 0.0 {
                // The cap floats: only the lines beside it are narrowed.
                if let Some(entry) = texts.get_mut(&leaf) {
                    entry.float = Some((first_letter_size, first_letter_height));
                }
            }"""
if old_indent in text:
    text = text.replace(old_indent, new_indent, 1)
else:
    print("NO ENCONTRADO: sangria de la hoja")

# the leaf keeps its full width now
old_margin = """            // Room for the drop cap: the run starts beside it.
            margin: Rect {
                left: LengthPercentageAuto::length(first_letter_size),
                right: LengthPercentageAuto::length(0.0),
                top: LengthPercentageAuto::length(0.0),
                bottom: LengthPercentageAuto::length(0.0),
            },"""
if old_margin in text:
    text = text.replace(old_margin, "", 1)
else:
    print("NO ENCONTRADO: margen del capitular")

# the cap height goes with the width
text = text.replace(
    "                    children.push(cap);\n                    first_letter_size = cap_width + 4.0;",
    "                    children.push(cap);\n                    first_letter_size = cap_width + 4.0;\n                    first_letter_height = cap_text_style.line_height * 2.0;",
    1,
)
text = text.replace(
    "        let mut first_letter_size = 0.0f32;",
    "        let mut first_letter_size = 0.0f32;\n        let mut first_letter_height = 0.0f32;",
    1,
)

# measure: a floated paragraph counts the lines the breaker makes
old_measure = """            if !has_text {"""
text = text.replace(
    """            let (text_width, text_height) =
                measure_engine.measure(&text_box.text, &text_box.style, available_width);""",
    """            let (mut text_width, mut text_height) =
                measure_engine.measure(&text_box.text, &text_box.style, available_width);
            if let (Some(float), true) = (text_box.float, text_box.runs.len() > 1) {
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
            }
            let _ = (&mut text_width, &mut text_height);""",
    1,
)

path.write_text(text, encoding="utf-8")
print("flotacion en el texto")
