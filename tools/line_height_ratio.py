# A unitless line-height is a ratio: it multiplies the element's own font size, which is
# only final after the cascade. It was being resolved against the 13px default.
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
        "    pub line_height: f32,",
        "    pub line_height: f32,\n    /// When `line-height` is a unitless number it is a ratio of the font size, and can\n    /// only be applied once the font size is final.\n    pub line_height_ratio: Option<f32>,",
    ),
    (
        "            line_height: 16.0,",
        "            line_height: 16.0,\n            line_height_ratio: None,",
    ),
    (
        '''            "line-height" => {
                style.line_height = if let Some(number) = value.parse::<f32>().ok() {
                    (style.font_size * number).round()
                } else {
                    px(value).unwrap_or(style.line_height)
                };
                style.has_line_height = true;
            }''',
        '''            "line-height" => {
                if let Ok(number) = value.trim().parse::<f32>() {
                    // A bare number is a ratio of the element's font size.
                    style.line_height_ratio = Some(number);
                    style.line_height = (style.font_size * number).round();
                } else {
                    style.line_height = px(value).unwrap_or(style.line_height);
                }
                style.has_line_height = true;
            }''',
    ),
])

text = Path("src/style.rs").read_text(encoding="utf-8")
text = text.replace(
    "        if from.has_line_height {",
    "        if let Some(ratio) = from.line_height_ratio {\n            self.line_height_ratio = Some(ratio);\n        }\n        if from.has_line_height {",
    1,
)
Path("src/style.rs").write_text(text, encoding="utf-8")

# resolve the ratio once the font size is final
layout = Path("src/layout.rs")
source = layout.read_text(encoding="utf-8")
anchor = "    effective.inherit_vars_from(parent_style);\n    effective.inherit_text_from(parent_style);"
if anchor not in source:
    raise SystemExit("NO ENCONTRADO: herencia en layout")
source = source.replace(
    anchor,
    anchor + """

    if let Some(ratio) = effective.line_height_ratio {
        effective.line_height = (effective.font_size * ratio).round().max(1.0);
    }""",
    1,
)
layout.write_text(source, encoding="utf-8")
print("line-height como ratio")
