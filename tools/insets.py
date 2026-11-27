# Insets carry a length, not a number of pixels: `left: 46%` has to place the box.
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
    ("    pub inset: [Option<f32>; 4],", "    pub inset: [Option<Length>; 4],"),
    (
        "            inset: [None; 4],",
        "            inset: [None; 4],",
    ),
    (
        '''            "top" => style.inset[0] = px(value),
            "right" => style.inset[1] = px(value),
            "bottom" => style.inset[2] = px(value),
            "left" => style.inset[3] = px(value),''',
        '''            "top" => style.inset[0] = Some(length(value)),
            "right" => style.inset[1] = Some(length(value)),
            "bottom" => style.inset[2] = Some(length(value)),
            "left" => style.inset[3] = Some(length(value)),''',
    ),
])

# the shorthand also stores lengths now
text = Path("src/style.rs").read_text(encoding="utf-8")
start = text.find('            "inset" => {')
end = text.find('            "top" =>', start)
if start > 0 and end > start:
    block = '''            "inset" => {
                let values: Vec<Length> = value
                    .split_whitespace()
                    .map(|part| length(part))
                    .collect();
                match values.len() {
                    1 => style.inset = [Some(values[0]); 4],
                    2 => style.inset = [Some(values[0]), Some(values[1]), Some(values[0]), Some(values[1])],
                    3 => style.inset = [Some(values[0]), Some(values[1]), Some(values[2]), Some(values[1])],
                    4 => {
                        style.inset = [
                            Some(values[0]),
                            Some(values[1]),
                            Some(values[2]),
                            Some(values[3]),
                        ]
                    }
                    _ => {}
                }
            }
'''
    text = text[:start] + block + text[end:]
    Path("src/style.rs").write_text(text, encoding="utf-8")

patch(Path("src/layout.rs"), [
    (
        """fn inset(value: Option<f32>) -> LengthPercentageAuto {""",
        """fn inset(value: Option<Length>) -> LengthPercentageAuto {""",
    ),
])

# the body of inset() must translate a Length
text = Path("src/layout.rs").read_text(encoding="utf-8")
start = text.find("fn inset(value: Option<Length>) -> LengthPercentageAuto {")
if start >= 0:
    end = text.find("\n}", start) + 2
    body = '''fn inset(value: Option<Length>) -> LengthPercentageAuto {
    match value {
        None | Some(Length::Auto) => LengthPercentageAuto::auto(),
        Some(Length::Px(pixels)) => LengthPercentageAuto::length(pixels),
        Some(Length::Percent(percent)) => LengthPercentageAuto::percent(percent / 100.0),
        Some(other) => {
            let viewport = VIEWPORT.with(|cell| cell.get());
            LengthPercentageAuto::length(length_px(other, viewport.0))
        }
    }
}
'''
    text = text[:start] + body + text[end:]
    Path("src/layout.rs").write_text(text, encoding="utf-8")

print("insets con longitud")
