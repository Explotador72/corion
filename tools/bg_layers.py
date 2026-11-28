# Layered backgrounds: `background: radial(...) , radial(...)` paints several layers,
# which is how the body's vignette and the cards' texture are written.
from pathlib import Path

# ── style: a list of layers ────────────────────────────────────────────────────
path = Path("src/style.rs")
text = path.read_text(encoding="utf-8")

text = text.replace(
    "    pub radial_gradient: Option<Vec<(f32, tiny_skia::Color)>>,",
    "    pub radial_gradient: Option<Vec<(f32, tiny_skia::Color)>>,\n    /// The background as a stack of layers, painted bottom first.\n    pub background_layers: Vec<BackgroundLayer>,",
    1,
)
text = text.replace(
    "            radial_gradient: None,",
    "            radial_gradient: None,\n            background_layers: Vec::new(),",
    1,
)

layer_enum = '''
/// One layer of a `background` declaration.
#[derive(Debug, Clone)]
pub enum BackgroundLayer {
    Linear {
        angle: f32,
        stops: Vec<(f32, tiny_skia::Color)>,
    },
    Radial {
        stops: Vec<(f32, tiny_skia::Color)>,
    },
}

'''
if "pub enum BackgroundLayer" not in text:
    text = text.replace("pub struct Style {", layer_enum + "pub struct Style {", 1)

# parse the layers in the background arm
old_arm = """                if value.contains("radial-gradient") && layers == 1 {"""
new_arm = """                // Every layer of the declaration, bottom last.
                let parsed_layers = background_layers_of(value);
                if !parsed_layers.is_empty() {
                    style.background_layers = parsed_layers;
                }
                if value.contains("radial-gradient") && layers == 1 {"""
if old_arm in text:
    text = text.replace(old_arm, new_arm, 1)
else:
    print("NO ENCONTRADO: rama radial")

helper = '''
/// Split a `background` value into its layers and classify each one.
fn background_layers_of(value: &str) -> Vec<BackgroundLayer> {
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
            ',' if depth == 0 => {
                layers.push(std::mem::take(&mut current));
            }
            _ => current.push(character),
        }
    }
    if !current.trim().is_empty() {
        layers.push(current);
    }

    let mut out = Vec::new();
    for layer in layers {
        let layer = layer.trim();
        if layer.contains("radial-gradient") {
            if let Some(stops) = gradient_stops(layer) {
                out.push(BackgroundLayer::Radial { stops });
            }
        } else if layer.contains("linear-gradient") && !layer.contains("repeating") {
            if let Some(stops) = gradient_stops(layer) {
                out.push(BackgroundLayer::Linear {
                    angle: gradient_angle(layer).unwrap_or(180.0),
                    stops,
                });
            }
        }
    }
    out
}
'''
if "fn background_layers_of" not in text:
    text = text.replace("fn gradient_stops(", helper + "\nfn gradient_stops(", 1)

# the cascade keeps the layers
text = text.replace(
    "        if let Some(shadow) = from.inset_shadow {",
    "        if !from.background_layers.is_empty() {\n            self.background_layers = from.background_layers.clone();\n        }\n        if let Some(shadow) = from.inset_shadow {",
    1,
)

path.write_text(text, encoding="utf-8")

# ── paint: fill each layer, bottom first ───────────────────────────────────────
paint = Path("src/paint.rs")
source = paint.read_text(encoding="utf-8")
anchor = "        if let Some((blur, colour)) = style.inset_shadow {"
layers_paint = '''        if !style.background_layers.is_empty() && node.width > 0.0 && node.height > 0.0 {
            let path = rounded_rect(
                node.x,
                node.y,
                node.width,
                node.height,
                radius_of(style, node.width, node.height),
            );
            // CSS paints the first layer on top: walk the list backwards.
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
                        if let Some(shader) = tiny_skia::LinearGradient::new(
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
                            paint.shader = shader;
                        } else {
                            continue;
                        }
                    }
                    crate::style::BackgroundLayer::Radial { stops } => {
                        let centre = tiny_skia::Point::from_xy(
                            node.x + node.width / 2.0,
                            node.y + node.height / 2.0,
                        );
                        if let Some(shader) = tiny_skia::RadialGradient::new(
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
                            paint.shader = shader;
                        } else {
                            continue;
                        }
                    }
                }
                pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
            }
        }

'''
if anchor in source and "background_layers" not in source:
    source = source.replace(anchor, layers_paint + anchor, 1)
    paint.write_text(source, encoding="utf-8")
else:
    print("NO ENCONTRADO: ancla de pintado")

print("capas de fondo")
