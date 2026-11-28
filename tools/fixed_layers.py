# `background-attachment: fixed` sizes the layer against the viewport, not the element:
# the body is 5138px tall and its vignettes are laid out over the 900px frame.
from pathlib import Path

path = Path("src/paint.rs")
text = path.read_text(encoding="utf-8")

old = """                        let middle = tiny_skia::Point::from_xy(
                            node.x + node.width * centre.0,
                            node.y + node.height * centre.1,
                        );"""
new = """                        // A fixed layer lives in the viewport's space.
                        let (space_width, space_height) = if style.attachment_fixed {
                            (
                                crate::style::viewport_width(),
                                crate::style::viewport_height(),
                            )
                        } else {
                            (node.width, node.height)
                        };
                        let middle = tiny_skia::Point::from_xy(
                            node.x + space_width * centre.0,
                            node.y + space_height * centre.1,
                        );"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: centro de la capa")
text = text.replace(old, new, 1)

old_radius = """                        // CSS sizes a circle by its farthest corner from the centre.
                        let cx = node.width * centre.0;
                        let cy = node.height * centre.1;"""
new_radius = """                        // CSS sizes a circle by its farthest corner from the centre.
                        let cx = space_width * centre.0;
                        let cy = space_height * centre.1;"""
if old_radius not in text:
    raise SystemExit("NO ENCONTRADO: radio de la capa")
text = text.replace(old_radius, new_radius, 1)
text = text.replace("                            (node.width, 0.0),\n                            (0.0, node.height),\n                            (node.width, node.height),", "                            (space_width, 0.0),\n                            (0.0, space_height),\n                            (space_width, space_height),")
path.write_text(text, encoding="utf-8")
print("capas fijas en el viewport")
