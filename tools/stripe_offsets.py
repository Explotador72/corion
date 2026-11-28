# A repeating gradient's bands are at the offsets it declares (`0 3px` / `3px 6px`), and the
# stripe parser was keeping only the colours and spreading them evenly: a 3/3 pattern came
# out 2/4 with a ramp between them.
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
        "    pub stripes: Option<(f32, Vec<Color>, bool)>,",
        "    pub stripes: Option<(f32, Vec<(f32, Color)>, bool)>,",
    ),
    (
        "fn stripe_pattern(value: &str) -> Option<(f32, Vec<tiny_skia::Color>, bool)> {",
        "fn stripe_pattern(value: &str) -> Option<(f32, Vec<(f32, tiny_skia::Color)>, bool)> {",
    ),
    (
        "    Some((period, stops.iter().map(|(_, colour)| *colour).collect(), horizontal))",
        "    // The offsets matter: a repeating gradient alternates at the stops it declares.\n    Some((period, stops, horizontal))",
    ),
])

patch(Path("src/paint.rs"), [
    (
        """                let step = 1.0 / (colours.len().max(2) - 1) as f32;
                if let Some(shader) = tiny_skia::LinearGradient::new(
                    from,
                    to,
                    colours
                        .iter()
                        .enumerate()
                        .map(|(index, colour)| {
                            tiny_skia::GradientStop::new(index as f32 * step, *colour)
                        })
                        .collect(),""",
        """                // Each band sits where the declaration puts it, in fractions of the period.
                let scale = if *period > 0.001 { 1.0 / *period } else { 1.0 };
                if let Some(shader) = tiny_skia::LinearGradient::new(
                    from,
                    to,
                    colours
                        .iter()
                        .map(|(offset, colour)| {
                            tiny_skia::GradientStop::new((offset * scale).clamp(0.0, 1.0), *colour)
                        })
                        .collect(),""",
    ),
])
print("bandas en su desplazamiento")
