# A linear gradient's line is as long as the box is wide times the sine plus its height
# times the cosine: sizing it by the longer side leaves a vertical ramp covering a ninth of
# its travel in a short, wide box, and the vignette never reaches its dark end.
from pathlib import Path

path = Path("src/paint.rs")
text = path.read_text(encoding="utf-8")

old = """                        let half = node.width.max(node.height) / 2.0;"""
new = """                        // The gradient line's length, as CSS measures it.
                        let half = (node.width * sin).abs().max(0.0) / 2.0
                            + (node.height * cos).abs().max(0.0) / 2.0;"""
if old not in text:
    raise SystemExit("NO ENCONTRADO: mitad del degradado")
text = text.replace(old, new, 1)
path.write_text(text, encoding="utf-8")
print("longitud de la linea del degradado")
