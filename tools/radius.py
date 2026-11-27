# border-radius: 50% — a percentage radius is half of the shortest side.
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
        "    pub radius: f32,",
        "    pub radius: f32,\n    /// A percentage radius: 50% turns a square into a circle.\n    pub radius_percent: Option<f32>,",
    ),
    (
        "            radius: 0.0,",
        "            radius: 0.0,\n            radius_percent: None,",
    ),
    (
        '''            "border-radius" => style.radius = px(value).unwrap_or(0.0),''',
        '''            "border-radius" => {
                if let Some(percent) = value.trim().strip_suffix('%') {
                    style.radius_percent = Some(percent.trim().parse().unwrap_or(0.0));
                } else {
                    style.radius = px(value).unwrap_or(0.0);
                }
            }''',
    ),
])

# The painter resolves the percentage against the box it fills.
path = Path("src/paint.rs")
text = path.read_text(encoding="utf-8")
count = text.count("style.radius")
text = text.replace(
    "style.radius",
    "radius_of(style, node.width, node.height)",
)
helper = '''
/// The corner radius in pixels, resolving a percentage against the box.
fn radius_of(style: &crate::style::Style, width: f32, height: f32) -> f32 {
    match style.radius_percent {
        Some(percent) => width.min(height) * percent / 100.0,
        None => style.radius,
    }
}

'''
if "fn radius_of" not in text:
    text = text.replace("fn draw_box(", helper + "fn draw_box(", 1)
path.write_text(text, encoding="utf-8")
print(f"radio porcentual, {count} usos ajustados")
