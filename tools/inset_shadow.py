# box-shadow: inset — the warm inner glow of the parchment cards.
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
        "    pub clip_polygon: Option<Vec<(f32, f32)>>,\n    /// box-shadow: inset — (blur, colour), painted inside the border.\n    pub inset_shadow: Option<(f32, tiny_skia::Color)>,",
    ),
    (
        "            clip_polygon: None,",
        "            clip_polygon: None,\n            inset_shadow: None,",
    ),
    (
        '''            "clip-path" => {''',
        '''            "box-shadow" => {
                if value.contains("inset") {
                    if let Some(shadow) = inset_shadow_of(value) {
                        style.inset_shadow = Some(shadow);
                    }
                }
            }
            "clip-path" => {''',
    ),
    (
        "        if from.has_background {",
        "        if let Some(shadow) = from.inset_shadow {\n            self.inset_shadow = Some(shadow);\n        }\n        if from.has_background {",
    ),
])

text = Path("src/style.rs").read_text(encoding="utf-8")
helper = '''
/// `inset 0 0 40px rgba(...)` as (blur, colour).
fn inset_shadow_of(value: &str) -> Option<(f32, tiny_skia::Color)> {
    let mut blur = None;
    let mut colour = None;
    for part in value.split(|c: char| c == ',' || c.is_whitespace()) {
        let part = part.trim();
        if part.is_empty() || part == "inset" {
            continue;
        }
        if let Some(pixels) = px(part) {
            blur = Some(blur.map(|value: f32| value.max(pixels)).unwrap_or(pixels));
        } else if let Some(colour_value) = color_of(part) {
            colour = Some(colour_value);
        }
    }
    match (blur, colour) {
        (Some(blur), Some(colour)) if blur > 0.5 => Some((blur, colour)),
        _ => None,
    }
}
'''
if "fn inset_shadow_of" not in text:
    text = text.replace("fn gradient_angle(", helper + "\nfn gradient_angle(", 1)
    Path("src/style.rs").write_text(text, encoding="utf-8")

# paint four fading bands inside the border
paint = Path("src/paint.rs")
source = paint.read_text(encoding="utf-8")
old = """        if style.border > 0.0 && node.width > 0.0 && node.height > 0.0 {"""
new = """        if let Some((blur, colour)) = style.inset_shadow {
            if node.width > 2.0 && node.height > 2.0 {
                let blur = blur.min(node.width.min(node.height) / 2.0).max(1.0);
                let bands = [
                    (node.x, node.y, node.width, blur, 0, 1),
                    (node.x, node.y + node.height - blur, node.width, blur, 0, -1),
                    (node.x, node.y, blur, node.height, 1, 0),
                    (node.x + node.width - blur, node.y, blur, node.height, -1, 0),
                ];
                for (bx, by, bw, bh, dir_x, dir_y) in bands {
                    if bw <= 0.0 || bh <= 0.0 {
                        continue;
                    }
                    let from = tiny_skia::Point::from_xy(
                        bx + bw / 2.0 + dir_x as f32 * bw / 2.0,
                        by + bh / 2.0 + dir_y as f32 * bh / 2.0,
                    );
                    let to = tiny_skia::Point::from_xy(
                        bx + bw / 2.0,
                        by + bh / 2.0,
                    );
                    if let Some(shader) = tiny_skia::LinearGradient::new(
                        from,
                        to,
                        vec![
                            tiny_skia::GradientStop::new(0.0, colour),
                            tiny_skia::GradientStop::new(1.0, colour.with_alpha(0.0)),
                        ],
                        tiny_skia::SpreadMode::Pad,
                        Transform::identity(),
                    ) {
                        let mut paint = Paint::default();
                        paint.shader = shader;
                        paint.anti_alias = true;
                        if let Some(rect) = tiny_skia::Rect::from_xywh(bx, by, bw, bh) {
                            let path = tiny_skia::PathBuilder::from_rect(rect);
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
            }
        }

        if style.border > 0.0 && node.width > 0.0 && node.height > 0.0 {"""
if old in source:
    source = source.replace(old, new, 1)
    paint.write_text(source, encoding="utf-8")
else:
    print("NO ENCONTRADO: borde")

print("sombra interior")
