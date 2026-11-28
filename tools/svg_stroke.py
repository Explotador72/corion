# A stroke can name a gradient (`stroke="url(#bone)"`), and a line has caps and joins:
# the logo's crossed bones were painted black with square ends.
from pathlib import Path

path = Path("src/svg.rs")
text = path.read_text(encoding="utf-8")

old_color = """            let color = color(&stroke).unwrap_or(Color::from_rgba8(0, 0, 0, 255));"""
new_color = """            // A stroke names a gradient the same way a fill does.
            let color = match gradient_ref(&stroke).and_then(|id| gradients.get(&id)) {
                Some(gradient) => gradient.stops.first().map(|(_, color)| *color),
                None => color(&stroke),
            }
            .unwrap_or(Color::from_rgba8(0, 0, 0, 255));"""
if old_color not in text:
    raise SystemExit("NO ENCONTRADO: color del trazo")
text = text.replace(old_color, new_color, 1)

old_stroke = """                &tiny_skia::Stroke { width: stroke_width.max(0.5), ..Default::default() },"""
new_stroke = """                &tiny_skia::Stroke {
                    width: stroke_width.max(0.5),
                    line_cap: match attr_or_style(node, "stroke-linecap").as_deref() {
                        Some("round") => tiny_skia::LineCap::Round,
                        Some("square") => tiny_skia::LineCap::Square,
                        _ => tiny_skia::LineCap::Butt,
                    },
                    line_join: match attr_or_style(node, "stroke-linejoin").as_deref() {
                        Some("round") => tiny_skia::LineJoin::Round,
                        Some("bevel") => tiny_skia::LineJoin::Bevel,
                        _ => tiny_skia::LineJoin::Miter,
                    },
                    ..Default::default()
                },"""
if old_stroke not in text:
    raise SystemExit("NO ENCONTRADO: grosor del trazo")
text = text.replace(old_stroke, new_stroke, 1)
path.write_text(text, encoding="utf-8")
print("trazo con degradado y extremos")
