# aspect-ratio, overflow clipping, CSS escapes in content and gradient backgrounds.
from pathlib import Path


def patch(path: Path, pairs: list[tuple[str, str]]) -> None:
    text = path.read_text(encoding="utf-8")
    for old, new in pairs:
        if old not in text:
            print(f"NO ENCONTRADO en {path.name}: {old[:70]!r}")
            continue
        text = text.replace(old, new, 1)
    path.write_text(text, encoding="utf-8")


# ── style ────────────────────────────────────────────────────────────────
patch(Path("src/style.rs"), [
    (
        "    pub z_index: i32,",
        "    pub z_index: i32,\n    pub aspect_ratio: Option<f32>,\n    pub clip: bool,\n    /// A background gradient: (angle in degrees, stops).\n    pub background_gradient: Option<Vec<(f32, tiny_skia::Color)>>,",
    ),
    (
        "            z_index: 0,",
        "            z_index: 0,\n            aspect_ratio: None,\n            clip: false,\n            background_gradient: None,",
    ),
    (
        '''            "z-index" => style.z_index = value.parse().unwrap_or(0),''',
        '''            "z-index" => style.z_index = value.parse().unwrap_or(0),
            "aspect-ratio" => {
                if let Some((width, height)) = value.split_once('/') {
                    let width: f32 = width.trim().parse().unwrap_or(1.0);
                    let height: f32 = height.trim().parse().unwrap_or(1.0);
                    style.aspect_ratio = Some(width / height.max(0.001));
                } else if let Ok(ratio) = value.trim().parse::<f32>() {
                    style.aspect_ratio = Some(ratio);
                }
            }
            "overflow" | "overflow-x" | "overflow-y" => {
                style.clip = value.contains("hidden") || value.contains("auto") || value.contains("scroll");
            }''',
    ),
    # background: linear-gradient(...) keeps its stops.
    (
        '''            "background-color" | "background" => {
                if let Some(color) = color_of(value) {
                    style.background = color;
                    style.has_background = true;
                } else {''',
        '''            "background-color" | "background" => {
                if let Some(stops) = gradient_stops(value) {
                    if let Some(first) = stops.first() {
                        style.background = first.1;
                    }
                    style.background_gradient = Some(stops);
                    style.has_background = true;
                } else if let Some(color) = color_of(value) {
                    style.background = color;
                    style.has_background = true;
                } else {''',
    ),
    (
        "        if from.has_background {",
        "        if let Some(gradient) = &from.background_gradient {\n            self.background_gradient = Some(gradient.clone());\n        }\n        if from.aspect_ratio.is_some() {\n            self.aspect_ratio = from.aspect_ratio;\n        }\n        if from.clip {\n            self.clip = true;\n        }\n        if from.has_background {",
    ),
])

# gradient_stops helper
style_text = Path("src/style.rs").read_text(encoding="utf-8")
helper = '''
/// `linear-gradient(<angle>, #a 0%, #b 100%)` as (offset, colour) stops.
fn gradient_stops(value: &str) -> Option<Vec<(f32, tiny_skia::Color)>> {
    let inner = value.trim();
    let start = inner.find("linear-gradient(")? + "linear-gradient(".len();
    let body = &inner[start..];
    let end = body.rfind(')')?;
    let body = &body[..end];
    let mut stops = Vec::new();
    for part in body.split(',') {
        let part = part.trim();
        if part.is_empty() || part.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(false) {
            continue;
        }
        let mut pieces = part.split_whitespace();
        let Some(colour) = pieces.next().and_then(color_of) else { continue };
        let offset = pieces
            .next()
            .map(|value| value.trim_end_matches('%').parse::<f32>().unwrap_or(0.0) / 100.0)
            .unwrap_or(0.0);
        stops.push((offset, colour));
    }
    if stops.is_empty() {
        None
    } else {
        Some(stops)
    }
}
'''
if "fn gradient_stops" not in style_text:
    style_text = style_text.replace("fn align_of(value: &str, fallback: Align) -> Align {", helper + "fn align_of(value: &str, fallback: Align) -> Align {", 1)
    Path("src/style.rs").write_text(style_text, encoding="utf-8")

# ── layout: feed aspect ratio and overflow to taffy; svg keeps its size ──
patch(Path("src/layout.rs"), [
    (
        "        flex_grow: style.flex_grow,",
        "        aspect_ratio: style.aspect_ratio,\n        overflow: taffy::Point {\n            x: if style.clip { taffy::Overflow::Hidden } else { taffy::Overflow::Visible },\n            y: if style.clip { taffy::Overflow::Hidden } else { taffy::Overflow::Visible },\n        },\n        flex_grow: style.flex_grow,",
    ),
    (
        '''        if effective.width == Length::Auto {
            effective.width = Length::Px(300.0);
        }
        if effective.height == Length::Auto {
            effective.height = Length::Px(150.0);
        }''',
        '''        // A logo is not allowed to be squeezed by the row it sits in.
        effective.flex_shrink = 0.0;
        effective.has_flex = true;
        if matches!(effective.width, Length::Auto | Length::Px(0.0)) {
            effective.width = Length::Px(64.0);
        }
        if matches!(effective.height, Length::Auto | Length::Px(0.0)) {
            effective.height = Length::Px(64.0);
        }''',
    ),
])

print("lote aplicado")
