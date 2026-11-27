# repeating-linear-gradient with pixel stops: the page's body texture is a 6px
# horizontal stripe pattern, and it covers every block of the capture.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:70]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


patch(Path("src/style.rs"), [
    (
        "    pub clip_polygon: Option<Vec<(f32, f32)>>,",
        "    pub clip_polygon: Option<Vec<(f32, f32)>>,\n    /// A repeating stripe pattern: (period in px, colours, horizontal).\n    pub stripes: Option<(f32, Vec<tiny_skia::Color>, bool)>,",
    ),
    (
        "            clip_polygon: None,",
        "            clip_polygon: None,\n            stripes: None,",
    ),
    (
        '''            "background-color" | "background" => {''',
        '''            "background-color" | "background" => {
                if let Some(stripes) = stripe_pattern(value) {
                    style.stripes = Some(stripes);
                    style.has_background = true;
                    style.background = tiny_skia::Color::TRANSPARENT;
                    continue;
                }''',
    ),
])

text = Path("src/style.rs").read_text(encoding="utf-8")
helper = '''
/// `repeating-linear-gradient(90deg, #a 0 3px, #b 3px 6px)` as (period, colours, horizontal).
fn stripe_pattern(value: &str) -> Option<(f32, Vec<tiny_skia::Color>, bool)> {
    let inner = value.trim();
    let start = inner.find("repeating-linear-gradient(")? + "repeating-linear-gradient(".len();
    let body = &inner[start..inner.rfind(')')?];
    let mut horizontal = false;
    let mut stops: Vec<(f32, tiny_skia::Color)> = Vec::new();
    for part in body.split(',') {
        let part = part.trim();
        if part.ends_with("deg") || part.starts_with("to ") {
            horizontal = part.starts_with("90deg") || part == "to right" || part == "to left";
            continue;
        }
        let pieces: Vec<&str> = part.split_whitespace().collect();
        let Some(colour) = pieces.first().and_then(|value| color_of(value)) else {
            continue;
        };
        let mut offsets: Vec<f32> = pieces
            .iter()
            .skip(1)
            .filter_map(|piece| {
                if let Some(px) = piece.strip_suffix("px") {
                    px.trim().parse::<f32>().ok()
                } else if let Some(percent) = piece.strip_suffix('%') {
                    percent.trim().parse::<f32>().ok()
                } else {
                    None
                }
            })
            .collect();
        if offsets.is_empty() {
            offsets.push(stops.last().map(|(offset, _)| *offset).unwrap_or(0.0));
        }
        for offset in offsets {
            stops.push((offset, colour));
        }
    }
    if stops.len() < 2 {
        return None;
    }
    let period = stops.last().map(|(offset, _)| *offset).unwrap_or(0.0);
    if period <= 0.5 {
        return None;
    }
    Some((period, stops.iter().map(|(_, colour)| *colour).collect(), horizontal))
}
'''
if "fn stripe_pattern" not in text:
    text = text.replace("fn gradient_stops(", helper + "\nfn gradient_stops(", 1)
    Path("src/style.rs").write_text(text, encoding="utf-8")

# paint: a repeating stripe fill
path = Path("src/paint.rs")
text = path.read_text(encoding="utf-8")
old = """        if style.background.alpha() > 0.0 && node.width > 0.0 && node.height > 0.0 {"""
new = """        if let Some((period, colours, horizontal)) = &style.stripes {
            if node.width > 0.0 && node.height > 0.0 {
                let (from, to) = if *horizontal {
                    (
                        tiny_skia::Point::from_xy(node.x, node.y),
                        tiny_skia::Point::from_xy(node.x + period, node.y),
                    )
                } else {
                    (
                        tiny_skia::Point::from_xy(node.x, node.y),
                        tiny_skia::Point::from_xy(node.x, node.y + period),
                    )
                };
                let step = 1.0 / (colours.len().max(2) - 1) as f32;
                if let Some(shader) = tiny_skia::LinearGradient::new(
                    from,
                    to,
                    colours
                        .iter()
                        .enumerate()
                        .map(|(index, colour)| {
                            tiny_skia::GradientStop::new(index as f32 * step, *colour)
                        })
                        .collect(),
                    tiny_skia::SpreadMode::Repeat,
                    Transform::identity(),
                ) {
                    let mut paint = Paint::default();
                    paint.shader = shader;
                    paint.anti_alias = false;
                    let path = rounded_rect(node.x, node.y, node.width, node.height, 0.0);
                    pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
                }
            }
        }

        if style.background.alpha() > 0.0 && node.width > 0.0 && node.height > 0.0 {"""
if old not in text:
    print("NO ENCONTRADO: background paint")
else:
    text = text.replace(old, new, 1)
path.write_text(text, encoding="utf-8")
print("rayas de fondo")
