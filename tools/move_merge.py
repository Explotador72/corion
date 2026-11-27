# Merge inline runs before the children are built, not after: otherwise the text
# is laid out twice (once as elements, once as the merged run).
from pathlib import Path

path = Path("src/layout.rs")
text = path.read_text(encoding="utf-8")

# 1) take the merge block out of where it sits now
start = text.find("    // A run of inline formatting (text, <strong>, <code>, <a>) is merged into one text")
end = text.find("    // Text becomes its own leaf inside the element", start)
if start < 0 or end < 0:
    raise SystemExit("bloque de fusion no encontrado")
merge_block = text[start:end]
text = text[:start] + text[end:]

# 2) place it right after `visible` and shadow the list when it fires
anchor = "    // An <svg> is a leaf: its shapes are painted by the SVG renderer, not laid out."
if anchor not in text:
    raise SystemExit("ancla de svg no encontrada")
text = text.replace(anchor, merge_block + anchor, 1)

# 3) the shadow: merged text means no element children are laid out
text = text.replace(
    "    let mut merged_text: Option<String> = None;\n",
    "    let mut merged_text: Option<String> = None;\n",
    1,
)

path.write_text(text, encoding="utf-8")
print("bloque movido")
