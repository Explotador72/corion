# Real layer compositing: each `background` layer is painted into an offscreen pixmap
# and the result is blended over the box, so the two transparent vignettes of the page
# add their light instead of replacing it.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:70]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


# `transparent` has to be a colour for the stops to fade.
patch(Path("src/style.rs"), [
    (
        "fn color_of(value: &str) -> Option<Color> {\n    let value = value.trim();",
        "fn color_of(value: &str) -> Option<Color> {\n    let value = value.trim();\n    if value.eq_ignore_ascii_case(\"transparent\") {\n        return Some(Color::from_rgba8(0, 0, 0, 0));\n    }",
    ),
])

paint = Path("src/paint.rs")
text = paint.read_text(encoding="utf-8")

anchor = "        if let Some((blur, colour)) = style.inset_shadow {"
block = '''        if !style.background_layers.is_empty() && node.width > 0.0 && node.height > 0.0 {
            let width = node.width.ceil().max(1.0) as u32;
            let height = node.height.ceil().max(1.0) as u32;
            if let Some(mut layer_pixmap) = Pixmap::new(width, height) {
                let local = rounded_rect(0.0, 0.0, node.width, node.height, radius_of(style, node.width, node.height));
                for layer in style.background_layers.iter().rev() {
                    let mut paint = Paint::default();
                    paint.anti_alias = true;
                    match layer {
                        crate::style::BackgroundLayer::Linear { angle, stops } => {
                            let radians = angle.to_radians();
                            let (sin, cos) = radians.sin_cos();
                            let half = node.width.max(node.height) / 2.0;
                            let from = tiny_skia::Point::from_xy(
                                node.width / 2.0 - sin * half,
                                node.height / 2.0 + cos * half,
                            );
                            let to = tiny_skia::Point::from_xy(
                                node.width / 2.0 + sin * half,
                                node.height / 2.0 - cos * half,
                            );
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
                                node.width / 2.0,
                                node.height / 2.0,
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
                    layer_pixmap.fill_path(
                        &local,
                        &paint,
                        FillRule::Winding,
                        Transform::identity(),
                        None,
                    );
                }
                pixmap.draw_pixmap(
                    node.x as i32,
                    node.y as i32,
                    layer_pixmap.as_ref(),
                    &tiny_skia::PixmapPaint::default(),
                    Transform::identity(),
                    None,
                );
            }
        }

'''
if anchor in text and "background_layers" not in text:
    text = text.replace(anchor, block + anchor, 1)
    paint.write_text(text, encoding="utf-8")
    print("composicion por capas")
else:
    print("ya presente o ancla ausente")
