# Paint the background layers straight onto the page. Blending each layer over the
# destination in order is the same math as building a buffer and blending it, and it
# avoids a pixmap per box (the body alone was 1440x5247).
from pathlib import Path

path = Path("src/paint.rs")
text = path.read_text(encoding="utf-8")

start = text.find("        let layers_enabled = std::env::var_os(\"CORION_NO_LAYERS\").is_none();")
if start < 0:
    start = text.find("        if !style.background_layers.is_empty()")
end_marker = "        if let Some((offset_y, blur, colour)) = style.drop_shadow {"
end = text.find(end_marker, start)
if start < 0 or end < 0:
    raise SystemExit("NO ENCONTRADO: bloque de capas")

block = '''        // Tiny boxes with a gradient are rare and the composite is not free.
        if !style.background_layers.is_empty() && node.width > 16.0 && node.height > 16.0 {
            let path = rounded_rect(
                node.x,
                node.y,
                node.width,
                node.height,
                radius_of(style, node.width, node.height),
            );
            let radius = node.width.max(node.height) / radius_scale();
            // CSS paints the first declared layer on top: walk the list backwards.
            for layer in style.background_layers.iter().rev() {
                let mut paint = Paint::default();
                paint.anti_alias = true;
                match layer {
                    crate::style::BackgroundLayer::Linear { angle, stops } => {
                        let radians = angle.to_radians();
                        let (sin, cos) = radians.sin_cos();
                        let half = node.width.max(node.height) / 2.0;
                        let centre_x = node.x + node.width / 2.0;
                        let centre_y = node.y + node.height / 2.0;
                        let from =
                            tiny_skia::Point::from_xy(centre_x - sin * half, centre_y + cos * half);
                        let to =
                            tiny_skia::Point::from_xy(centre_x + sin * half, centre_y - cos * half);
                        match tiny_skia::LinearGradient::new(
                            from,
                            to,
                            stops
                                .iter()
                                .map(|(offset, colour)| {
                                    tiny_skia::GradientStop::new(*offset, *colour)
                                })
                                .collect(),
                            tiny_skia::SpreadMode::Pad,
                            Transform::identity(),
                        ) {
                            Some(shader) => paint.shader = shader,
                            None => continue,
                        }
                    }
                    crate::style::BackgroundLayer::Radial { centre, stops } => {
                        let middle = tiny_skia::Point::from_xy(
                            node.x + node.width * centre.0,
                            node.y + node.height * centre.1,
                        );
                        match tiny_skia::RadialGradient::new(
                            middle,
                            middle,
                            radius,
                            stops
                                .iter()
                                .map(|(offset, colour)| {
                                    tiny_skia::GradientStop::new(*offset, *colour)
                                })
                                .collect(),
                            tiny_skia::SpreadMode::Pad,
                            Transform::identity(),
                        ) {
                            Some(shader) => paint.shader = shader,
                            None => continue,
                        }
                    }
                }
                pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }

'''
text = text[:start] + block + text[end:]
path.write_text(text, encoding="utf-8")
print("capas directas (sin pixmap)")
