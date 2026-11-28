# Paint linear-gradient backgrounds: the parchment cards are a 160deg gradient, and
# only their first stop was reaching the canvas.
from pathlib import Path

path = Path("src/paint.rs")
text = path.read_text(encoding="utf-8")

old = """            let path = match &style.clip_polygon {"""
new = """            // A linear gradient runs along its angle across the box.
            if let Some(stops) = &style.background_gradient {
                let angle = style.gradient_angle.unwrap_or(180.0);
                let radians = angle.to_radians();
                let (sin, cos) = radians.sin_cos();
                let centre_x = node.x + node.width / 2.0;
                let centre_y = node.y + node.height / 2.0;
                let half = node.width.max(node.height) / 2.0;
                let from = tiny_skia::Point::from_xy(centre_x - sin * half, centre_y - cos * half);
                let to = tiny_skia::Point::from_xy(centre_x + sin * half, centre_y + cos * half);
                if let Some(shader) = tiny_skia::LinearGradient::new(
                    from,
                    to,
                    stops
                        .iter()
                        .map(|(offset, colour)| tiny_skia::GradientStop::new(*offset, *colour))
                        .collect(),
                    tiny_skia::SpreadMode::Pad,
                    Transform::identity(),
                ) {
                    paint.shader = shader;
                }
            }
            let path = match &style.clip_polygon {"""
if old not in text:
    print("NO ENCONTRADO: background path")
else:
    text = text.replace(old, new, 1)
path.write_text(text, encoding="utf-8")

# the style keeps the angle of the last linear gradient
style = Path("src/style.rs")
source = style.read_text(encoding="utf-8")
source = source.replace(
    "    pub background_gradient: Option<Vec<(f32, tiny_skia::Color)>>,",
    "    pub background_gradient: Option<Vec<(f32, tiny_skia::Color)>>,\n    /// Angle of that gradient, in CSS degrees.\n    pub gradient_angle: Option<f32>,",
    1,
)
source = source.replace(
    "            background_gradient: None,",
    "            background_gradient: None,\n            gradient_angle: None,",
    1,
)
source = source.replace(
    """                if let Some(stops) = gradient_stops(value) {
                    if let Some(first) = stops.first() {
                        style.background = first.1;
                    }
                    style.background_gradient = Some(stops);
                    style.has_background = true;""",
    """                if let Some(stops) = gradient_stops(value) {
                    if let Some(first) = stops.first() {
                        style.background = first.1;
                    }
                    style.background_gradient = Some(stops);
                    style.gradient_angle = gradient_angle(value);
                    style.has_background = true;""",
    1,
)

helper = '''
/// The angle of a `linear-gradient(<angle>, ...)`: CSS degrees, 180 by default.
fn gradient_angle(value: &str) -> Option<f32> {
    let inner = value.trim();
    let start = inner.find("linear-gradient(")? + "linear-gradient(".len();
    let first = inner[start..].split(',').next()?.trim();
    if let Some(number) = first.strip_suffix("deg") {
        return number.trim().parse::<f32>().ok();
    }
    Some(match first {
        "to top" => 0.0,
        "to right" => 90.0,
        "to bottom" => 180.0,
        "to left" => 270.0,
        _ => 180.0,
    })
}
'''
if "fn gradient_angle" not in source:
    source = source.replace("fn gradient_stops(", helper + "\nfn gradient_stops(", 1)
style.write_text(source, encoding="utf-8")
print("degradado lineal")
