# Layers can be painted straight onto the page: the path is the box, so nothing spills,
# and the alpha blends the same way. Drops the scratch pixmap and its copy.
from pathlib import Path

path = Path("src/paint.rs")
text = path.read_text(encoding="utf-8")

old_head = """        if !style.background_layers.is_empty() && node.width > 0.0 && node.height > 0.0 {
            let width = node.width.ceil().max(1.0) as u32;
            let height = node.height.ceil().max(1.0) as u32;
            if let Some(mut layer_pixmap) = Pixmap::new(width, height) {
                let local = rounded_rect(0.0, 0.0, node.width, node.height, radius_of(style, node.width, node.height));"""
new_head = """        if !style.background_layers.is_empty() && node.width > 0.0 && node.height > 0.0 {
            let local = rounded_rect(
                node.x,
                node.y,
                node.width,
                node.height,
                radius_of(style, node.width, node.height),
            );"""
if old_head not in text:
    raise SystemExit("NO ENCONTRADO: cabecera de capas")
text = text.replace(old_head, new_head, 1)

# the gradients were built in local coordinates: move them to the box
text = text.replace(
    """                            let from = tiny_skia::Point::from_xy(
                                node.width / 2.0 - sin * half,
                                node.height / 2.0 + cos * half,
                            );
                            let to = tiny_skia::Point::from_xy(
                                node.width / 2.0 + sin * half,
                                node.height / 2.0 - cos * half,
                            );""",
    """                            let from = tiny_skia::Point::from_xy(
                                node.x + node.width / 2.0 - sin * half,
                                node.y + node.height / 2.0 + cos * half,
                            );
                            let to = tiny_skia::Point::from_xy(
                                node.x + node.width / 2.0 + sin * half,
                                node.y + node.height / 2.0 - cos * half,
                            );""",
    1,
)
text = text.replace(
    """                            let centre = tiny_skia::Point::from_xy(
                                node.width * centre.0,
                                node.height * centre.1,
                            );""",
    """                            let centre = tiny_skia::Point::from_xy(
                                node.x + node.width * centre.0,
                                node.y + node.height * centre.1,
                            );""",
    1,
)

text = text.replace(
    """                    layer_pixmap.fill_path(
                        &local,
                        &paint,
                        FillRule::Winding,
                        Transform::identity(),
                        None,
                    );""",
    """                    pixmap.fill_path(&local, &paint, FillRule::Winding, Transform::identity(), None);""",
    1,
)

# drop the composite
start = text.find("                pixmap.draw_pixmap(")
if start >= 0:
    end = text.find(";", text.find("None,", start)) + 1
    text = text[:start] + text[end:]

# close the block that used to wrap the pixmap
text = text.replace(
    """                }
            }
        }

        if let Some((blur, colour)) = style.inset_shadow {""",
    """            }
        }

        if let Some((blur, colour)) = style.inset_shadow {""",
    1,
)

path.write_text(text, encoding="utf-8")
print("capas directas")
