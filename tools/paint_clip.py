# Paint the background through the clip polygon, and use a radial shader when the
# declaration was radial-gradient.
from pathlib import Path

path = Path("src/paint.rs")
text = path.read_text(encoding="utf-8")

old = """        if style.background.alpha() > 0.0 && node.width > 0.0 && node.height > 0.0 {
            let mut paint = Paint::default();
            paint.set_color(style.background);
            paint.anti_alias = true;
            let path = rounded_rect(node.x, node.y, node.width, node.height, radius_of(style, node.width, node.height));
            pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
        }"""
new = """        if style.background.alpha() > 0.0 && node.width > 0.0 && node.height > 0.0 {
            let mut paint = Paint::default();
            paint.set_color(style.background);
            paint.anti_alias = true;
            // A radial gradient is a disc of colour centred in the box.
            if let Some(stops) = &style.radial_gradient {
                if let (Some(first), Some(last)) = (stops.first(), stops.last()) {
                    let centre = tiny_skia::Point::from_xy(
                        node.x + node.width / 2.0,
                        node.y + node.height / 2.0,
                    );
                    if let Some(shader) = tiny_skia::RadialGradient::new(
                        centre,
                        centre,
                        node.width.min(node.height) / 1.4,
                        stops.iter().map(|(_, colour)| *colour).collect(),
                        stops.iter().map(|(offset, _)| *offset).collect(),
                        tiny_skia::SpreadMode::Pad,
                        Transform::identity(),
                    ) {
                        let _ = (first, last);
                        paint.shader = shader;
                    }
                }
            }
            let path = match &style.clip_polygon {
                Some(points) => polygon_path(node.x, node.y, node.width, node.height, points),
                None => rounded_rect(node.x, node.y, node.width, node.height, radius_of(style, node.width, node.height)),
            };
            pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
        }"""
if old not in text:
    print("NO ENCONTRADO: background")
else:
    text = text.replace(old, new, 1)

helper = '''
/// A clip-path polygon in box coordinates.
fn polygon_path(
    x: f32,
    y: f32,
    width: f32,
    height: f32,
    points: &[(f32, f32)],
) -> tiny_skia::Path {
    let mut builder = tiny_skia::PathBuilder::new();
    for (index, (fx, fy)) in points.iter().enumerate() {
        let px = x + fx * width;
        let py = y + fy * height;
        if index == 0 {
            builder.move_to(px, py);
        } else {
            builder.line_to(px, py);
        }
    }
    builder.close();
    builder
        .finish()
        .unwrap_or_else(|| rounded_rect(x, y, width, height, 0.0))
}

'''
if "fn polygon_path" not in text:
    text = text.replace("#[derive(Debug, Clone)]\npub struct Box {", helper + "#[derive(Debug, Clone)]\npub struct Box {", 1)
    if "fn polygon_path" not in text:
        text = text.replace("pub fn paint(", helper + "pub fn paint(", 1)

path.write_text(text, encoding="utf-8")
print("fondo con poligono y radial")
