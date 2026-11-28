# An `em` margin is measured against the element's final font size, not against whatever
# happened to be applied before it: `h2 { margin: 0 0 .4em; font-size: 29px }` has to
# give 11.6px, and it was giving 5.2px because the margin came first in the rule.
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
        "    pub margin: [f32; 4],\n    /// The `em` part of each side, resolved once the font size is final.\n    pub margin_em: [f32; 4],\n    pub padding_em: [f32; 4],",
    ),
    (
        "            margin: [0.0; 4],",
        "            margin: [0.0; 4],\n            margin_em: [0.0; 4],\n            padding_em: [0.0; 4],",
    ),
    (
        '"padding" => { style.padding = box_sides(value, style.font_size); style.has_padding = true; }',
        '''"padding" => {
                style.padding = box_sides(value, style.font_size);
                style.padding_em = sides_em(value);
                style.has_padding = true;
            }''',
    ),
    (
        "                style.margin = box_sides(value, style.font_size);\n                style.has_margin = true;",
        "                style.margin = box_sides(value, style.font_size);\n                style.margin_em = sides_em(value);\n                style.has_margin = true;",
    ),
])

# a helper that returns the em multipliers of a shorthand
text = Path("src/style.rs").read_text(encoding="utf-8")
helper = '''
/// The `em` multiplier of each side of a shorthand, 0 for the pixel terms.
fn sides_em(value: &str) -> [f32; 4] {
    let parts: Vec<f32> = value
        .split_whitespace()
        .map(|term| {
            if term.ends_with("em") && !term.ends_with("rem") {
                term.trim_end_matches("em")
                    .trim()
                    .parse::<f32>()
                    .unwrap_or(0.0)
            } else {
                0.0
            }
        })
        .collect();
    match parts.len() {
        1 => [parts[0]; 4],
        2 => [parts[0], parts[1], parts[0], parts[1]],
        3 => [parts[0], parts[1], parts[2], parts[1]],
        4 => [parts[0], parts[1], parts[2], parts[3]],
        _ => [0.0; 4],
    }
}

'''
if "fn sides_em" not in text:
    text = text.replace("/// `padding: 8px` fills all four sides", helper + "/// `padding: 8px` fills all four sides", 1)
    Path("src/style.rs").write_text(text, encoding="utf-8")

# resolve them once the font size is settled
layout = Path("src/layout.rs")
source = layout.read_text(encoding="utf-8")
anchor = """    if let Some(ratio) = effective.line_height_ratio {
        effective.line_height = (effective.font_size * ratio).round().max(1.0);
    }"""
if anchor not in source:
    raise SystemExit("NO ENCONTRADO: altura de linea en layout")
source = source.replace(
    anchor,
    anchor
    + """

    // The `em` part of a margin or a padding belongs to the final font size.
    for side in 0..4 {
        if effective.margin_em[side] != 0.0 {
            effective.margin[side] = effective.margin_em[side] * effective.font_size;
        }
        if effective.padding_em[side] != 0.0 {
            effective.padding[side] = effective.padding_em[side] * effective.font_size;
        }
    }""",
    1,
)
layout.write_text(source, encoding="utf-8")
print("em resuelto al final")
