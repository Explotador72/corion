# Borders have sides: the page draws a bottom border under the masthead and dotted rules
# under the log entries, and only the `border` shorthand was understood.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:60]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


patch(Path("src/style.rs"), [
    (
        "    pub border: f32,",
        "    pub border: f32,\n    /// A width per side, when the page sets them one by one.\n    pub border_side: [Option<f32>; 4],",
    ),
    (
        "            border: 0.0,",
        "            border: 0.0,\n            border_side: [None; 4],",
    ),
    (
        '''            "border-width" => style.border = px(value).unwrap_or(style.border),''',
        '''            "border-width" => style.border = px(value).unwrap_or(style.border),
            "border-top" | "border-right" | "border-bottom" | "border-left" => {
                let side: usize = match name.as_str() {
                    "border-top" => 0,
                    "border-right" => 1,
                    "border-bottom" => 2,
                    _ => 3,
                };
                let width = value
                    .split_whitespace()
                    .find_map(px)
                    .unwrap_or(0.0);
                style.border_side[side] = Some(width);
                if let Some(color) = value.split_whitespace().find_map(color_of) {
                    style.border_color = color;
                }
            }''',
    ),
])

# an effective width per side
text = Path("src/style.rs").read_text(encoding="utf-8")
method = '''
    /// The border width of each side: top, right, bottom, left.
    pub fn border_widths(&self) -> [f32; 4] {
        let mut widths = [self.border; 4];
        for side in 0..4 {
            if let Some(width) = self.border_side[side] {
                widths[side] = width;
            }
        }
        widths
    }

'''
if "fn border_widths" not in text:
    text = text.replace("    /// Everything that can only be resolved once the font size is final.", method + "    /// Everything that can only be resolved once the font size is final.", 1)
    Path("src/style.rs").write_text(text, encoding="utf-8")

# taffy: a border per side
layout = Path("src/layout.rs")
source = layout.read_text(encoding="utf-8")
import re
found = re.search(r"border: Rect \{[^}]*\}", source)
if not found:
    print("NO ENCONTRADO: rect de borde en taffy")
else:
    source = source.replace(
        found.group(0),
        """border: {
            let widths = style.border_widths();
            Rect {
                left: LengthPercentage::length(widths[3]),
                right: LengthPercentage::length(widths[1]),
                top: LengthPercentage::length(widths[0]),
                bottom: LengthPercentage::length(widths[2]),
            }
        }""",
        1,
    )
    layout.write_text(source, encoding="utf-8")
    print("borde por lado en taffy")
print("bordes con lados")
