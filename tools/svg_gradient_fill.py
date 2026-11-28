# A shape filled with `url(#bone)` takes the gradient, not its first stop: the skull's
# shading is a vertical cream-to-tan ramp.
from pathlib import Path

path = Path("src/svg.rs")
text = path.read_text(encoding="utf-8")

# the gradient remembers its own axis, in object bounding box units
old_struct = """struct Gradient {
    /// Stops as (offset, colour).
    stops: Vec<(f32, Color)>,
}"""
new_struct = """struct Gradient {
    /// Stops as (offset, colour).
    stops: Vec<(f32, Color)>,
    /// The gradient axis, in fractions of the shape's box.
    from: (f32, f32),
    to: (f32, f32),
}"""
if old_struct not in text:
    raise SystemExit("NO ENCONTRADO: struct Gradient")
text = text.replace(old_struct, new_struct, 1)

# collecting them: read x1/y1/x2/y2, defaulting to a left-to-right ramp
old_collect = """            stops"""
if old_collect not in text:
    raise SystemExit("NO ENCONTRADO: coleccion")
text = text.replace(
    "    let gradients = collect_gradients(node);",
    "    let gradients = collect_gradients(node);",
    1,
)

# a helper that turns a reference into a shader for one path
helper = '''
/// The shader a `url(#id)` paint resolves to for one shape, or its first stop.
fn gradient_paint(
    gradients: &HashMap<String, Gradient>,
    value: &str,
    bounds: tiny_skia::Rect,
) -> Option<(Option<tiny_skia::Shader<'static>>, Color)> {
    let Some(gradient) = gradient_ref(value).and_then(|id| gradients.get(&id)) else {
        return None;
    };
    let first = gradient.stops.first().map(|(_, colour)| *colour)?;
    if gradient.stops.len() < 2 {
        return Some((None, first));
    }
    let start = tiny_skia::Point::from_xy(
        bounds.x() + bounds.width() * gradient.from.0,
        bounds.y() + bounds.height() * gradient.from.1,
    );
    let end = tiny_skia::Point::from_xy(
        bounds.x() + bounds.width() * gradient.to.0,
        bounds.y() + bounds.height() * gradient.to.1,
    );
    let shader = tiny_skia::LinearGradient::new(
        start,
        end,
        gradient
            .stops
            .iter()
            .map(|(offset, colour)| tiny_skia::GradientStop::new(*offset, *colour))
            .collect(),
        tiny_skia::SpreadMode::Pad,
        tiny_skia::Transform::identity(),
    );
    Some((shader, first))
}

'''
if "fn gradient_paint" not in text:
    text = text.replace("fn shape<F>(", helper + "fn shape<F>(", 1)

# use it for the fill
old_fill = """            let base = match gradient_ref(&fill).and_then(|id| gradients.get(&id)) {
                Some(gradient) => gradient.stops.first().map(|(_, color)| *color),
                None => color(&fill),
            };
            if let Some(base) = base {
                let alpha = opacity * number_attr(node, "fill-opacity").unwrap_or(1.0);
                let mut paint = Paint::default();
                paint.set_color(with_opacity(base, alpha));
                paint.anti_alias = true;
                pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
            }"""
new_fill = """            let gradiente = gradient_paint(gradients, &fill, path.bounds().clone());
            let base = match &gradiente {
                Some((_, first)) => Some(*first),
                None => color(&fill),
            };
            if let Some(base) = base {
                let alpha = opacity * number_attr(node, "fill-opacity").unwrap_or(1.0);
                let mut paint = Paint::default();
                paint.set_color(with_opacity(base, alpha));
                if let Some((Some(shader), _)) = &gradiente {
                    if alpha >= 0.999 {
                        paint.shader = shader.clone();
                    }
                }
                paint.anti_alias = true;
                pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
            }"""
if old_fill not in text:
    raise SystemExit("NO ENCONTRADO: relleno")
text = text.replace(old_fill, new_fill, 1)

# and for the stroke
old_stroke = """            let color = match gradient_ref(&stroke).and_then(|id| gradients.get(&id)) {
                Some(gradient) => gradient.stops.first().map(|(_, color)| *color),
                None => color(&stroke),
            }
            .unwrap_or(Color::from_rgba8(0, 0, 0, 255));
            let mut paint = Paint::default();
            let alpha = opacity * number_attr(node, "stroke-opacity").unwrap_or(1.0);
            paint.set_color(with_opacity(color, alpha));"""
new_stroke = """            let gradiente = gradient_paint(gradients, &stroke, path.bounds().clone());
            let color = match &gradiente {
                Some((_, first)) => Some(*first),
                None => color_of_str(&stroke),
            }
            .unwrap_or(Color::from_rgba8(0, 0, 0, 255));
            let mut paint = Paint::default();
            let alpha = opacity * number_attr(node, "stroke-opacity").unwrap_or(1.0);
            paint.set_color(with_opacity(color, alpha));
            if let Some((Some(shader), _)) = &gradiente {
                if alpha >= 0.999 {
                    paint.shader = shader.clone();
                }
            }"""
if old_stroke not in text:
    print("NO ENCONTRADO: trazo")
else:
    text = text.replace(old_stroke, new_stroke, 1)
    text = text.replace("color_of_str(&stroke)", "color(&stroke)")

path.write_text(text, encoding="utf-8")
print("degradados dentro de las formas")
