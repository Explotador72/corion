# box-shadow (not inset): the soft halo under every card. Approximated with concentric
# rounded rects, since tiny-skia has no blur.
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
        "    pub inset_shadow: Option<(f32, tiny_skia::Color)>,",
        "    pub inset_shadow: Option<(f32, tiny_skia::Color)>,\n    /// A drop shadow: (offset y, blur, colour).\n    pub drop_shadow: Option<(f32, f32, tiny_skia::Color)>,",
    ),
    (
        "            inset_shadow: None,",
        "            inset_shadow: None,\n            drop_shadow: None,",
    ),
    (
        '''            "box-shadow" => {
                if value.contains("inset") {
                    if let Some(shadow) = inset_shadow_of(value) {
                        style.inset_shadow = Some(shadow);
                    }
                }
            }''',
        '''            "box-shadow" => {
                if value.contains("inset") {
                    if let Some(shadow) = inset_shadow_of(value) {
                        style.inset_shadow = Some(shadow);
                    }
                } else if let Some(shadow) = drop_shadow_of(value) {
                    style.drop_shadow = Some(shadow);
                }
            }''',
    ),
])

text = Path("src/style.rs").read_text(encoding="utf-8")
helper = '''
/// `0 10px 30px rgba(0,0,0,.6)` as (offset y, blur, colour).
fn drop_shadow_of(value: &str) -> Option<(f32, f32, tiny_skia::Color)> {
    let mut lengths: Vec<f32> = Vec::new();
    let mut colour = None;
    let mut depth = 0i32;
    let mut current = String::new();
    let mut parts: Vec<String> = Vec::new();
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
            ' ' if depth == 0 => {
                if !current.is_empty() {
                    parts.push(std::mem::take(&mut current));
                }
            }
            _ => current.push(character),
        }
    }
    if !current.is_empty() {
        parts.push(current);
    }
    for part in &parts {
        if let Some(colour_value) = color_of(part) {
            colour = Some(colour_value);
        } else if let Some(pixels) = px(part) {
            lengths.push(pixels);
        }
    }
    let colour = colour?;
    let blur = lengths.get(2).copied().or_else(|| lengths.get(1).copied())?;
    let offset_y = lengths.get(1).copied().unwrap_or(0.0);
    if blur <= 0.5 {
        return None;
    }
    Some((offset_y, blur, colour))
}
'''
if "fn drop_shadow_of" not in text:
    text = text.replace("fn inset_shadow_of(", helper + "\nfn inset_shadow_of(", 1)
    Path("src/style.rs").write_text(text, encoding="utf-8")

paint = Path("src/paint.rs")
source = paint.read_text(encoding="utf-8")
anchor = "        if let Some((blur, colour)) = style.inset_shadow {"
halo = '''        if let Some((offset_y, blur, colour)) = style.drop_shadow {
            if node.width > 1.0 && node.height > 1.0 {
                // Ten growing rects approximate a blurred shadow.
                let steps = 10;
                for step in 0..steps {
                    let spread = blur * (step as f32 + 1.0) / steps as f32;
                    let alpha = colour.alpha() * (1.0 - step as f32 / steps as f32) * 0.35;
                    if alpha <= 0.004 {
                        continue;
                    }
                    let mut paint = Paint::default();
                    let base = colour.to_color_u8();
                    paint.set_color(tiny_skia::Color::from_rgba8(
                        base.red(),
                        base.green(),
                        base.blue(),
                        (alpha * 255.0) as u8,
                    ));
                    paint.anti_alias = true;
                    let path = rounded_rect(
                        node.x - spread,
                        node.y + offset_y - spread,
                        node.width + spread * 2.0,
                        node.height + spread * 2.0,
                        radius_of(style, node.width, node.height) + spread,
                    );
                    pixmap.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), None);
                }
            }
        }

'''
if anchor in source and "drop_shadow" not in source:
    source = source.replace(anchor, halo + anchor, 1)
    paint.write_text(source, encoding="utf-8")
else:
    print("NO ENCONTRADO: ancla de sombra")

print("sombra exterior")
