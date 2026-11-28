# letter-spacing: the page tracks its labels (`.eyebrow`, `.ribbon`, captions) and the
# engine ignored the declaration, so those runs were narrower than the capture.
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
        "    pub z_index: i32,",
        "    pub z_index: i32,\n    /// Spacing added between glyphs, in pixels.\n    pub letter_spacing: f32,",
    ),
    (
        "            z_index: 0,",
        "            z_index: 0,\n            letter_spacing: 0.0,",
    ),
    (
        '''            "line-height" => {''',
        '''            "letter-spacing" => {
                style.letter_spacing = resolve_px(value, style.font_size).unwrap_or(0.0);
            }
            "line-height" => {''',
    ),
    (
        "            uppercase: self.uppercase,",
        "            uppercase: self.uppercase,\n            letter_spacing: self.letter_spacing,",
    ),
])

patch(Path("src/text.rs"), [
    (
        "    pub background: Option<tiny_skia::Color>,",
        "    pub background: Option<tiny_skia::Color>,\n    /// Extra space between glyphs, as `letter-spacing` asks.\n    pub letter_spacing: f32,",
    ),
    (
        "    background: None,",
        "    background: None,\n    letter_spacing: 0.0,",
    ),
    (
        "        let mut attrs = Attrs::new().weight(cosmic_text::Weight(style.weight));",
        "        let mut attrs = Attrs::new().weight(cosmic_text::Weight(style.weight));\n        if style.letter_spacing.abs() > 0.01 {\n            attrs = attrs.letter_spacing(style.letter_spacing);\n        }",
    ),
])

print("letter-spacing")
