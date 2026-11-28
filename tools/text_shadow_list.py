# `text-shadow` is a list: the masthead's title has a black offset copy *and* a gold glow,
# and keeping only the first one left the glow out.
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
        "    /// `text-shadow`: (x, y, blur, colour).\n    pub text_shadow: Option<(f32, f32, f32, Color)>,",
        "    /// `text-shadow`, one entry per layer: (x, y, blur, colour).\n    pub text_shadow: Vec<(f32, f32, f32, Color)>,",
    ),
    (
        "            text_shadow: None,",
        "            text_shadow: Vec::new(),",
    ),
    (
        """                if !first.eq_ignore_ascii_case("none") {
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
                }""",
        """                for layer in shadow_layers(value) {
                    let mut numbers = Vec::new();
                    let mut colour = None;
                    for piece in layer.split_whitespace() {
                        if let Some(found) = color_of(piece) {
                            colour = Some(found);
                        } else if let Ok(number) = piece.trim_end_matches("px").parse::<f32>() {
                            numbers.push(number);
                        }
                    }
                    if numbers.len() >= 2 {
                        style.text_shadow.push((
                            numbers[0],
                            numbers[1],
                            *numbers.get(2).unwrap_or(&0.0),
                            colour.unwrap_or(Color::from_rgba8(0, 0, 0, 128)),
                        ));
                    }
                }""",
    ),
    (
        "            shadow: self.text_shadow,",
        "            shadows: self.text_shadow.clone(),",
    ),
])

# the splitter, aware of the commas inside a colour
text = Path("src/style.rs").read_text(encoding="utf-8")
helper = '''
/// A shadow list, split only on the commas that sit outside a colour.
fn shadow_layers(value: &str) -> Vec<String> {
    let mut layers = Vec::new();
    let mut depth = 0i32;
    let mut current = String::new();
    for character in value.chars() {
        match character {
            '(' => {
                depth += 1;
                current.push(character);
            }
            ')' => {
                depth -= 1;
                current.push(character);
            }
            ',' if depth == 0 => layers.push(std::mem::take(&mut current)),
            _ => current.push(character),
        }
    }
    if !current.trim().is_empty() {
        layers.push(current);
    }
    layers
        .into_iter()
        .filter(|layer| !layer.trim().eq_ignore_ascii_case("none"))
        .collect()
}

'''
if "fn shadow_layers" not in text:
    text = text.replace("fn align_of(value: &str, fallback: Align) -> Align {", helper + "fn align_of(value: &str, fallback: Align) -> Align {", 1)
    Path("src/style.rs").write_text(text, encoding="utf-8")

# the text side: a list, and each one painted
patch(Path("src/text.rs"), [
    (
        "    /// A shadow drawn under the glyphs: (x, y, blur, colour).\n    pub shadow: Option<(f32, f32, f32, tiny_skia::Color)>,",
        "    /// Shadows drawn under the glyphs, one per layer.\n    pub shadows: Vec<(f32, f32, f32, tiny_skia::Color)>,",
    ),
    (
        "            shadow: None,",
        "            shadows: Vec::new(),",
    ),
    (
        """        if let Some((dx, dy, blur, colour)) = style.shadow {
            self.draw_shadow(pixmap, text, style, x, y, max_width, clip, (dx, dy, blur, colour));
        }""",
        """        for shadow in style.shadows.clone() {
            self.draw_shadow(pixmap, text, style, x, y, max_width, clip, shadow);
        }""",
    ),
    (
        "        shadow_style.shadow = None;",
        "        shadow_style.shadows.clear();",
    ),
])
print("lista de sombras")
