# `text-shadow: 0 0 18px rgba(224,180,92,.35)` is the warm halo the masthead's title has
# and the engine does not: the glyphs land on the capture's pixels with no glow around them.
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
        "    pub letter_spacing: f32,",
        "    pub letter_spacing: f32,\n    /// `text-shadow`: (x, y, blur, colour).\n    pub text_shadow: Option<(f32, f32, f32, Color)>,",
    ),
    (
        "            letter_spacing: 0.0,",
        "            letter_spacing: 0.0,\n            text_shadow: None,",
    ),
    (
        '''            "font-style" => {''',
        '''            "text-shadow" => {
                // `x y blur colour`, and `none` for off. A list keeps its first one.
                let first = value.split(',').next().unwrap_or(value).trim();
                if !first.eq_ignore_ascii_case("none") {
                    let mut numbers = Vec::new();
                    let mut colour = None;
                    for piece in first.split_whitespace() {
                        if let Some(found) = color_of(piece) {
                            colour = Some(found);
                        } else if let Some(number) = px(piece) {
                            numbers.push(number);
                        } else if piece != "0" {
                            if let Ok(number) = piece.parse::<f32>() {
                                numbers.push(number);
                            }
                        } else {
                            numbers.push(0.0);
                        }
                    }
                    if numbers.len() >= 2 {
                        style.text_shadow = Some((
                            numbers[0],
                            numbers[1],
                            *numbers.get(2).unwrap_or(&0.0),
                            colour.unwrap_or(Color::from_rgba8(0, 0, 0, 128)),
                        ));
                    }
                }
            }
            "font-style" => {''',
    ),
    (
        "            letter_spacing: self.letter_spacing,",
        "            letter_spacing: self.letter_spacing,\n            shadow: self.shadow,",
    ),
])

# TextStyle carries it
patch(Path("src/text.rs"), [
    (
        "    pub letter_spacing: f32,",
        "    pub letter_spacing: f32,\n    /// A shadow drawn under the glyphs: (x, y, blur, colour).\n    pub shadow: Option<(f32, f32, f32, tiny_skia::Color)>,",
    ),
    (
        "            letter_spacing: 0.0,",
        "            letter_spacing: 0.0,\n            shadow: None,",
    ),
])
print("text-shadow en el estilo")
