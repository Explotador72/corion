# inline-block / inline-flex shrink to their content: a ribbon that spans the whole
# card width is not the ribbon of the reference.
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
        "    pub justify_items: Align,",
        "    pub justify_items: Align,",
    ),
    (
        "    pub clip_polygon: Option<Vec<(f32, f32)>>,",
        "    pub clip_polygon: Option<Vec<(f32, f32)>>,\n    /// inline-block / inline-flex: the box shrinks to its content.\n    pub inline_box: bool,",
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
])

# a display override inside the cascade must carry the flag: handled by `overlay`
text = Path("src/style.rs").read_text(encoding="utf-8")
if "if from.inline_box {" not in text:
    text = text.replace(
        "        if from.has_display {",
        "        if from.inline_box {\n            self.inline_box = true;\n        }\n        if from.has_display {",
        1,
    )
    Path("src/style.rs").write_text(text, encoding="utf-8")

# layout: fit-content for those boxes
layout = Path("src/layout.rs")
source = layout.read_text(encoding="utf-8")
old_box = """    let taffy_style = to_taffy(&effective);"""
new_box = """    let mut effective = effective;
    if effective.inline_box {
        // Shrink to fit: a pill, a badge or a ribbon is as wide as its content.
        effective.width = crate::style::Length::Auto;
        effective.max_width = crate::style::Length::Percent(100.0);
    }
    let taffy_style = to_taffy(&effective);"""
if old_box in source:
    source = source.replace(old_box, new_box, 1)
    layout.write_text(source, encoding="utf-8")
else:
    print("NO ENCONTRADO: nodo taffy")

print("inline box")
