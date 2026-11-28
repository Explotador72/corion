# conic-gradient: the compass dial is a segmented wheel. tiny-skia has no conic shader,
# so each colour range is drawn as a wedge, repeated around the circle.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:70]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


# 1) a conic layer
patch(Path("src/style.rs"), [
    (
        """    Radial {
        /// Centre as fractions of the box, (0.5, 0.5) by default.
        centre: (f32, f32),
        stops: Vec<(f32, tiny_skia::Color)>,
    },""",
        """    Radial {
        /// Centre as fractions of the box, (0.5, 0.5) by default.
        centre: (f32, f32),
        stops: Vec<(f32, tiny_skia::Color)>,
    },
    /// A conic gradient: (start angle in degrees, stops as angles in degrees).
    Conic {
        from: f32,
        stops: Vec<(f32, tiny_skia::Color)>,
    },""",
    ),
    (
        """        if layer.contains("radial-gradient") {""",
        """        if layer.contains("conic-gradient") {
            if let Some((from, stops)) = conic_stops(layer) {
                out.push(BackgroundLayer::Conic {
                    from,
                    stops,
                });
            }
        } else if layer.contains("radial-gradient") {""",
    ),
])

text = Path("src/style.rs").read_text(encoding="utf-8")
helper = '''
/// `conic-gradient(from 0deg, #a 0 2deg, #b 2deg 90deg)` as angles in degrees.
fn conic_stops(value: &str) -> Option<(f32, Vec<(f32, tiny_skia::Color)>)> {
    let inner = value.trim();
    let start = inner.find("conic-gradient(")? + "conic-gradient(".len();
    let body = &inner[start..inner.rfind(')')?];
    let mut from = 0.0;
    let mut stops: Vec<(f32, tiny_skia::Color)> = Vec::new();
    for part in body.split(',') {
        let part = part.trim();
        if let Some(rest) = part.strip_prefix("from ") {
            from = rest
                .trim_end_matches("deg")
                .trim()
                .parse::<f32>()
                .unwrap_or(0.0);
            continue;
        }
        let pieces: Vec<&str> = part.split_whitespace().collect();
        let Some(colour) = pieces.first().and_then(|value| color_of(value)) else {
            continue;
        };
        let mut angles: Vec<f32> = pieces
            .iter()
            .skip(1)
            .filter_map(|piece| {
                piece
                    .strip_suffix("deg")
                    .and_then(|value| value.trim().parse::<f32>().ok())
            })
            .collect();
        if angles.is_empty() {
            angles.push(stops.last().map(|(angle, _)| *angle).unwrap_or(0.0));
        }
        for angle in angles {
            stops.push((angle, colour));
        }
    }
    if stops.len() < 2 {
        return None;
    }
    Some((from, stops))
}
'''
if "fn conic_stops" not in text:
    text = text.replace("fn radial_centre(", helper + "\nfn radial_centre(", 1)
    Path("src/style.rs").write_text(text, encoding="utf-8")

# 2) paint the wedges
paint = Path("src/paint.rs")
source = paint.read_text(encoding="utf-8")
wedge = '''                    crate::style::BackgroundLayer::Conic { from, stops } => {
                        let centre_x = node.x + node.width / 2.0;
                        let centre_y = node.y + node.height / 2.0;
                        let radius = node.width.min(node.height) / 2.0;
                        let pattern = stops
                            .iter()
                            .map(|(angle, _)| *angle)
                            .fold(0.0_f32, f32::max)
                            .max(1.0);
                        let turns = (360.0 / pattern).ceil().max(1.0) as i32;
                        for turn in 0..turns {
                            for pair in stops.windows(2) {
                                let (start_angle, start_colour) = pair[0];
                                let (end_angle, _) = pair[1];
                                if end_angle <= start_angle {
                                    continue;
                                }
                                let mut wedge = tiny_skia::PathBuilder::new();
                                let mut first = true;
                                let steps =
                                    (((end_angle - start_angle) / 2.0).ceil() as i32).max(1);
                                for step in 0..=steps {
                                    let fraction = step as f32 / steps as f32;
                                    let angle = (from + start_angle
                                        + (end_angle - start_angle) * fraction
                                        + turn as f32 * pattern)
                                        .to_radians()
                                        - std::f32::consts::FRAC_PI_2;
                                    let px = centre_x + radius * angle.cos();
                                    let py = centre_y + radius * angle.sin();
                                    if first {
                                        wedge.move_to(centre_x, centre_y);
                                        wedge.line_to(px, py);
                                        first = false;
                                    } else {
                                        wedge.line_to(px, py);
                                    }
                                }
                                wedge.close();
                                if let Some(path) = wedge.finish() {
                                    let mut paint = Paint::default();
                                    paint.set_color(start_colour);
                                    paint.anti_alias = true;
                                    pixmap.fill_path(
                                        &path,
                                        &paint,
                                        FillRule::Winding,
                                        Transform::identity(),
                                        None,
                                    );
                                }
                            }
                        }
                        continue;
                    }
'''
anchor = "                    crate::style::BackgroundLayer::Radial { centre, stops } => {"
if anchor in source and "BackgroundLayer::Conic" not in source:
    source = source.replace(anchor, wedge + anchor, 1)
    paint.write_text(source, encoding="utf-8")
else:
    print("NO ENCONTRADO: ancla radial")

print("conic-gradient")
