# inline-block / inline-flex shrink to their content; the ribbon must not span the card.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:70]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


patch(Path("src/style.rs"), [
    (
        "    pub clip_polygon: Option<Vec<(f32, f32)>>,",
        "    pub clip_polygon: Option<Vec<(f32, f32)>>,\n    /// inline-block / inline-flex: the box is as wide as its content.\n    pub inline_box: bool,",
    ),
    (
        "            clip_polygon: None,",
        "            clip_polygon: None,\n            inline_box: false,",
    ),
    (
        '''                    "inline" | "inline-block" | "inline-flex" => Display::Inline,''',
        '''                    "inline" => Display::Inline,
                    "inline-block" | "inline-flex" | "inline-grid" => {
                        style.inline_box = true;
                        Display::Inline
                    }''',
    ),
    (
        "        if from.has_display {",
        "        if from.inline_box {\n            self.inline_box = true;\n        }\n        if from.has_display {",
    ),
])

layout = Path("src/layout.rs")
text = layout.read_text(encoding="utf-8")
old = "    let taffy_style = to_taffy(&effective);"
new = """    // An inline-level box shrinks to its content instead of filling the line.
    if effective.inline_box && matches!(effective.width, Length::Auto) {
        effective.width = Length::Px(0.0);
        effective.min_width = Length::Auto;
        effective.max_width = Length::Percent(100.0);
        effective.shrink_to_fit = true;
    }
    let taffy_style = to_taffy(&effective);"""
if old in text:
    text = text.replace(old, new, 1)
    layout.write_text(text, encoding="utf-8")
else:
    print("NO ENCONTRADO: nodo taffy")

# `shrink_to_fit` becomes fit-content with the content as the argument.
patch(Path("src/style.rs"), [
    (
        "    pub inline_box: bool,",
        "    pub inline_box: bool,\n    pub shrink_to_fit: bool,",
    ),
    (
        "            inline_box: false,",
        "            inline_box: false,\n            shrink_to_fit: false,",
    ),
])

patch(Path("src/layout.rs"), [
    (
        """        width: dimension_in(style.width, viewport),""",
        """        width: if style.shrink_to_fit {
            Dimension::fit_content(LengthPercentage::length(0.0))
        } else {
            dimension_in(style.width, viewport)
        },""",
    ),
])

print("inline box")
