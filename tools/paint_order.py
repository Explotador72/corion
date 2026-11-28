# Painting follows the tree. Inside a parent, positioned children paint after the
# in-flow ones and in z-index order, which is what CSS does; the global sort lifted a
# card above its own content.
from pathlib import Path

paint = Path("src/paint.rs")
text = paint.read_text(encoding="utf-8")
old = "    // Painting follows the tree. A global sort by z-index put a card above its own\n    // content whenever the card declared a higher index, which darkened its tiles.\n    boxes.sort_by_key(|node| node.style.z_index);"
if old not in text:
    old = "    boxes.sort_by_key(|node| node.style.z_index);"
new = """    // Painting follows the tree: the sibling order already puts positioned boxes after
    // the in-flow ones. A global sort lifted a card above its own content."""
if old not in text:
    raise SystemExit("NO ENCONTRADO: ordenacion de pintado")
text = text.replace(old, new, 1)
paint.write_text(text, encoding="utf-8")

layout = Path("src/layout.rs")
source = layout.read_text(encoding="utf-8")
old_key = """        children.sort_by_key(|child| {
            self.styles
                .get(child)
                .map(|style| if style.position.is_some() { style.z_index } else { 0 })
                .unwrap_or(0)
        });"""
new_key = """        children.sort_by_key(|child| {
            self.styles
                .get(child)
                .map(|style| {
                    if style.position.is_some() {
                        (1, style.z_index)
                    } else {
                        (0, 0)
                    }
                })
                .unwrap_or((0, 0))
        });"""
if old_key in source:
    source = source.replace(old_key, new_key, 1)
    layout.write_text(source, encoding="utf-8")
else:
    print("NO ENCONTRADO: orden de hermanos")
print("orden de pintado por hermanos")
