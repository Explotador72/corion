# `radial-gradient(circle at 20% 30%, ...)`: the position is part of the layer.
from pathlib import Path

style = Path("src/style.rs")
text = style.read_text(encoding="utf-8")

text = text.replace(
    """    Radial {
        stops: Vec<(f32, tiny_skia::Color)>,
    },""",
    """    Radial {
        /// Centre as fractions of the box, (0.5, 0.5) by default.
        centre: (f32, f32),
        stops: Vec<(f32, tiny_skia::Color)>,
    },""",
    1,
)

text = text.replace(
    """        if layer.contains("radial-gradient") {
            if let Some(stops) = gradient_stops(layer) {
                out.push(BackgroundLayer::Radial { stops });
            }
        }""",
    """        if layer.contains("radial-gradient") {
            if let Some(stops) = gradient_stops(layer) {
                out.push(BackgroundLayer::Radial {
                    centre: radial_centre(layer),
                    stops,
                });
            }
        }""",
    1,
)

helper = '''
/// The `at 20% 30%` of a radial gradient, as fractions. Defaults to the middle.
fn radial_centre(value: &str) -> (f32, f32) {
    let Some(rest) = value.split(" at ").nth(1) else {
        return (0.5, 0.5);
    };
    let mut fractions = rest
        .split(|c: char| c == ',' || c == ')')
        .next()
        .unwrap_or("")
        .split_whitespace()
        .filter_map(|part| {
            part.trim_end_matches('%').parse::<f32>().ok().map(|number| number / 100.0)
        });
    let x = fractions.next().unwrap_or(0.5);
    let y = fractions.next().unwrap_or(0.5);
    (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0))
}
'''
if "fn radial_centre" not in text:
    text = text.replace("fn gradient_stops(", helper + "\nfn gradient_stops(", 1)

style.write_text(text, encoding="utf-8")

paint = Path("src/paint.rs")
source = paint.read_text(encoding="utf-8")
source = source.replace(
    """                        crate::style::BackgroundLayer::Radial { stops } => {
                            let centre = tiny_skia::Point::from_xy(
                                node.width / 2.0,
                                node.height / 2.0,
                            );""",
    """                        crate::style::BackgroundLayer::Radial { centre, stops } => {
                            let centre = tiny_skia::Point::from_xy(
                                node.width * centre.0,
                                node.height * centre.1,
                            );""",
    1,
)
paint.write_text(source, encoding="utf-8")
print("centro del radial")
