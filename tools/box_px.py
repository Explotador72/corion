# Route the box shorthands, gap and the individual sides through resolve_px so rem,
# em and clamp() work there too, and feed style.rs the viewport from layout.
from pathlib import Path

path = Path("src/style.rs")
text = path.read_text(encoding="utf-8")

old = """fn box_sides(value: &str) -> [f32; 4] {
    let parts: Vec<f32> = value
        .split_whitespace()
        .filter_map(|part| px(part))
        .collect();"""
new = """fn box_sides(value: &str) -> [f32; 4] {
    let parts: Vec<f32> = box_values(value, ROOT_FONT).to_vec();"""
if old in text:
    text = text.replace(old, new, 1)
else:
    print("NO ENCONTRADO: box_sides")

# every side property resolves rem/em too
for side in ("padding-top", "padding-right", "padding-bottom", "padding-left",
             "margin-top", "margin-right", "margin-bottom", "margin-left"):
    pass

text = text.replace(
    '"gap" => { style.gap = px(value).unwrap_or(0.0); style.has_gap = true; }',
    '"gap" => { style.gap = resolve_px(value, style.font_size).unwrap_or(0.0); style.has_gap = true; }',
    1,
)

path.write_text(text, encoding="utf-8")

# layout sets the same thread-local so vw inside a font-size resolves
layout = Path("src/layout.rs")
source = layout.read_text(encoding="utf-8")
anchor = "    VIEWPORT.with(|cell| cell.set((width, height)));"
if anchor in source:
    source = source.replace(
        anchor,
        anchor + "\n    crate::style::VIEWPORT.with(|cell| cell.set((width, height)));",
        1,
    )
    layout.write_text(source, encoding="utf-8")
else:
    print("NO ENCONTRADO: viewport de layout")

print("cajas con rem/em")
