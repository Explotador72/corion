# A single radial was painted twice: once through the flat `radial_gradient` path and once
# as a layer of the stack. And a layer's circle has to be sized by its farthest corner.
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
        """                if !parsed_layers.is_empty() {
                    style.background_layers = parsed_layers;
                }""",
        """                if !parsed_layers.is_empty() {
                    style.background_layers = parsed_layers;
                    // The stack carries every gradient of the declaration: painting the
                    // flat paths as well would draw the same gradient twice.
                    if let Some(colour) = value
                        .rsplit(',')
                        .next()
                        .and_then(|last| color_of(last.trim()))
                    {
                        style.background = colour;
                    }
                    style.has_background = true;
                    continue;
                }""",
    ),
])

paint = Path("src/paint.rs")
text = paint.read_text(encoding="utf-8")
old = """                        match tiny_skia::RadialGradient::new(
                            middle,
                            middle,
                            radius,"""
new = """                        // CSS sizes a circle by its farthest corner from the centre.
                        let centre_x = node.width * centre.0;
                        let centre_y = node.height * centre.1;
                        let farthest = [
                            (0.0, 0.0),
                            (node.width, 0.0),
                            (0.0, node.height),
                            (node.width, node.height),
                        ]
                        .iter()
                        .map(|(x, y)| ((x - centre_x).powi(2) + (y - centre_y).powi(2)).sqrt())
                        .fold(1.0_f32, f32::max);
                        let _ = radius;
                        match tiny_skia::RadialGradient::new(
                            middle,
                            middle,
                            farthest,"""
if old in text:
    paint.write_text(text.replace(old, new, 1), encoding="utf-8")
    print("radio por esquina lejana")
else:
    print("NO ENCONTRADO: shader radial")
