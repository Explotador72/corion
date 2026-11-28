# z-index: -1 goes behind its parent's content. The painter had dropped the sort, so an
# overlay with a negative index covered the card it belongs to.
from pathlib import Path

path = Path("src/paint.rs")
text = path.read_text(encoding="utf-8")

old = "    for node in boxes {"
new = """    // Negative indices paint first, under everything else; the rest follow in tree
    // order, so a parent never covers its own children.
    boxes.sort_by_key(|node| if node.style.z_index < 0 { 0 } else { 1 });
    for node in boxes {"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: bucle de cajas")
text = text.replace(old, new, 1)
path.write_text(text, encoding="utf-8")
print("pasada de indices negativos")
