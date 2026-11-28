# Reuse one scratch pixmap for the layer composite instead of allocating one per box.
from pathlib import Path

path = Path("src/paint.rs")
text = path.read_text(encoding="utf-8")

old = """            let width = node.width.ceil().max(1.0) as u32;
            let height = node.height.ceil().max(1.0) as u32;
            if let Some(mut layer_pixmap) = Pixmap::new(width, height) {"""
new = """            let width = node.width.ceil().max(1.0) as u32;
            let height = node.height.ceil().max(1.0) as u32;
            if let Some(mut layer_pixmap) = scratch.take() {
                if layer_pixmap.width() >= width && layer_pixmap.height() >= height {
                    // Reuse: clearing costs less than allocating on every card.
                    layer_pixmap.fill(tiny_skia::Color::TRANSPARENT);
                    scratch = Some(layer_pixmap);
                } else if let Some(fresh) = Pixmap::new(width.max(layer_pixmap.width()), height.max(layer_pixmap.height())) {
                    drop(layer_pixmap);
                    scratch = Some(fresh);
                }
            } else if let Some(fresh) = Pixmap::new(width, height) {
                scratch = Some(fresh);
            }
            if let Some(layer_pixmap) = scratch.as_mut() {"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: creacion del pixmap de capas")
text = text.replace(old, new, 1)

# the composite uses the sub-rectangle of the scratch
old_draw = """                pixmap.draw_pixmap(
                    node.x as i32,
                    node.y as i32,
                    layer_pixmap.as_ref(),
                    &tiny_skia::PixmapPaint::default(),
                    Transform::identity(),
                    None,
                );"""
new_draw = """                // Only the region this box occupies.
                let mut region = layer_pixmap.clone();
                if let Some(cropped) = region.clone_rect(tiny_skia::IntRect::from_xywh(
                    0,
                    0,
                    width.min(layer_pixmap.width()),
                    height.min(layer_pixmap.height()),
                ).unwrap_or_else(|| tiny_skia::IntRect::from_xywh(0, 0, 1, 1).unwrap())) {
                    pixmap.draw_pixmap(
                        node.x as i32,
                        node.y as i32,
                        cropped.as_ref(),
                        &tiny_skia::PixmapPaint::default(),
                        Transform::identity(),
                        None,
                    );
                }"""
if old_draw in text:
    text = text.replace(old_draw, new_draw, 1)
else:
    print("NO ENCONTRADO: composicion")

# declare the scratch at the top of paint()
old_head = """    let mut boxes = layout.boxes();"""
new_head = """    let mut scratch: Option<Pixmap> = None;
    let mut boxes = layout.boxes();"""
if old_head in text:
    text = text.replace(old_head, new_head, 1)
else:
    print("NO ENCONTRADO: cabecera de pintado")

path.write_text(text, encoding="utf-8")
print("pixmap de trabajo reutilizado")
