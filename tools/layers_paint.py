# Paint the background layers, bottom first, now that the stops are spread correctly.
from pathlib import Path

path = Path("src/paint.rs")
text = path.read_text(encoding="utf-8")

anchor = "        if let Some((blur, colour)) = style.inset_shadow {"
block = '''        if !style.background_layers.is_empty() && node.width > 0.0 && node.height > 0.0 {
            let path = rounded_rect(
                node.x,
                node.y,
                node.width,
                node.height,
                radius_of(style, node.width, node.height),
            );
            // CSS paints the first declared layer on top, so walk the list backwards.
            for layer in style.background_layers.iter().rev() {
                let mut paint = Paint::default();
                paint.anti_alias = true;
                match layer {
                    crate::style::BackgroundLayer::Linear { angle, stops } => {
                        let radians = angle.to_radians();
                        let (sin, cos) = radians.sin_cos();
                        let centre_x = node.x + node.width / 2.0;
                        let centre_y = node.y + node.height / 2.0;
                        let half = node.width.max(node.height) / 2.0;
                        let from = tiny_skia::Point::from_xy(
                            centre_x - sin * half,
                            centre_y + cos * half,
                        );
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
                    crate::style::BackgroundLayer::Radial { stops } => {
                        let centre = tiny_skia::Point::from_xy(
                            node.x + node.width / 2.0,
                            node.y + node.height / 2.0,
                        );
                        match tiny_skia::RadialGradient::new(
                            centre,
                            centre,
                            node.width.max(node.height) / 1.4,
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
if anchor in text and "background_layers" not in text:
    text = text.replace(anchor, block + anchor, 1)
    path.write_text(text, encoding="utf-8")
    print("capas pintadas")
else:
    print("ya presente o ancla ausente")
