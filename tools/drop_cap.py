# The drop cap: the first letter becomes its own box and the paragraph text starts
# beside it.
from pathlib import Path

path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")

old = """        if let Ok(leaf) = tree.new_leaf(leaf_style) {
            // The leaf carries only text properties: the box decorations belong to the
            // element that owns the text, not to the run inside it."""
new = """        // A paragraph with a ::first-letter rule starts under a drop cap.
        let mut first_letter_size = 0.0f32;
        if let Some(cap_rule) = sheet.first_letter_for(ancestors, &facts) {
            if let Some(first) = own_text.chars().next() {
                let mut cap_style = cap_rule;
                // `em` inside ::first-letter is relative to the element's own size.
                let base = if effective.font_size > 0.5 { effective.font_size } else { 16.0 };
                cap_style.font_size = (cap_style.font_size * base / 13.0).max(base);
                cap_style.line_height = (cap_style.font_size * 0.9).round();
                let character = first.to_string();
                let cap_text_style = cap_style.text_style();
                let (cap_width, _) = measure_engine.measure(&character, &cap_text_style, 10_000.0);
                let cap_box = taffy::Style {
                    position: taffy::Position::Absolute,
                    inset: Rect {
                        left: LengthPercentageAuto::length(0.0),
                        top: LengthPercentageAuto::length(0.0),
                        right: LengthPercentageAuto::auto(),
                        bottom: LengthPercentageAuto::auto(),
                    },
                    size: Size {
                        width: Dimension::length(cap_width + 4.0),
                        height: Dimension::length(cap_text_style.line_height * 2.0),
                    },
                    ..Default::default()
                };
                if let Ok(cap) = tree.new_leaf(cap_box) {
                    let mut cap_box_style = cap_style.clone();
                    cap_box_style.padding = [0.0; 4];
                    cap_box_style.margin = [0.0; 4];
                    cap_box_style.border = 0.0;
                    cap_box_style.background = tiny_skia::Color::TRANSPARENT;
                    styles.insert(cap, cap_box_style);
                    texts.insert(
                        cap,
                        TextBox {
                            text: character,
                            style: cap_text_style,
                            padding: [0.0; 4],
                            border: 0.0,
                        },
                    );
                    children.push(cap);
                    first_letter_size = cap_width + 4.0;
                }
            }
        }

        if let Ok(leaf) = tree.new_leaf(leaf_style) {
            // The leaf carries only text properties: the box decorations belong to the
            // element that owns the text, not to the run inside it."""
if old not in text:
    raise SystemExit("NO ENCONTRADO: hoja de texto")
text = text.replace(old, new, 1)

# the paragraph text keeps clear of the cap
old_push = """            children.push(leaf);
        }
    }"""
new_push = """            if first_letter_size > 0.0 {
                let mut indented = styles.get(&leaf).cloned().unwrap_or_default();
                indented.margin[3] = first_letter_size;
                indented.has_margin = true;
                styles.insert(leaf, indented);
            }
            children.push(leaf);
        }
    }"""
if old_push in text:
    text = text.replace(old_push, new_push, 1)
else:
    print("NO ENCONTRADO: push de la hoja")

path.write_text(text, encoding="utf-8")
print("capitular")
