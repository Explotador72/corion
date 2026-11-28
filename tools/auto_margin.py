# auto margins, and the logical shorthands (margin-inline, padding-block...).
# `.wrap { margin-inline: auto }` is what centres the whole page in Chromium.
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
        "    pub margin: [f32; 4],",
        "    pub margin: [f32; 4],\n    /// Sides whose margin is `auto`, which is how a block centres itself.\n    pub margin_auto: [bool; 4],",
    ),
    (
        "            margin: [0.0; 4],",
        "            margin: [0.0; 4],\n            margin_auto: [false; 4],",
    ),
])

text = Path("src/style.rs").read_text(encoding="utf-8")

# margin shorthand understands auto
old_margin = '"margin" => { style.margin = box_sides(value); style.has_margin = true; }'
new_margin = '''"margin" => {
                style.margin = box_sides(value);
                let parts: Vec<&str> = value.split_whitespace().collect();
                let auto = |part: Option<&&str>| part.map(|part| part.trim() == "auto").unwrap_or(false);
                style.margin_auto = match parts.len() {
                    1 => [auto(parts.first()); 4],
                    2 => [auto(parts.first()), auto(parts.get(1)), auto(parts.first()), auto(parts.get(1))],
                    3 => [auto(parts.first()), auto(parts.get(1)), auto(parts.get(2)), auto(parts.get(1))],
                    4 => [auto(parts.first()), auto(parts.get(1)), auto(parts.get(2)), auto(parts.get(3))],
                    _ => [false; 4],
                };
                style.has_margin = true;
            }
            "margin-inline" => {
                let parts: Vec<&str> = value.split_whitespace().collect();
                let first = parts.first().copied().unwrap_or("0");
                let second = parts.get(1).copied().unwrap_or(first);
                style.margin_auto[1] = first.trim() == "auto";
                style.margin_auto[3] = second.trim() == "auto";
                if first.trim() != "auto" {
                    style.margin[1] = resolve_px(first, style.font_size).unwrap_or(0.0);
                }
                if second.trim() != "auto" {
                    style.margin[3] = resolve_px(second, style.font_size).unwrap_or(0.0);
                }
                style.has_margin = true;
            }
            "margin-block" => {
                let parts: Vec<&str> = value.split_whitespace().collect();
                let first = parts.first().copied().unwrap_or("0");
                let second = parts.get(1).copied().unwrap_or(first);
                if first.trim() != "auto" {
                    style.margin[0] = resolve_px(first, style.font_size).unwrap_or(0.0);
                }
                if second.trim() != "auto" {
                    style.margin[2] = resolve_px(second, style.font_size).unwrap_or(0.0);
                }
                style.has_margin = true;
            }
            "margin-left" | "margin-right" | "margin-top" | "margin-bottom" => {
                let side = match name.as_str() {
                    "margin-top" => 0,
                    "margin-right" => 1,
                    "margin-bottom" => 2,
                    _ => 3,
                };
                if value.trim() == "auto" {
                    style.margin_auto[side] = true;
                } else {
                    style.margin[side] = resolve_px(value, style.font_size).unwrap_or(0.0);
                }
                style.has_margin = true;
            }
            "padding-inline" => {
                let parts: Vec<&str> = value.split_whitespace().collect();
                let first = parts.first().copied().unwrap_or("0");
                let second = parts.get(1).copied().unwrap_or(first);
                style.padding[1] = resolve_px(first, style.font_size).unwrap_or(0.0);
                style.padding[3] = resolve_px(second, style.font_size).unwrap_or(0.0);
                style.has_padding = true;
            }
            "padding-block" => {
                let parts: Vec<&str> = value.split_whitespace().collect();
                let first = parts.first().copied().unwrap_or("0");
                let second = parts.get(1).copied().unwrap_or(first);
                style.padding[0] = resolve_px(first, style.font_size).unwrap_or(0.0);
                style.padding[2] = resolve_px(second, style.font_size).unwrap_or(0.0);
                style.has_padding = true;
            }'''
if old_margin in text:
    text = text.replace(old_margin, new_margin, 1)
else:
    print("NO ENCONTRADO: margin shorthand")

# the cascade keeps the flag
if "if from.margin_auto.iter().any(|side| *side) {" not in text:
    text = text.replace(
        "        if from.has_margin {",
        "        if from.margin_auto.iter().any(|side| *side) {\n            for side in 0..4 {\n                if from.margin_auto[side] {\n                    self.margin_auto[side] = true;\n                }\n            }\n        }\n        if from.has_margin {",
        1,
    )

Path("src/style.rs").write_text(text, encoding="utf-8")

patch(Path("src/layout.rs"), [
    (
        """    let margins = |values: [f32; 4]| Rect {
        top: LengthPercentageAuto::length(values[0]),
        right: LengthPercentageAuto::length(values[1]),
        bottom: LengthPercentageAuto::length(values[2]),
        left: LengthPercentageAuto::length(values[3]),
    };""",
        """    let margins = |values: [f32; 4], auto: [bool; 4]| Rect {
        top: if auto[0] {
            LengthPercentageAuto::auto()
        } else {
            LengthPercentageAuto::length(values[0])
        },
        right: if auto[1] {
            LengthPercentageAuto::auto()
        } else {
            LengthPercentageAuto::length(values[1])
        },
        bottom: if auto[2] {
            LengthPercentageAuto::auto()
        } else {
            LengthPercentageAuto::length(values[2])
        },
        left: if auto[3] {
            LengthPercentageAuto::auto()
        } else {
            LengthPercentageAuto::length(values[3])
        },
    };""",
    ),
    (
        "        margin: margins(style.margin),",
        "        margin: margins(style.margin, style.margin_auto),",
    ),
])

print("margenes automaticos")
